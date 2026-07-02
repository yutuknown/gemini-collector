use crate::cookies::list_accounts;
use crate::protocol::email_to_account_id;

use super::GeminiExporter;
use super::models::{AccountInfo, UserOption};

impl GeminiExporter {
    // ========================================================================
    // 账号信息
    // ========================================================================

    /// 解析当前账号信息。
    pub async fn resolve_account_info(&mut self) -> Result<AccountInfo, String> {
        let mut email: Option<String> = None;

        self.ensure_authuser().await?;
        let authuser_str = self
            .authuser
            .as_ref()
            .filter(|s| s.chars().all(|c| c.is_ascii_digit()))
            .cloned();

        // 如果有外部指定的 account_id
        if let Some(ref override_id) = self.account_id_override {
            email = self
                .account_email_override
                .clone()
                .or_else(|| {
                    self.user_spec
                        .as_ref()
                        .filter(|s| s.contains('@'))
                        .map(|s| s.to_lowercase())
                });

            let name = email
                .as_ref()
                .map(|e| e.split('@').next().unwrap_or("").to_string())
                .unwrap_or_else(|| override_id.clone());
            let avatar_text = name
                .chars()
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_else(|| "?".to_string());

            return Ok(AccountInfo {
                id: override_id.clone(),
                email: email.unwrap_or_default(),
                name,
                avatar_text,
                avatar_color: "#667eea".to_string(),
                conversation_count: 0,
                remote_conversation_count: None,
                last_sync_at: None,
                last_sync_result: None,
                authuser: authuser_str,
            });
        }

        // 从 user_spec 或 ListAccounts 获取 email
        if let Some(ref spec) = self.user_spec {
            if spec.contains('@') {
                email = Some(spec.to_lowercase());
            }
        }

        if email.is_none() {
            if let Ok(mappings) =
                list_accounts::discover_email_authuser_mapping(&self.cookies).await
            {
                if let Some(ref au) = authuser_str {
                    for m in &mappings {
                        if m.authuser.as_ref() == Some(au) {
                            email = Some(m.email.clone());
                            break;
                        }
                    }
                }
                if email.is_none() && !mappings.is_empty() {
                    email = Some(mappings[0].email.clone());
                }
            }
        }

        if let Some(ref e) = email {
            let safe_id = email_to_account_id(e);
            let name = e.split('@').next().unwrap_or("").to_string();
            let avatar_text = name
                .chars()
                .next()
                .map(|c| c.to_uppercase().to_string())
                .unwrap_or_else(|| "?".to_string());

            return Ok(AccountInfo {
                id: safe_id,
                email: e.clone(),
                name,
                avatar_text,
                avatar_color: "#667eea".to_string(),
                conversation_count: 0,
                remote_conversation_count: None,
                last_sync_at: None,
                last_sync_result: None,
                authuser: authuser_str,
            });
        }

        // 兜底
        let authuser = authuser_str.unwrap_or_else(|| "0".to_string());
        let acc_id = format!("user_{}", authuser);
        Ok(AccountInfo {
            id: acc_id.clone(),
            email: String::new(),
            name: acc_id,
            avatar_text: "U".to_string(),
            avatar_color: "#667eea".to_string(),
            conversation_count: 0,
            remote_conversation_count: None,
            last_sync_at: None,
            last_sync_result: None,
            authuser: Some(authuser),
        })
    }

    /// 列出可选邮箱及其 authuser 映射。
    pub async fn list_user_options(&self) -> Result<Vec<UserOption>, String> {
        let mappings =
            list_accounts::discover_email_authuser_mapping(&self.cookies).await?;

        // 去重
        let mut dedup = std::collections::HashMap::<String, &list_accounts::AccountMapping>::new();
        for item in &mappings {
            if item.email.is_empty() {
                continue;
            }
            dedup
                .entry(item.email.clone())
                .and_modify(|existing| {
                    if existing.authuser.is_none() && item.authuser.is_some() {
                        *existing = item;
                    }
                })
                .or_insert(item);
        }

        let mut result = Vec::new();
        for (email, item) in &dedup {
            let mut gemini_ok: Option<bool> = None;
            let mut fsid: Option<String> = None;

            if let Some(ref au) = item.authuser {
                let mut probe = GeminiExporter::new(
                    self.cookies.clone(),
                    Some(au.clone()),
                    None,
                    None,
                );
                match probe.init_auth().await {
                    Ok(()) => {
                        gemini_ok = Some(true);
                        fsid = probe.fsid.clone();
                    }
                    Err(_) => {
                        gemini_ok = Some(false);
                    }
                }
            }

            result.push(UserOption {
                email: email.clone(),
                authuser: item.authuser.clone(),
                gemini_ok,
                f_sid: fsid,
                redirect_url: item.redirect_url.clone(),
            });
        }

        result.sort_by(|a, b| {
            let a_none = a.authuser.is_none() as u8;
            let b_none = b.authuser.is_none() as u8;
            a_none.cmp(&b_none).then_with(|| {
                let a_num: u32 = a
                    .authuser
                    .as_ref()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(999);
                let b_num: u32 = b
                    .authuser
                    .as_ref()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(999);
                a_num.cmp(&b_num)
            }).then_with(|| a.email.cmp(&b.email))
        });

        Ok(result)
    }
}
