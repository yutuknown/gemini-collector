use std::path::Path;
use tauri::{Manager, Emitter};
use crate::export::zip::value_to_non_empty_string;
use crate::str_err::ToStringErr;
use crate::protocol;
use crate::storage;
use crate::cookies;
use crate::worker_host;
use crate::{is_list_sync_pending, read_account_registry_entry};

#[tauri::command]
pub fn clear_account_data(
    app: tauri::AppHandle,
    account_id: Option<String>,
    #[allow(non_snake_case)] accountId: Option<String>,
) -> Result<String, String> {
    let account_id = account_id
        .or(accountId)
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .ok_or_else(|| "缺少 account_id/accountId 参数".to_string())?;

    let data_dir = app.path().app_data_dir().str_err()?;
    let account_dir = data_dir.join("accounts").join(&account_id);
    let conversations_dir = account_dir.join("conversations");
    let media_dir = account_dir.join("media");
    let conversations_file = account_dir.join("conversations.json");
    let sync_state_file = account_dir.join("sync_state.json");
    let media_manifest_file = account_dir.join("media_manifest.json");
    let meta_file = account_dir.join("meta.json");

    if conversations_dir.exists() {
        std::fs::remove_dir_all(&conversations_dir).str_err()?;
    }
    if media_dir.exists() {
        std::fs::remove_dir_all(&media_dir).str_err()?;
    }
    if conversations_file.exists() {
        std::fs::remove_file(&conversations_file).str_err()?;
    }
    if sync_state_file.exists() {
        std::fs::remove_file(&sync_state_file).str_err()?;
    }
    if media_manifest_file.exists() {
        std::fs::remove_file(&media_manifest_file).str_err()?;
    }
    // 清理搜索索引
    let search_idx_dir = account_dir.join("search_index");
    let _ = std::fs::remove_dir_all(&search_idx_dir);
    let search_mtimes = account_dir.join("search_mtimes.json");
    let _ = std::fs::remove_file(&search_mtimes);

    std::fs::create_dir_all(&conversations_dir).str_err()?;
    std::fs::create_dir_all(&media_dir).str_err()?;

    // Keep account mapping while resetting local sync counters in meta.
    let registry_entry = read_account_registry_entry(&data_dir, &account_id).ok();
    let email_from_registry = registry_entry
        .as_ref()
        .and_then(|v| value_to_non_empty_string(v.get("email")));
    let authuser_from_registry = registry_entry
        .as_ref()
        .and_then(|v| value_to_non_empty_string(v.get("authuser")));

    let mut meta_val = if meta_file.exists() {
        let raw = std::fs::read_to_string(&meta_file).str_err()?;
        serde_json::from_str::<serde_json::Value>(&raw).unwrap_or_else(|_| serde_json::json!({}))
    } else {
        serde_json::json!({})
    };
    if !meta_val.is_object() {
        meta_val = serde_json::json!({});
    }
    let obj = meta_val
        .as_object_mut()
        .ok_or_else(|| "meta.json 格式错误".to_string())?;

    let email = obj
        .get("email")
        .and_then(|v| value_to_non_empty_string(Some(v)))
        .or(email_from_registry)
        .unwrap_or_default();
    let name = obj
        .get("name")
        .and_then(|v| value_to_non_empty_string(Some(v)))
        .unwrap_or_else(|| {
            if email.is_empty() {
                account_id.clone()
            } else {
                email.split('@').next().unwrap_or(&account_id).to_string()
            }
        });
    let avatar_text = obj
        .get("avatarText")
        .and_then(|v| value_to_non_empty_string(Some(v)))
        .unwrap_or_else(|| {
            name.chars()
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_else(|| "?".to_string())
        });
    let avatar_color = obj
        .get("avatarColor")
        .and_then(|v| value_to_non_empty_string(Some(v)))
        .unwrap_or_else(|| "#667eea".to_string());
    let authuser = obj
        .get("authuser")
        .and_then(|v| value_to_non_empty_string(Some(v)))
        .or(authuser_from_registry);

    obj.insert("version".to_string(), serde_json::json!(1));
    obj.insert("id".to_string(), serde_json::json!(account_id));
    obj.insert("name".to_string(), serde_json::json!(name));
    obj.insert("email".to_string(), serde_json::json!(email));
    obj.insert("avatarText".to_string(), serde_json::json!(avatar_text));
    obj.insert("avatarColor".to_string(), serde_json::json!(avatar_color));
    obj.insert("conversationCount".to_string(), serde_json::json!(0));
    obj.insert("remoteConversationCount".to_string(), serde_json::Value::Null);
    obj.insert("lastSyncAt".to_string(), serde_json::Value::Null);
    obj.insert("lastSyncResult".to_string(), serde_json::Value::Null);
    obj.insert(
        "authuser".to_string(),
        authuser
            .map(serde_json::Value::String)
            .unwrap_or(serde_json::Value::Null),
    );

    let serialized = serde_json::to_string_pretty(&meta_val).str_err()?;
    std::fs::write(&meta_file, serialized).str_err()?;

    Ok("{\"status\":\"ok\"}".to_string())
}

