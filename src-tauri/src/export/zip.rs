//! 账号数据导出：原始 ZIP 打包 + Kelivo 格式转换。

use std::io::Write;
use std::path::{Path, PathBuf};

use chrono::{DateTime, FixedOffset, Local};
use tauri::Manager;

use crate::storage;
use crate::str_err::ToStringErr;

// ============================================================================
// 共享工具（从 lib.rs 迁入）
// ============================================================================

pub(crate) fn resolve_account_id_arg(
    account_id: Option<String>,
    account_id_camel: Option<String>,
) -> Result<String, String> {
    account_id
        .or(account_id_camel)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "缺少 account_id/accountId 参数".to_string())
}

pub(crate) fn value_to_non_empty_string(v: Option<&serde_json::Value>) -> Option<String> {
    match v {
        Some(serde_json::Value::String(s)) => {
            let trimmed = s.trim();
            if trimmed.is_empty() {
                None
            } else {
                Some(trimmed.to_string())
            }
        }
        Some(serde_json::Value::Number(n)) => Some(n.to_string()),
        _ => None,
    }
}

// ============================================================================
// 导出统计
// ============================================================================

#[derive(serde::Serialize, Clone)]
#[serde(rename_all = "camelCase")]
struct AccountExportStats {
    account_id: String,
    conversation_count: u64,
    conversation_file_count: u64,
    media_file_count: u64,
    total_file_count: u64,
    total_bytes: u64,
    estimated_zip_bytes: u64,
}

fn sanitize_file_component(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if ch.is_control()
            || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|')
        {
            out.push('_');
            continue;
        }
        if ch.is_whitespace() {
            out.push('_');
            continue;
        }
        out.push(ch);
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "account".to_string()
    } else {
        trimmed.to_string()
    }
}

fn is_search_index_path(name: &str) -> bool {
    name == "search_index" || name == "search_mtimes.json"
}

fn count_files_and_bytes_recursive(root: &Path) -> Result<(u64, u64), String> {
    if !root.exists() {
        return Ok((0, 0));
    }

    let mut files: u64 = 0;
    let mut total_bytes: u64 = 0;
    let mut stack: Vec<PathBuf> = vec![root.to_path_buf()];

    while let Some(dir) = stack.pop() {
        for entry in std::fs::read_dir(&dir).str_err()? {
            let entry = entry.str_err()?;
            let name = entry.file_name();
            if is_search_index_path(name.to_str().unwrap_or("")) {
                continue;
            }
            let file_type = entry.file_type().str_err()?;
            if file_type.is_dir() {
                stack.push(entry.path());
                continue;
            }
            if !file_type.is_file() {
                continue;
            }
            files += 1;
            total_bytes += entry.metadata().str_err()?.len();
        }
    }

    Ok((files, total_bytes))
}

fn account_export_user_label(account_dir: &Path, account_id: &str) -> String {
    let meta_file = account_dir.join("meta.json");
    if meta_file.exists() {
        if let Ok(raw) = std::fs::read_to_string(&meta_file) {
            if let Ok(meta) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(email) = value_to_non_empty_string(meta.get("email")) {
                    let name = email.split('@').next().unwrap_or("").trim();
                    if !name.is_empty() {
                        return name.to_string();
                    }
                }
                if let Some(name) = value_to_non_empty_string(meta.get("name")) {
                    if !name.is_empty() {
                        return name;
                    }
                }
            }
        }
    }
    account_id.to_string()
}

fn build_account_export_stats(account_dir: &Path, account_id: &str) -> Result<AccountExportStats, String> {
    let conversations_dir = account_dir.join("conversations");
    let media_dir = account_dir.join("media");

    let conversation_file_count = storage::count_jsonl_files(&conversations_dir)?;
    let media_file_count = count_files_and_bytes_recursive(&media_dir)?.0;
    let (total_file_count, total_bytes) = count_files_and_bytes_recursive(account_dir)?;
    let conversation_count =
        storage::conversation_count_from_index(account_dir).unwrap_or(conversation_file_count);
    let estimated_zip_bytes = if total_bytes == 0 {
        0
    } else {
        ((total_bytes as f64) * 0.62).round() as u64
    };

    Ok(AccountExportStats {
        account_id: account_id.to_string(),
        conversation_count,
        conversation_file_count,
        media_file_count,
        total_file_count,
        total_bytes,
        estimated_zip_bytes,
    })
}

