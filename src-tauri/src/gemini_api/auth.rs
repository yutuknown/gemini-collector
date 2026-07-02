use regex::Regex;
use std::sync::OnceLock;

use crate::browser_info;
use crate::cookies::list_accounts;
use crate::protocol::{diagnose_auth_page, GEMINI_BASE};
use crate::str_err::ToStringErr;

use super::GeminiExporter;

// ============================================================================
// 正则编译缓存
// ============================================================================

fn at_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#""SNlM0e":"([^"]+)""#).unwrap())
}

fn bl_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#""cfb2h":"([^"]+)""#).unwrap())
}

fn fsid_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r#""FdrFJe":"(-?\d+)""#).unwrap())
}

fn title_re() -> &'static Regex {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap())
}

impl GeminiExporter {
    /// 从 Gemini 页面提取认证参数 (at, bl, f.sid)。
    pub async fn init_auth(&mut self) -> Result<(), String> {
        log::info!("获取认证参数...");
        self.ensure_authuser().await?; // 对应 Python _authuser_params() 的懒解析
        let params = self.authuser_params();
        if let Some(ref au) = self.authuser {
            log::info!("  使用 authuser: {}", au);
            let _ = &params; // already includes authuser
        }

        let url = format!("{}/app", GEMINI_BASE);
        let navigate_headers: Vec<(&str, &str)> = vec![
            ("accept", browser_info::NAVIGATE_ACCEPT),
            ("sec-fetch-dest", browser_info::NAVIGATE_SEC_FETCH_DEST),
            ("sec-fetch-mode", browser_info::NAVIGATE_SEC_FETCH_MODE),
            ("sec-fetch-site", browser_info::NAVIGATE_SEC_FETCH_SITE),
            ("sec-fetch-user", browser_info::NAVIGATE_SEC_FETCH_USER),
            ("upgrade-insecure-requests", browser_info::NAVIGATE_UPGRADE_INSECURE_REQUESTS),
            ("x-browser-channel", browser_info::NAVIGATE_X_BROWSER_CHANNEL),
            ("x-browser-year", browser_info::browser_year()),
            ("x-browser-copyright", browser_info::browser_copyright()),
        ];
        let resp = self
            .client_get_with_retry(
                &url,
                &params,
                6,
                &navigate_headers,
            )
            .await?;

        let status = resp.status();
        let final_url = resp.url().to_string();
        let html = resp.text().await.str_err()?;

        if !status.is_success() {
            return Err(format!("获取 Gemini 页面失败: HTTP {}", status.as_u16()));
        }

        // 提取 SNlM0e (at token)
        match at_re().captures(&html) {
            Some(caps) => {
                self.at = Some(caps[1].to_string());
            }
            None => {
                let page_title = title_re()
                    .captures(&html)
                    .map(|c| c[1].split_whitespace().collect::<Vec<_>>().join(" "))
                    .unwrap_or_else(|| "-".to_string());
                let diagnosis = diagnose_auth_page(&html, &final_url);
                return Err(format!(
                    "无法提取 CSRF token (SNlM0e); url={}; title={}; hint={}",
                    final_url, page_title, diagnosis
                ));
            }
        }

        // 提取 cfb2h (bl)
        self.bl = bl_re()
            .captures(&html)
            .map(|c| c[1].to_string())
            .or_else(|| {
                Some("boq_assistant-bard-web-server_20260210.04_p0".to_string())
            });

        // 提取 FdrFJe (fsid)
        self.fsid = fsid_re()
            .captures(&html)
            .map(|c| c[1].to_string())
            .or_else(|| Some("0".to_string()));

        Ok(())
    }

    // ========================================================================
    // authuser 解析
    // ========================================================================

    /// 解析用户指定账号：支持索引(0/1/2...)或邮箱。
    pub async fn resolve_authuser(&mut self) -> Result<(), String> {
        let user_spec = match &self.user_spec {
            Some(s) => s.clone(),
            None => return Ok(()),
        };

        // 纯数字直接当 authuser
        if user_spec.chars().all(|c| c.is_ascii_digit()) {
            self.authuser = Some(user_spec);
            return Ok(());
        }

        let email = user_spec.to_lowercase();

        // 优先走 ListAccounts 映射
        match list_accounts::discover_email_authuser_mapping(&self.cookies).await {
            Ok(mappings) => {
                for item in &mappings {
                    if item.email == email {
                        if let Some(ref au) = item.authuser {
                            self.authuser = Some(au.clone());
                            log::info!("  authuser: {} (ListAccounts 映射)", au);
                            return Ok(());
                        }
                    }
                }
            }
            Err(_) => {}
        }

        // 尝试通过页面内容匹配
        for idx in 0..10 {
            let params = vec![("authuser", idx.to_string())];
            match self
                .client_get_with_retry(
                    &format!("{}/app", GEMINI_BASE),
                    &params,
                    1,
                    &[],
                )
                .await
            {
                Ok(resp) => {
                    let text = resp.text().await.unwrap_or_default();
                    if text.to_lowercase().contains(&email) {
                        self.authuser = Some(idx.to_string());
                        log::info!("  authuser: {} (邮箱匹配)", idx);
                        return Ok(());
                    }
                }
                Err(_) => continue,
            }
        }

        // 无法匹配索引时，直接透传
        self.authuser = Some(user_spec);
        log::warn!("未匹配到邮箱对应索引，改为直接使用邮箱作为 authuser");
        Ok(())
    }

    /// 确保 authuser 已解析
    pub async fn ensure_authuser(&mut self) -> Result<(), String> {
        if self.authuser.is_none() {
            self.resolve_authuser().await?;
        }
        Ok(())
    }
}
