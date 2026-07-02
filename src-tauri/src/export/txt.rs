use serde_json::Value;

pub fn generate_txt(title: &str, messages: &[Value]) -> Result<String, String> {
    let mut lines = Vec::new();
    
    lines.push(format!("Title: {}\n", title));
    lines.push("=========================================\n".to_string());

    for msg in messages {
        let role = msg.get("role").and_then(|v| v.as_str()).unwrap_or("user");
        let timestamp = msg.get("timestamp").and_then(|v| v.as_str()).unwrap_or("");
        let text = msg.get("text").and_then(|v| v.as_str()).unwrap_or("");
        let thinking = msg.get("thinking").and_then(|v| v.as_str()).unwrap_or("");

        let display_role = if role == "assistant" || role == "model" { "Assistant" } else { "User" };

        lines.push(format!("[{} @ {}]", display_role, timestamp));

        if !thinking.is_empty() {
            lines.push(format!("[Thinking]\n{}", thinking));
        }

        lines.push(text.to_string());
        lines.push("\n-----------------------------------------\n".to_string());
    }

    Ok(lines.join("\n"))
}