#[tauri::command]
pub fn load_accounts(app: tauri::AppHandle) -> Result<String, String> {
    let data_dir = app.path().app_data_dir().str_err()?;
    let accounts_file = data_dir.join("accounts.json");

    if !accounts_file.exists() {
        return Ok("[]".to_string());
    }

    let registry: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&accounts_file).str_err()?,
    )
    .str_err()?;

    let entries = match registry.get("accounts").and_then(|v| v.as_array()) {
        Some(a) => a.clone(),
        None => return Ok("[]".to_string()),
    };

    let mut result: Vec<serde_json::Value> = Vec::new();
    for entry in &entries {
        let data_dir_rel = entry
            .get("dataDir")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let list_sync_pending = is_list_sync_pending(&data_dir, data_dir_rel);
        let meta_file = data_dir.join(data_dir_rel).join("meta.json");

        if meta_file.exists() {
            if let Ok(s) = std::fs::read_to_string(&meta_file) {
                if let Ok(mut v) = serde_json::from_str::<serde_json::Value>(&s) {
                    if let Some(obj) = v.as_object_mut() {
                        obj.insert(
                            "listSyncPending".to_string(),
                            serde_json::Value::Bool(list_sync_pending),
                        );
                    }
                    result.push(v);
                    continue;
                }
            }
        }

        let id = entry
            .get("id")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");
        let email = entry.get("email").and_then(|v| v.as_str()).unwrap_or("");
        let authuser = entry.get("authuser").and_then(|v| v.as_str());
        let name = email.split('@').next().unwrap_or(id);
        let avatar = name
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_else(|| "?".to_string());
        result.push(serde_json::json!({
            "id": id,
            "name": name,
            "email": email,
            "avatarText": avatar,
            "avatarColor": "#667eea",
            "conversationCount": 0,
            "remoteConversationCount": null,
            "lastSyncAt": null,
            "lastSyncResult": null,
            "authuser": authuser,
            "listSyncPending": list_sync_pending,
        }));
    }

    serde_json::to_string(&result).str_err()
}

#[cfg(target_os = "windows")]
fn extract_cookies_via_cookie_manager(
    webview_window: &tauri::WebviewWindow,
) -> Result<std::collections::HashMap<String, String>, String> {
    use std::collections::HashMap;

    let urls = vec![
        "https://gemini.google.com\0",
        "https://accounts.google.com\0",
        "https://www.google.com\0",
    ];

    let mut all_cookies = HashMap::new();

    for url in &urls {
        let (tx, rx) = std::sync::mpsc::channel::<Result<HashMap<String, String>, String>>();
        let url_owned = url.to_string();

        webview_window
            .with_webview(move |platform_webview| {
                use webview2_com::GetCookiesCompletedHandler;
                use webview2_com::Microsoft::Web::WebView2::Win32::*;
                use windows_core::{Interface, PCWSTR};

                unsafe {
                    let controller = platform_webview.controller();
                    let core: ICoreWebView2 = controller.CoreWebView2().unwrap();
                    let core2: ICoreWebView2_2 = core.cast().unwrap();
                    let cookie_manager = core2.CookieManager().unwrap();

                    let tx_clone = tx.clone();
                    let handler = GetCookiesCompletedHandler::create(Box::new(
                        move |hr, cookie_list| {
                            if hr.is_err() {
                                let _ =
                                    tx_clone.send(Err(format!("GetCookies HRESULT: {:?}", hr)));
                                return Ok(());
                            }
                            let mut cookies = HashMap::new();
                            if let Some(list) = cookie_list {
                                let mut count: u32 = 0;
                                list.Count(&mut count).ok();
                                for i in 0..count {
                                    if let Ok(cookie) = list.GetValueAtIndex(i) {
                                        let mut name_ptr = windows_core::PWSTR::null();
                                        let mut value_ptr = windows_core::PWSTR::null();
                                        let mut domain_ptr = windows_core::PWSTR::null();
                                        cookie.Name(&mut name_ptr).ok();
                                        cookie.Value(&mut value_ptr).ok();
                                        cookie.Domain(&mut domain_ptr).ok();
                                        let name = name_ptr.to_string().unwrap_or_default();
                                        let value = value_ptr.to_string().unwrap_or_default();
                                        let domain = domain_ptr.to_string().unwrap_or_default();
                                        if domain.contains("google.com") {
                                            cookies.insert(name, value);
                                        }
                                    }
                                }
                            }
                            let _ = tx_clone.send(Ok(cookies));
                            Ok(())
                        },
                    ));

                    let uri_wide: Vec<u16> = url_owned.encode_utf16().collect();
                    cookie_manager
                        .GetCookies(PCWSTR(uri_wide.as_ptr()), &handler)
                        .unwrap();
                }
            })
            .map_err(|e| format!("with_webview 失败: {}", e))?;

        let cookies = rx
            .recv_timeout(std::time::Duration::from_secs(10))
            .map_err(|_| "Cookie 提取超时".to_string())??;

        log::info!(
            "GetCookies for {} returned {} cookies",
            url.trim_end_matches('\0'),
            cookies.len()
        );
        all_cookies.extend(cookies);
    }

    Ok(all_cookies)
}

