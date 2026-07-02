use tauri::Manager;
use crate::str_err::ToStringErr;
use crate::{delete_jsonl_and_media, conversation_meta_info};
use crate::protocol;
use crate::search;

#[tauri::command]
pub fn delete_conversation(
    app: tauri::AppHandle,
    account_id: String,
    conversation_id: String,
) -> Result<(), String> {
    let data_dir = app.path().app_data_dir().str_err()?;
    let account_dir = data_dir.join("accounts").join(&account_id);
    let bare_id = protocol::strip_c_prefix(&conversation_id);

    delete_jsonl_and_media(&account_dir, &bare_id)?;

    let index_file = account_dir.join("conversations.json");
    let new_count: Option<usize> = if index_file.exists() {
        let raw = std::fs::read_to_string(&index_file).str_err()?;
        if let Ok(mut parsed) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(items) = parsed.get_mut("items").and_then(|v| v.as_array_mut()) {
                items.retain(|item| {
                    item.get("id").and_then(|v| v.as_str()) != Some(bare_id.as_str())
                });
                let count = items.len();
                if let Some(obj) = parsed.as_object_mut() {
                    obj.insert("totalCount".to_string(), serde_json::json!(count));
                }
                let serialized = serde_json::to_string_pretty(&parsed).str_err()?;
                std::fs::write(&index_file, serialized).str_err()?;
                Some(count)
            } else {
                None
            }
        } else {
            None
        }
    } else {
        None
    };

    if let Some(count) = new_count {
        let meta_file = account_dir.join("meta.json");
        if meta_file.exists() {
            let raw = std::fs::read_to_string(&meta_file).str_err()?;
            if let Ok(mut meta) = serde_json::from_str::<serde_json::Value>(&raw) {
                if let Some(obj) = meta.as_object_mut() {
                    obj.insert("conversationCount".to_string(), serde_json::json!(count));
                    let serialized = serde_json::to_string_pretty(&meta).str_err()?;
                    std::fs::write(&meta_file, serialized).str_err()?;
                }
            }
        }
    }

    if let Ok(index) = search::open_or_create_index(&account_dir) {
        let _ = search::remove_conversation(&index, &account_dir, &bare_id);
    }

    Ok(())
}

#[tauri::command]
pub fn clear_conversation_data(
    app: tauri::AppHandle,
    account_id: String,
    conversation_id: String,
) -> Result<(), String> {
    let data_dir = app.path().app_data_dir().str_err()?;
    let account_dir = data_dir.join("accounts").join(&account_id);
    let bare_id = protocol::strip_c_prefix(&conversation_id);

    delete_jsonl_and_media(&account_dir, &bare_id)?;

    let index_file = account_dir.join("conversations.json");
    if index_file.exists() {
        let raw = std::fs::read_to_string(&index_file).str_err()?;
        if let Ok(mut parsed) = serde_json::from_str::<serde_json::Value>(&raw) {
            if let Some(items) = parsed.get_mut("items").and_then(|v| v.as_array_mut()) {
                for item in items.iter_mut() {
                    if item.get("id").and_then(|v| v.as_str()) == Some(bare_id.as_str()) {
                        if let Some(obj) = item.as_object_mut() {
                            obj.insert("messageCount".into(), serde_json::json!(0));
                            obj.insert("imageCount".into(), serde_json::json!(0));
                            obj.insert("videoCount".into(), serde_json::json!(0));
                            obj.insert("hasMedia".into(), serde_json::json!(false));
                            obj.insert("lastMessage".into(), serde_json::json!(""));
                        }
                        break;
                    }
                }
                let serialized = serde_json::to_string_pretty(&parsed).str_err()?;
                std::fs::write(&index_file, serialized).str_err()?;
            }
        }
    }

    if let Ok(index) = search::open_or_create_index(&account_dir) {
        let _ = search::remove_conversation(&index, &account_dir, &bare_id);
    }

    Ok(())
}