// ============================================================================
// ZIP 打包
// ============================================================================

/// 已压缩的媒体扩展名，使用 Stored 避免无效 Deflate
pub(crate) fn should_store(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()).map(|e| e.to_ascii_lowercase()).as_deref(),
        Some("jpg" | "jpeg" | "png" | "gif" | "webp" | "avif" | "heic" | "heif"
            | "mp4" | "webm" | "mov" | "avi" | "mkv"
            | "mp3" | "aac" | "ogg" | "opus" | "flac"
            | "zip" | "gz" | "zst" | "br" | "xz" | "bz2")
    )
}

pub(crate) fn zip_opts_deflate() -> zip::write::SimpleFileOptions {
    zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated)
}

pub(crate) fn zip_opts_stored() -> zip::write::SimpleFileOptions {
    zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Stored)
}

fn zip_account_dir(account_dir: &Path, zip_path: &Path) -> Result<(), String> {
    let folder_name = account_dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| "账号目录名称异常".to_string())?;

    let file = std::fs::File::create(zip_path)
        .map_err(|e| format!("创建 zip 文件失败: {}", e))?;
    let mut zip_writer = zip::ZipWriter::new(file);
    let opts_deflate = zip_opts_deflate();
    let opts_stored = zip_opts_stored();

    // 递归收集所有文件
    let mut entries: Vec<std::path::PathBuf> = Vec::new();
    collect_files(account_dir, &mut entries)
        .map_err(|e| format!("遍历目录失败: {}", e))?;

    for entry_path in &entries {
        let rel = entry_path
            .strip_prefix(account_dir)
            .map_err(|e| format!("路径计算失败: {}", e))?;
        // zip 内路径以 folder_name/ 为前缀
        let zip_entry_name = format!("{}/{}", folder_name, rel.to_string_lossy().replace('\\', "/"));

        if entry_path.is_dir() {
            zip_writer
                .add_directory(&zip_entry_name, opts_stored)
                .map_err(|e| format!("添加目录失败: {}", e))?;
        } else {
            let opts = if should_store(entry_path) { opts_stored } else { opts_deflate };
            zip_writer
                .start_file(&zip_entry_name, opts)
                .map_err(|e| format!("添加文件失败: {}", e))?;
            let mut f = std::fs::File::open(entry_path)
                .map_err(|e| format!("打开文件失败: {}", e))?;
            std::io::copy(&mut f, &mut zip_writer)
                .map_err(|e| format!("写入 zip 失败: {}", e))?;
        }
    }

    zip_writer
        .finish()
        .map_err(|e| format!("zip 完成失败: {}", e))?;
    Ok(())
}

