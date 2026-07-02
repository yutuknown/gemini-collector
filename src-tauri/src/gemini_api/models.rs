#[derive(Debug, Clone, serde::Serialize)]
pub struct ChatListItem {
    pub id: String,
    pub title: String,
    pub latest_update_ts: Option<i64>,
    pub latest_update_iso: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountInfo {
    pub id: String,
    pub email: String,
    pub name: String,
    pub avatar_text: String,
    pub avatar_color: String,
    pub conversation_count: i64,
    pub remote_conversation_count: Option<i64>,
    pub last_sync_at: Option<String>,
    pub last_sync_result: Option<String>,
    pub authuser: Option<String>,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct UserOption {
    pub email: String,
    pub authuser: Option<String>,
    pub gemini_ok: Option<bool>,
    pub f_sid: Option<String>,
    pub redirect_url: Option<String>,
}
