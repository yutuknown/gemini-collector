use serde_json::json;
use std::collections::HashSet;

use crate::protocol::{extract_chat_latest_update, to_iso_utc, BATCH_SIZE, DETAIL_PAGE_SIZE};
use crate::storage;

use super::GeminiExporter;
use super::models::ChatListItem;

impl GeminiExporter {
    // ========================================================================
    // 聊天列表
    // ========================================================================

    /// 拉取单页聊天列表。
    ///
    /// cursor 为 None 时拉第一页；否则按 next token 拉后续页。
    pub async fn get_chats_page(
        &self,
        cursor: Option<&str>,
    ) -> Result<(Vec<ChatListItem>, Option<String>), String> {
        let payload = match cursor {
            None => json!([BATCH_SIZE, null, [0, null, 1]]).to_string(),
            Some(c) => json!([BATCH_SIZE, c]).to_string(),
        };

        let result = self.batchexecute("MaZiqc", &payload, "/app").await?;

        if !result.is_array() {
            return Ok((Vec::new(), None));
        }
        let arr = result.as_array().unwrap();

        let next_token = arr
            .get(1)
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());

        let raw_chats = arr
            .get(2)
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let mut items = Vec::new();
        for chat in &raw_chats {
            let chat_arr = match chat.as_array() {
                Some(a) if a.len() > 1 => a,
                _ => continue,
            };
            let conv_id = chat_arr[0].as_str().unwrap_or("").to_string();
            let title = chat_arr
                .get(1)
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let latest_update_ts = extract_chat_latest_update(chat);
            let latest_update_iso = latest_update_ts.and_then(|ts| to_iso_utc(Some(ts)));

            items.push(ChatListItem {
                id: conv_id,
                title,
                latest_update_ts,
                latest_update_iso,
            });
        }

        Ok((items, next_token))
    }

    /// 获取所有聊天列表（含分页）。
    pub async fn get_all_chats(&self) -> Result<Vec<ChatListItem>, String> {
        log::info!("获取聊天列表...");
        let mut all_chats = Vec::new();
        let mut page = 0u32;
        let mut cursor: Option<String> = None;

        loop {
            page += 1;
            let (items, next_token) =
                self.get_chats_page(cursor.as_deref()).await?;

            if items.is_empty() && next_token.is_none() {
                if page == 1 {
                    log::debug!("首屏未拿到聊天列表");
                }
                break;
            }

            let count = items.len();
            all_chats.extend(items);
            log::info!(
                "  第 {} 页: {} 个对话 (累计 {})",
                page,
                count,
                all_chats.len()
            );

            match next_token {
                Some(t) => cursor = Some(t),
                None => break,
            }
        }

        log::info!("  共 {} 个对话", all_chats.len());
        Ok(all_chats)
    }

    // ========================================================================
    // 对话详情
    // ========================================================================

    /// 拉取单页会话详情。
    ///
    /// 返回: (raw_turns, next_cursor)
    pub async fn get_chat_detail_page(
        &self,
        conv_id: &str,
        cursor: Option<&str>,
    ) -> Result<(Vec<serde_json::Value>, Option<String>), String> {
        let source_path = format!("/app/{}", crate::protocol::strip_c_prefix(conv_id));
        let payload = json!([
            conv_id,
            DETAIL_PAGE_SIZE,
            cursor,
            1,
            [1],
            [4],
            null,
            1
        ])
        .to_string();

        let result = self
            .batchexecute("hNvQHb", &payload, &source_path)
            .await?;

        if !result.is_array() {
            return Ok((Vec::new(), None));
        }
        let arr = result.as_array().unwrap();

        let turns = arr
            .first()
            .and_then(|v| v.as_array())
            .cloned()
            .unwrap_or_default();

        let next_cursor = arr
            .get(1)
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(|s| s.to_string());

        Ok((turns, next_cursor))
    }

    /// 获取单个对话的完整内容（含分页）。
    pub async fn get_chat_detail(
        &self,
        conv_id: &str,
    ) -> Result<Vec<serde_json::Value>, String> {
        let mut all_turns = Vec::new();
        let mut cursor: Option<String> = None;

        loop {
            let (turns, next_cursor) = self
                .get_chat_detail_page(conv_id, cursor.as_deref())
                .await?;

            if turns.is_empty() && next_cursor.is_none() {
                break;
            }

            all_turns.extend(turns);

            match next_cursor {
                Some(t) => cursor = Some(t),
                None => break,
            }
        }

        Ok(all_turns)
    }

    /// 增量抓取单个对话：遇到已存在 turn_id 即停止向旧页翻。
    pub async fn get_chat_detail_incremental(
        &self,
        conv_id: &str,
        existing_turn_ids: &HashSet<String>,
    ) -> Result<Vec<serde_json::Value>, String> {
        let mut all_new_turns = Vec::new();
        let source_path = format!("/app/{}", crate::protocol::strip_c_prefix(conv_id));

        let payload = json!([conv_id, DETAIL_PAGE_SIZE, null, 1, [1], [4], null, 1]).to_string();
        let result = self.batchexecute("hNvQHb", &payload, &source_path).await?;

        let mut current_result = result;
        loop {
            let arr = match current_result.as_array() {
                Some(a) => a,
                None => break,
            };

            let turns = arr
                .first()
                .and_then(|v| v.as_array())
                .cloned()
                .unwrap_or_default();

            if turns.is_empty() {
                break;
            }

            let mut hit_existing = false;
            for turn in &turns {
                let tid = storage::turn_id_from_raw_pub(turn);
                if let Some(ref tid) = tid {
                    if existing_turn_ids.contains(tid) {
                        hit_existing = true;
                        break;
                    }
                }
                all_new_turns.push(turn.clone());
            }

            if hit_existing {
                break;
            }

            let next_token = arr
                .get(1)
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty());

            match next_token {
                Some(t) => {
                    let payload =
                        json!([conv_id, DETAIL_PAGE_SIZE, t, 1, [1], [4], null, 1]).to_string();
                    current_result =
                        self.batchexecute("hNvQHb", &payload, &source_path).await?;
                }
                None => break,
            }
        }

        Ok(all_new_turns)
    }
}