#[tauri::command]
pub fn load_conversation_summaries(app: tauri::AppHandle, account_id: String) -> Result<String, String> {
    let data_dir = app.path().app_data_dir().str_err()?;
    let account_dir = data_dir.join("accounts").join(&account_id);
    let conv_file = data_dir
        .join("accounts")
        .join(&account_id)
        .join("conversations.json");

    if !conv_file.exists() {
        return Ok("[]".to_string());
    }

    let raw = std::fs::read_to_string(&conv_file).str_err()?;
    let parsed: serde_json::Value = serde_json::from_str(&raw).str_err()?;
    let mut items = parsed
        .get("items")
        .and_then(|v| v.as_array())
        .cloned()
        .unwrap_or_default();

    let conversations_dir = account_dir.join("conversations");
    for item in &mut items {
        let Some(obj) = item.as_object_mut() else {
            continue;
        };
        let status = obj
            .get("status")
            .and_then(|v| v.as_str())
            .map(|v| v.trim())
            .filter(|v| !v.is_empty())
            .unwrap_or("normal")
            .to_string();
        obj.insert(
            "status".to_string(),
            serde_json::Value::String(status),
        );

        let cid = obj
            .get("id")
            .and_then(|v| v.as_str())
            .map(|v| v.trim())
            .unwrap_or("");
        if cid.is_empty() {
            obj.insert("hasFailedData".to_string(), serde_json::Value::Bool(false));
            continue;
        }

        let (has_failed_data, created_at) = conversation_meta_info(&conversations_dir.join(format!("{}.jsonl", cid)));
        obj.insert(
            "hasFailedData".to_string(),
            serde_json::Value::Bool(has_failed_data),
        );
        if let Some(ca) = created_at {
            obj.insert("createdAt".to_string(), serde_json::Value::String(ca));
        }
    }

    serde_json::to_string(&items).str_err()
}

#[tauri::command]
pub fn get_account_media_dir(app: tauri::AppHandle, account_id: String) -> Result<String, String> {
    let data_dir = app.path().app_data_dir().str_err()?;
    let media_dir = data_dir
        .join("accounts")
        .join(account_id)
        .join("media");
    Ok(media_dir.to_string_lossy().to_string())
}

#[tauri::command]
pub fn read_media_file(app: tauri::AppHandle, account_id: String, media_id: String) -> Result<String, String> {
    let data_dir = app.path().app_data_dir().str_err()?;
    let file_path = data_dir
        .join("accounts")
        .join(account_id)
        .join("media")
        .join(&media_id);
    std::fs::read_to_string(&file_path)
        .map_err(|e| format!("读取 media 文件失败 ({}): {}", media_id, e))
}

#[tauri::command]
pub fn update_search_index(
    app: tauri::AppHandle,
    account_id: String,
    conversation_ids: Vec<String>,
) -> Result<String, String> {
    let data_dir = app.path().app_data_dir().str_err()?;
    let account_dir = data_dir.join("accounts").join(&account_id);
    let conversations_dir = account_dir.join("conversations");

    let index = search::open_or_create_index(&account_dir)?;
    let mut indexed = 0u32;
    for cid in &conversation_ids {
        let bare = protocol::strip_c_prefix(cid);
        let jsonl = conversations_dir.join(format!("{}.jsonl", bare));
        if jsonl.exists() {
            search::index_conversation(&index, &account_dir, &bare, &jsonl)?;
            indexed += 1;
        }
    }
    Ok(serde_json::json!({ "indexed": indexed }).to_string())
}

#[tauri::command]
pub fn search_conversations(
    app: tauri::AppHandle,
    account_id: String,
    query: String,
    limit: Option<u32>,
) -> Result<String, String> {
    let data_dir = app.path().app_data_dir().str_err()?;
    let account_dir = data_dir.join("accounts").join(&account_id);

    let index = search::open_or_create_index(&account_dir)?;
    let results = search::search_messages(&index, &query, limit.unwrap_or(50))?;
    serde_json::to_string(&results).str_err()
}

#[tauri::command]
pub fn rebuild_search_index(app: tauri::AppHandle, account_id: String) -> Result<String, String> {
    let data_dir = app.path().app_data_dir().str_err()?;
    let account_dir = data_dir.join("accounts").join(&account_id);
    let conversations_dir = account_dir.join("conversations");

    let search_idx_dir = account_dir.join("search_index");
    if search_idx_dir.exists() {
        std::fs::remove_dir_all(&search_idx_dir).str_err()?;
    }
    let search_mtimes = account_dir.join("search_mtimes.json");
    if search_mtimes.exists() {
        let _ = std::fs::remove_file(&search_mtimes);
    }

    let index = search::open_or_create_index(&account_dir)?;
    let count = search::index_all(&index, &account_dir, &conversations_dir)?;
    let _ = search::merge_segments(&index);
    Ok(serde_json::json!({ "indexed": count }).to_string())
}