fn collect_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        if is_search_index_path(name) {
            continue;
        }
        if path.is_dir() {
            collect_files(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

// ============================================================================
// Tauri 导出命令
// ============================================================================

#[tauri::command]
pub fn get_account_range_bytes(
    app: tauri::AppHandle,
    account_id: Option<String>,
    #[allow(non_snake_case)] accountId: Option<String>,
    after_date: Option<String>,
    #[allow(non_snake_case)] afterDate: Option<String>,
) -> Result<String, String> {
    let account_id = resolve_account_id_arg(account_id, accountId)?;
    let data_dir = app.path().app_data_dir().str_err()?;
    let account_dir = data_dir.join("accounts").join(&account_id);
    if !account_dir.exists() {
        return Err(format!("账号目录不存在: {}", account_id));
    }
    let conversations_dir = account_dir.join("conversations");
    let media_dir = account_dir.join("media");

    let after = after_date
        .or(afterDate)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    if !conversations_dir.exists() {
        let result = serde_json::json!({ "totalBytes": 0u64 });
        return serde_json::to_string(&result).str_err();
    }

    let mut total_bytes: u64 = 0;

    for entry in std::fs::read_dir(&conversations_dir).str_err()? {
        let entry = entry.str_err()?;
        let path = entry.path();
        if !storage::is_jsonl_file(&path) {
            continue;
        }

        let raw = match std::fs::read_to_string(&path) {
            Ok(s) => s,
            Err(_) => continue,
        };

        let mut updated_at: Option<String> = None;
        let mut media_ids: Vec<String> = Vec::new();

        for line in raw.lines() {
            let s = line.trim();
            if s.is_empty() { continue; }
            let obj: serde_json::Value = match serde_json::from_str(s) {
                Ok(v) => v,
                Err(_) => continue,
            };
            match obj.get("type").and_then(|v| v.as_str()) {
                Some("meta") => {
                    if updated_at.is_none() {
                        updated_at = obj.get("updatedAt").and_then(|v| v.as_str()).map(|s| s.to_string());
                    }
                }
                Some("message") => {
                    if let Some(atts) = obj.get("attachments").and_then(|v| v.as_array()) {
                        for att in atts {
                            if let Some(mid) = att.get("mediaId").and_then(|v| v.as_str()) {
                                if !mid.is_empty() {
                                    media_ids.push(mid.to_string());
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }

        if let Some(ref after_str) = after {
            let conv_updated = updated_at.as_deref().unwrap_or("");
            if !conv_updated.is_empty() && conv_updated < after_str.as_str() {
                continue;
            }
        }

        for mid in &media_ids {
            let file_path = media_dir.join(mid);
            if let Ok(meta_fs) = std::fs::metadata(&file_path) {
                total_bytes += meta_fs.len();
            }
        }
    }

    let result = serde_json::json!({ "totalBytes": total_bytes });
    serde_json::to_string(&result).str_err()
}

#[tauri::command]
pub fn get_account_export_stats(
    app: tauri::AppHandle,
    account_id: Option<String>,
    #[allow(non_snake_case)] accountId: Option<String>,
) -> Result<String, String> {
    let account_id = resolve_account_id_arg(account_id, accountId)?;
    let data_dir = app.path().app_data_dir().str_err()?;
    let account_dir = data_dir.join("accounts").join(&account_id);
    if !account_dir.exists() {
        return Err(format!("账号目录不存在: {}", account_id));
    }
    let stats = build_account_export_stats(&account_dir, &account_id)?;
    serde_json::to_string(&stats).str_err()
}

#[tauri::command]
pub fn export_account_zip(
    app: tauri::AppHandle,
    account_id: Option<String>,
    #[allow(non_snake_case)] accountId: Option<String>,
    output_dir: Option<String>,
    #[allow(non_snake_case)] outputDir: Option<String>,
) -> Result<String, String> {
    let account_id = resolve_account_id_arg(account_id, accountId)?;
    let data_dir = app.path().app_data_dir().str_err()?;
    let account_dir = data_dir.join("accounts").join(&account_id);
    if !account_dir.exists() {
        return Err(format!("账号目录不存在: {}", account_id));
    }

    let stats = build_account_export_stats(&account_dir, &account_id)?;
    let user_label = account_export_user_label(&account_dir, &account_id);
    let timestamp = Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
    let file_name = format!(
        "gemini-{}-{}.zip",
        sanitize_file_component(&user_label),
        timestamp
    );

    let preferred_export_dir = output_dir
        .or(outputDir)
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
        .map(PathBuf::from);

    let export_dir = preferred_export_dir
        .unwrap_or_else(|| dirs::download_dir().unwrap_or_else(|| data_dir.join("exports")));
    if !export_dir.exists() {
        std::fs::create_dir_all(&export_dir).str_err()?;
    }
    if !export_dir.is_dir() {
        return Err(format!("导出目录不可用: {}", export_dir.display()));
    }

    let zip_path = export_dir.join(file_name);
    if zip_path.exists() {
        std::fs::remove_file(&zip_path).str_err()?;
    }

    zip_account_dir(&account_dir, &zip_path)?;
    let zip_size_bytes = std::fs::metadata(&zip_path)
        .str_err()?
        .len();

    let result = serde_json::json!({
        "accountId": account_id,
        "zipPath": zip_path.to_string_lossy().to_string(),
        "fileName": zip_path.file_name().and_then(|s| s.to_str()).unwrap_or("export.zip"),
        "zipSizeBytes": zip_size_bytes,
        "conversationCount": stats.conversation_count,
        "conversationFileCount": stats.conversation_file_count,
        "mediaFileCount": stats.media_file_count,
        "totalFileCount": stats.total_file_count,
        "totalBytes": stats.total_bytes,
        "estimatedZipBytes": stats.estimated_zip_bytes,
    });
    serde_json::to_string(&result).str_err()
}