#[cfg(target_os = "windows")]
#[tauri::command]
pub async fn open_google_login(app: tauri::AppHandle) -> Result<String, String> {
    use tauri::webview::PageLoadEvent;

    let data_dir = app.path().app_data_dir().str_err()?;
    let webview_data_dir = data_dir.join("webview_session");
    std::fs::create_dir_all(&webview_data_dir).str_err()?;

    if app.get_webview_window("google_login").is_some() {
        return Err("登录窗口已打开".to_string());
    }

    let (tx, mut rx) = tokio::sync::mpsc::channel::<()>(4);

    let login_window = tauri::WebviewWindowBuilder::new(
        &app,
        "google_login",
        tauri::WebviewUrl::External(
            "https://accounts.google.com/ServiceLogin?continue=https%3A%2F%2Fgemini.google.com%2Fapp"
                .parse()
                .expect("invalid login URL"),
        ),
    )
    .title("使用 Google 登录 Gemini")
    .inner_size(500.0, 700.0)
    .data_directory(webview_data_dir.clone())
    .on_page_load(move |_webview, payload| {
        if !matches!(payload.event(), PageLoadEvent::Finished) {
            return;
        }
        let url_str = payload.url().to_string();
        if let Ok(url) = url::Url::parse(&url_str) {
            if url.host_str() == Some("gemini.google.com") && url.path().starts_with("/app") {
                let _ = tx.try_send(());
            }
        }
    })
    .build()
    .map_err(|e| format!("创建登录窗口失败: {}", e))?;

    let key_cookies = ["__Secure-1PSID", "__Secure-1PSIDTS"];

    let cookies = loop {
        match rx.recv().await {
            Some(()) => {
                log::info!("检测到用户到达 gemini.google.com/app，通过 CookieManager 提取 Cookie...");

                match extract_cookies_via_cookie_manager(&login_window) {
                    Ok(c) if key_cookies.iter().any(|k| c.contains_key(*k)) => {
                        let keys: Vec<_> = c.keys().cloned().collect();
                        log::info!("CookieManager 提取成功，共 {} 个 cookie, keys={:?}", c.len(), keys);
                        break c;
                    }
                    Ok(c) => {
                        log::info!(
                            "已提取 {} 个 cookies，缺少关键登录态，继续等待",
                            c.len()
                        );
                    }
                    Err(e) => log::warn!("CookieManager 提取失败: {}", e),
                }
            }
            None => {
                let _ = app.emit("login_cancelled", ());
                return Err("用户取消登录".to_string());
            }
        }
    };

    let _ = login_window.hide();

    log::info!("开始调用 ListAccounts，cookie 数量={}", cookies.len());
    let mappings = match cookies::list_accounts::discover_email_authuser_mapping(&cookies).await {
        Ok(m) => {
            log::info!("ListAccounts 返回 {} 个账号映射", m.len());
            m
        }
        Err(e) => {
            log::warn!("ListAccounts 调用失败: {}", e);
            return Err(format!("账号发现失败: {}", e));
        }
    };

    if mappings.is_empty() {
        log::warn!("ListAccounts 返回空映射，关闭登录窗口");
        let _ = login_window.close();
        return Err("未发现已登录的 Gemini 账号".to_string());
    }

    let m = &mappings[0];
    let account_id = protocol::email_to_account_id(&m.email);
    log::info!("写入账号数据: account_id={}", protocol::mask_email(&account_id));
    let account_dir = data_dir.join("accounts").join(&account_id);
    std::fs::create_dir_all(account_dir.join("conversations")).str_err()?;
    std::fs::create_dir_all(account_dir.join("media")).str_err()?;

    let name = m
        .email
        .split('@')
        .next()
        .unwrap_or(&account_id)
        .to_string();
    let avatar_text = name
        .chars()
        .next()
        .map(|c| c.to_uppercase().to_string())
        .unwrap_or_else(|| "?".to_string());

    let info = serde_json::json!({
        "version": 1,
        "id": account_id,
        "email": m.email,
        "name": name,
        "avatarText": avatar_text,
        "avatarColor": "#667eea",
        "conversationCount": 0,
        "remoteConversationCount": serde_json::Value::Null,
        "lastSyncAt": serde_json::Value::Null,
        "lastSyncResult": serde_json::Value::Null,
        "authuser": m.authuser,
    });

    storage::write_accounts_json(&data_dir, &info).map_err(|e| {
        log::warn!("写入 accounts.json 失败: {}", e);
        e.to_string()
    })?;
    storage::write_account_meta(&account_dir, &info).map_err(|e| {
        log::warn!("写入 meta.json 失败: {}", e);
        e.to_string()
    })?;
    log::info!("账号数据写入成功，关闭登录窗口并通知前端");

    if let Err(e) = worker_host::set_worker_cookies(cookies).await {
        log::warn!("注入 cookies 到 WorkerHost 失败: {}", e);
    } else {
        log::info!("cookies 已注入 WorkerHost");
    }

    let _ = login_window.close();

    let _ = app.emit(
        "login_complete",
        serde_json::json!({ "accountId": account_id }),
    );

    Ok(serde_json::json!({
        "status": "ok",
        "accountId": account_id,
        "email": m.email,
    })
    .to_string())
}