#[tauri::command]
pub fn load_conversation_detail(
    app: tauri::AppHandle,
    account_id: String,
    conversation_id: String,
) -> Result<String, String> {
    let data_dir = app.path().app_data_dir().str_err()?;
    let bare_id = protocol::strip_c_prefix(&conversation_id);
    if bare_id.is_empty() {
        return Ok("null".to_string());
    }

    let jsonl_file = data_dir
        .join("accounts")
        .join(&account_id)
        .join("conversations")
        .join(format!("{}.jsonl", bare_id));

    if !jsonl_file.exists() {
        return Ok("null".to_string());
    }

    let raw = std::fs::read_to_string(&jsonl_file).str_err()?;
    let mut meta: Option<serde_json::Value> = None;
    let mut messages: Vec<serde_json::Value> = Vec::new();
    let mut parse_error_count: usize = 0;
    let mut parse_error_lines: Vec<usize> = Vec::new();

    for (idx, line) in raw.lines().enumerate() {
        let s = line.trim();
        if s.is_empty() {
            continue;
        }
        let row: serde_json::Value = match serde_json::from_str(s) {
            Ok(v) => v,
            Err(_) => {
                parse_error_count += 1;
                if parse_error_lines.len() < 5 {
                    parse_error_lines.push(idx + 1);
                }
                continue;
            }
        };
        match row.get("type").and_then(|v| v.as_str()) {
            Some("meta") => {
                if meta.is_none() {
                    meta = Some(row);
                }
            }
            Some("message") => messages.push(row),
            _ => {}
        }
    }

    let parse_warning = if parse_error_count > 0 {
        let sample_line_str = if parse_error_lines.is_empty() {
            String::new()
        } else {
            format!(
                "（示例行: {}）",
                parse_error_lines
                    .iter()
                    .map(|n| n.to_string())
                    .collect::<Vec<String>>()
                    .join(", ")
            )
        };
        let warning = format!(
            "本地会话数据有 {} 行解析失败{}，已跳过。建议点击该会话右侧同步按钮修复。",
            parse_error_count, sample_line_str
        );
        log::warn!(
            "[load_conversation_detail] account={} conversation={} parse_errors={} lines={:?}",
            protocol::mask_email(&account_id), bare_id, parse_error_count, parse_error_lines
        );
        Some(warning)
    } else {
        None
    };

    let media_dir = data_dir
        .join("accounts")
        .join(&account_id)
        .join("media");
    for msg in messages.iter_mut() {
        if let Some(atts) = msg.get_mut("attachments").and_then(|v| v.as_array_mut()) {
            for att in atts.iter_mut() {
                if let Some(obj) = att.as_object_mut() {
                    if !obj.contains_key("size") {
                        if let Some(media_id) = obj.get("mediaId").and_then(|v| v.as_str()) {
                            if !media_id.is_empty() {
                                let file_path = media_dir.join(media_id);
                                if let Ok(meta_fs) = std::fs::metadata(&file_path) {
                                    obj.insert("size".to_string(), serde_json::Value::Number(meta_fs.len().into()));
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    let meta_val = meta.unwrap_or_else(|| serde_json::json!({}));
    let title = meta_val
        .get("title")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let created_at = meta_val
        .get("createdAt")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let updated_at = meta_val
        .get("updatedAt")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let remote_hash = meta_val.get("remoteHash").cloned().unwrap_or(serde_json::Value::Null);
    let account_id_meta = meta_val
        .get("accountId")
        .and_then(|v| v.as_str())
        .unwrap_or(&account_id)
        .to_string();

    let conversation = serde_json::json!({
        "id": bare_id,
        "accountId": account_id_meta,
        "title": title,
        "createdAt": created_at,
        "updatedAt": updated_at,
        "remoteHash": remote_hash,
        "parseWarning": parse_warning,
        "messages": messages,
    });

    serde_json::to_string(&conversation).str_err()
}
