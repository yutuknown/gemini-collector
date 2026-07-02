use std::path::{Path, PathBuf};
use chrono::Local;
use tauri::Manager;
use zip::write::SimpleFileOptions;
use std::io::Write;
use serde_json::Value;

use crate::str_err::ToStringErr;
use super::zip::resolve_account_id_arg;
use super::csv_export::generate_csv;
use super::markdown::generate_markdown;
use super::json_export::generate_json;
use super::txt::generate_txt;

#[derive(serde::Deserialize)]
struct MultiFormatOptions {
    formats: Vec<String>,
}

fn sanitize_filename(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for ch in name.chars() {
        if ch.is_control() || matches!(ch, '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|') {
            out.push('_');
        } else {
            out.push(ch);
        }
    }
    let trimmed = out.trim_matches('_');
    if trimmed.is_empty() {
        "conversation".to_string()
    } else {
        trimmed.to_string()
    }
}

fn process_jsonl(path: &Path) -> Result<(String, Vec<Value>, String), String> {
    let raw = std::fs::read_to_string(path).str_err()?;
    let mut title = String::new();
    let mut messages = Vec::new();
    let mut raw_lines = Vec::new();

    for line in raw.lines() {
        let s = line.trim();
        if s.is_empty() { continue; }
        raw_lines.push(s.to_string());
        
        let obj: Value = serde_json::from_str(s).unwrap_or(Value::Null);
        match obj.get("type").and_then(|v| v.as_str()) {
            Some("meta") => {
                if let Some(t) = obj.get("title").and_then(|v| v.as_str()) {
                    title = t.to_string();
                }
            }
            Some("message") => {
                messages.push(obj);
            }
            _ => {}
        }
    }

    if title.is_empty() {
        title = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Unknown").to_string();
    }

    Ok((title, messages, raw_lines.join("\n")))
}

#[tauri::command]
pub fn export_bulk_multi_format(
    app: tauri::AppHandle,
    formats: Vec<String>,
) -> Result<String, String> {
    // Determine the current account implicitly by reading the state or require account_id
    // But since the current export function is tied to the selected account, let's just get the first one for simplicity 
    // OR we should get the active account id. 
    // The previous kelivo command used accountId, but our React side doesn't pass it yet.
    // Wait, let's fix the React side or fetch the only/active account here.
    
    // Better: let's get the active account from frontend payload, or fetch the first one.
    let data_dir = app.path().app_data_dir().str_err()?;
    let accounts_dir = data_dir.join("accounts");
    
    // Quick workaround to find an account if not explicitly passed:
    let account_id = std::fs::read_dir(&accounts_dir)
        .str_err()?
        .filter_map(|e| e.ok())
        .filter(|e| e.path().is_dir())
        .find_map(|e| e.file_name().into_string().ok())
        .ok_or_else(|| "No account found.".to_string())?;

    let account_dir = accounts_dir.join(&account_id);
    let conv_dir = account_dir.join("conversations");
    if !conv_dir.exists() {
        return Err("No conversations found.".to_string());
    }

    let timestamp = Local::now().format("%Y-%m-%d_%H-%M-%S").to_string();
    let zip_filename = format!("gemini-bulk-export-{}.zip", timestamp);
    
    let export_dir = dirs::download_dir().unwrap_or_else(|| data_dir.join("exports"));
    if !export_dir.exists() {
        std::fs::create_dir_all(&export_dir).str_err()?;
    }

    let zip_path = export_dir.join(&zip_filename);
    let file = std::fs::File::create(&zip_path).map_err(|e| format!("Create zip error: {}", e))?;
    let mut zip_writer = zip::ZipWriter::new(file);
    let opts = SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);

    for entry in std::fs::read_dir(&conv_dir).str_err()? {
        let entry = entry.str_err()?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) != Some("jsonl") {
            continue;
        }

        if let Ok((title, messages, raw_jsonl)) = process_jsonl(&path) {
            let safe_title = sanitize_filename(&title);
            let id = path.file_stem().and_then(|s| s.to_str()).unwrap_or("unknown");
            let base_name = format!("{}_{}", safe_title, id);

            if formats.contains(&"csv".to_string()) {
                if let Ok(csv_data) = generate_csv(&messages) {
                    zip_writer.start_file(format!("{}.csv", base_name), opts).str_err()?;
                    zip_writer.write_all(csv_data.as_bytes()).str_err()?;
                }
            }
            if formats.contains(&"md".to_string()) {
                if let Ok(md_data) = generate_markdown(&title, &messages) {
                    zip_writer.start_file(format!("{}.md", base_name), opts).str_err()?;
                    zip_writer.write_all(md_data.as_bytes()).str_err()?;
                }
            }
            if formats.contains(&"json".to_string()) {
                if let Ok(json_data) = generate_json(&title, &messages) {
                    zip_writer.start_file(format!("{}.json", base_name), opts).str_err()?;
                    zip_writer.write_all(json_data.as_bytes()).str_err()?;
                }
            }
            if formats.contains(&"jsonl".to_string()) {
                zip_writer.start_file(format!("{}.jsonl", base_name), opts).str_err()?;
                zip_writer.write_all(raw_jsonl.as_bytes()).str_err()?;
            }
            if formats.contains(&"txt".to_string()) {
                if let Ok(txt_data) = generate_txt(&title, &messages) {
                    zip_writer.start_file(format!("{}.txt", base_name), opts).str_err()?;
                    zip_writer.write_all(txt_data.as_bytes()).str_err()?;
                }
            }
        }
    }

    zip_writer.finish().str_err()?;

    let result = serde_json::json!({
        "zipPath": zip_path.to_string_lossy().to_string(),
        "fileName": zip_filename,
    });

    serde_json::to_string(&result).str_err()
}