#[cfg(not(target_os = "windows"))]
#[tauri::command]
pub async fn open_google_login(_app: tauri::AppHandle) -> Result<String, String> {
    Err("WebView 登录仅支持 Windows 平台".to_string())
}

#[tauri::command]
pub async fn run_accounts_import(app: tauri::AppHandle) -> Result<String, String> {
    let data_dir = app.path().app_data_dir().str_err()?;

    let all_cookies = tokio::task::spawn_blocking(|| {
        cookies::get_cookies_from_local_browser()
    })
    .await
    .map_err(|e| format!("cookies 读取任务失败: {}", e))?
    .map_err(|e| format!("cookies 读取失败: {}", e))?;

    if all_cookies.is_empty() {
        return Err("未能从浏览器读取到 cookies，请确保 Chrome 已登录 Gemini".to_string());
    }

    let mappings =
        cookies::list_accounts::discover_email_authuser_mapping(&all_cookies)
            .await
            .map_err(|e| format!("账号发现失败: {}", e))?;

    if mappings.is_empty() {
        return Err("未发现已登录的 Gemini 账号".to_string());
    }

    let mut imported_ids: Vec<String> = Vec::new();
    for m in &mappings {
        let account_id = protocol::email_to_account_id(&m.email);
        let account_dir = data_dir.join("accounts").join(&account_id);
        std::fs::create_dir_all(account_dir.join("conversations")).str_err()?;
        std::fs::create_dir_all(account_dir.join("media")).str_err()?;

        let name = m.email.split('@').next().unwrap_or(&account_id).to_string();
        let avatar_text = name
            .chars()
            .next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_else(|| "?".to_string());

        let info = serde_json::json!({
            "version": 1,
            "id": account_id,
            "email": m.email,
            "name": name,
            "avatarText": avatar_text,
            "avatarColor": "#667eea",
            "conversationCount": 0,
            "remoteConversationCount": serde_json::Value::Null,
            "lastSyncAt": serde_json::Value::Null,
            "lastSyncResult": serde_json::Value::Null,
            "authuser": m.authuser,
        });

        storage::write_accounts_json(&data_dir, &info).str_err()?;
        storage::write_account_meta(&account_dir, &info).str_err()?;
        imported_ids.push(account_id);
    }

    Ok(serde_json::json!({
        "status": "ok",
        "imported": imported_ids.len(),
        "accounts": imported_ids,
    })
    .to_string())
}

