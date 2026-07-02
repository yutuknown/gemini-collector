use serde_json::Value;

pub fn generate_json(title: &str, messages: &[Value]) -> Result<String, String> {
    let obj = serde_json::json!({
        "title": title,
        "messages": messages
    });
    serde_json::to_string_pretty(&obj).map_err(|e| format!("JSON Serialization Error: {}", e))
}
