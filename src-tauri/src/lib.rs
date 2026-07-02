pub mod browser_info;
pub mod cookies;
mod export;
mod sync;
pub mod gemini_api;
mod import;
pub mod media;
pub mod protocol;
mod search;
pub mod str_err;
pub mod storage;
pub mod turn_parser;
mod worker_host;
pub mod commands;

use std::path::Path;
#[cfg(target_os = "windows")]
use tauri::Emitter;
use tauri::Manager;
use worker_host::EnqueueJobRequest;

use export::{resolve_account_id_arg, value_to_non_empty_string};
use str_err::ToStringErr;

pub(crate) fn read_account_registry_entry(data_dir: &Path, account_id: &str) -> Result<serde_json::Value, String> {
    let accounts_file = data_dir.join("accounts.json");
    if !accounts_file.exists() {
        return Err("accounts.json 不存在".to_string());
    }

    let registry: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&accounts_file).str_err()?,
    )
    .str_err()?;

    let entries = registry
        .get("accounts")
        .and_then(|v| v.as_array())
        .ok_or_else(|| "accounts.json 缺少 accounts 字段".to_string())?;

    for entry in entries {
        if entry
            .get("id")
            .and_then(|v| v.as_str())
            .map(|s| s == account_id)
            .unwrap_or(false)
        {
            return Ok(entry.clone());
        }
    }

    Err(format!("未找到账号: {}", account_id))
}

pub(crate) fn is_list_sync_pending(data_dir: &Path, data_dir_rel: &str) -> bool {
    let sync_file = data_dir.join(data_dir_rel).join("sync_state.json");
    if !sync_file.exists() {
        return false;
    }

    let content = match std::fs::read_to_string(&sync_file) {
        Ok(s) => s,
        Err(_) => return false,
    };

    let state: serde_json::Value = match serde_json::from_str(&content) {
        Ok(v) => v,
        Err(_) => return false,
    };

    let phase = state
        .get("fullSync")
        .and_then(|v| v.get("phase"))
        .and_then(|v| v.as_str());

    matches!(phase, Some(p) if p != "done")
}

pub(crate) fn conversation_meta_info(jsonl_file: &Path) -> (bool, Option<String>) {
    let raw = match std::fs::read_to_string(jsonl_file) {
        Ok(v) => v,
        Err(_) => return (false, None),
    };
    let has_failed = raw.contains("\"downloadFailed\": true") || raw.contains("\"downloadFailed\":true");
    let created_at = raw.lines().next().and_then(|line| {
        let v: serde_json::Value = serde_json::from_str(line).ok()?;
        v.get("createdAt")?.as_str().map(|s| s.to_string())
    });
    (has_failed, created_at)
}

/// 读取对话 JSONL，收集媒体 ID，删除 JSONL 文件，并清理对应媒体文件和 manifest。
pub(crate) fn delete_jsonl_and_media(account_dir: &Path, bare_id: &str) -> Result<(), String> {
    let conv_file = account_dir
        .join("conversations")
        .join(format!("{}.jsonl", bare_id));
    let mut media_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
    if conv_file.exists() {
        if let Ok(raw) = std::fs::read_to_string(&conv_file) {
            for line in raw.lines() {
                let s = line.trim();
                if s.is_empty() {
                    continue;
                }
                if let Ok(row) = serde_json::from_str::<serde_json::Value>(s) {
                    if let Some(atts) = row.get("attachments").and_then(|v| v.as_array()) {
                        for att in atts {
                            if let Some(mid) = att.get("mediaId").and_then(|v| v.as_str()) {
                                if !mid.is_empty() {
                                    media_ids.insert(mid.to_string());
                                }
                            }
                        }
                    }
                }
            }
        }
        std::fs::remove_file(&conv_file).str_err()?;
    }
    if !media_ids.is_empty() {
        let media_dir = account_dir.join("media");
        for mid in &media_ids {
            let _ = std::fs::remove_file(media_dir.join(mid));
        }
        let manifest = storage::load_media_manifest(account_dir);
        let cleaned: std::collections::HashMap<String, String> = manifest
            .into_iter()
            .filter(|(_url, name)| !media_ids.contains(name))
            .collect();
        let _ = storage::save_media_manifest(account_dir, &cleaned);
    }
    Ok(())
}


// ============================================================================
// 应用入口
// ============================================================================

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default()
        .plugin(
            tauri_plugin_log::Builder::new()
                .max_file_size(5_000_000)
                .rotation_strategy(tauri_plugin_log::RotationStrategy::KeepAll)
                .level(log::LevelFilter::Warn)
                .level_for("gemini_collector_lib", log::LevelFilter::Debug)
                .build(),
        )
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| -> Result<(), Box<dyn std::error::Error>> {
            let app_handle = app.handle().clone();
            let output_dir = app_handle.path().app_data_dir()?;

            worker_host::init_worker_host(app_handle, output_dir)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e))?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::accounts::load_accounts,
            commands::accounts::open_google_login,
            commands::accounts::run_accounts_import,
            commands::accounts::reload_accounts_import,
            commands::accounts::clear_account_data,
            commands::sync::enqueue_job,
            commands::sync::cancel_job,
            export::get_account_export_stats,
            export::get_account_range_bytes,
            export::export_account_zip,
            export::export_account_kelivo,
            export::export_account_kelivo_split,
            export::export_bulk_multi_format,
            import::import_account_zip,
            commands::conversations::delete_conversation,
            commands::conversations::clear_conversation_data,
            commands::conversations::load_conversation_summaries,
            commands::conversations::get_account_media_dir,
            commands::conversations::read_media_file,
            commands::conversations::load_conversation_detail,
            commands::conversations::search_conversations,
            commands::conversations::rebuild_search_index,
            commands::conversations::update_search_index
        ])
        .build(tauri::generate_context!())
        .expect("error while building tauri application");

    app.run(|_app, event| {
        if let tauri::RunEvent::ExitRequested { .. } = event {
            worker_host::shutdown_worker_host();
        }
    });
}