#[tauri::command]
pub async fn reload_accounts_import(app: tauri::AppHandle) -> Result<String, String> {
    let data_dir = app.path().app_data_dir().str_err()?;

    let all_cookies = tokio::task::spawn_blocking(|| cookies::get_cookies_from_local_browser())
        .await
        .map_err(|e| format!("cookies 读取任务失败: {}", e))?
        .map_err(|e| format!("cookies 读取失败: {}", e))?;

    if all_cookies.is_empty() {
        return Err("未能从浏览器读取到 cookies，请确保 Chrome 已登录 Gemini".to_string());
    }

    let mappings = cookies::list_accounts::discover_email_authuser_mapping(&all_cookies)
        .await
        .map_err(|e| format!("账号发现失败: {}", e))?;

    if mappings.is_empty() {
        return Err("未发现已登录的 Gemini 账号".to_string());
    }

    let now_iso = chrono::Utc::now().to_rfc3339();
    let existing_entries: std::collections::HashMap<String, serde_json::Value> = {
        let f = data_dir.join("accounts.json");
        if f.exists() {
            std::fs::read_to_string(&f).ok()
                .and_then(|c| serde_json::from_str::<serde_json::Value>(&c).ok())
                .and_then(|d| d.get("accounts")?.as_array().cloned())
                .unwrap_or_default()
                .into_iter()
                .filter_map(|v| {
                    let id = v.get("id")?.as_str()?.to_string();
                    Some((id, v))
                })
                .collect()
        } else {
            std::collections::HashMap::new()
        }
    };

    let mut new_account_entries: Vec<serde_json::Value> = Vec::new();
    let mut imported_ids: Vec<String> = Vec::new();

    for m in &mappings {
        let account_id = protocol::email_to_account_id(&m.email);
        let account_dir = data_dir.join("accounts").join(&account_id);
        std::fs::create_dir_all(account_dir.join("conversations")).str_err()?;
        std::fs::create_dir_all(account_dir.join("media")).str_err()?;

        let existing_meta: serde_json::Value = {
            let f = account_dir.join("meta.json");
            if f.exists() {
                std::fs::read_to_string(&f).ok()
                    .and_then(|c| serde_json::from_str(&c).ok())
                    .unwrap_or(serde_json::json!({}))
            } else {
                serde_json::json!({})
            }
        };
        let get_meta = |key: &str| -> serde_json::Value {
            existing_meta.get(key).cloned().unwrap_or(serde_json::Value::Null)
        };

        let name = existing_meta.get("name")
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| m.email.split('@').next().unwrap_or(&account_id))
            .to_string();
        let avatar_text = name.chars().next()
            .map(|c| c.to_uppercase().to_string())
            .unwrap_or_else(|| "?".to_string());
        let avatar_color = existing_meta.get("avatarColor")
            .and_then(|v| v.as_str())
            .unwrap_or("#667eea")
            .to_string();

        let meta = serde_json::json!({
            "version": 1,
            "id": account_id,
            "email": m.email,
            "name": name,
            "avatarText": avatar_text,
            "avatarColor": avatar_color,
            "conversationCount": get_meta("conversationCount"),
            "remoteConversationCount": get_meta("remoteConversationCount"),
            "lastSyncAt": get_meta("lastSyncAt"),
            "lastSyncResult": get_meta("lastSyncResult"),
            "authuser": m.authuser,
        });
        std::fs::write(
            account_dir.join("meta.json"),
            serde_json::to_string_pretty(&meta).str_err()?,
        ).str_err()?;

        let added_at = existing_entries.get(&account_id)
            .and_then(|v| v.get("addedAt").and_then(|v| v.as_str()))
            .unwrap_or(&now_iso)
            .to_string();

        new_account_entries.push(serde_json::json!({
            "id": account_id,
            "email": m.email,
            "addedAt": added_at,
            "dataDir": format!("accounts/{}", account_id),
            "authuser": m.authuser,
        }));
        imported_ids.push(account_id);
    }

    let accounts_data = serde_json::json!({
        "version": 1,
        "updatedAt": now_iso,
        "accounts": new_account_entries,
    });
    std::fs::write(
        data_dir.join("accounts.json"),
        serde_json::to_string_pretty(&accounts_data).str_err()?,
    ).str_err()?;

    Ok(serde_json::json!({
        "status": "ok",
        "imported": imported_ids.len(),
        "accounts": imported_ids,
    }).to_string())
}
