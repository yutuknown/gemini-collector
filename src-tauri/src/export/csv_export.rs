use serde_json::Value;

fn escape_csv(val: &str) -> String {
    let escaped = val.replace("\"", "\"\"");
    if escaped.contains(",") || escaped.contains("\"") || escaped.contains("\n") {
        format!("\"{}\"", escaped)
    } else {
        escaped
    }
}

pub fn generate_csv(messages: &[Value]) -> Result<String, String> {
    let mut lines = Vec::new();
    
    lines.push("Role,Timestamp,Text,Thinking".to_string());

    for msg in messages {
        let role = msg.get("role").and_then(|v| v.as_str()).unwrap_or("user");
        let timestamp = msg.get("timestamp").and_then(|v| v.as_str()).unwrap_or("");
        let text = msg.get("text").and_then(|v| v.as_str()).unwrap_or("");
        let thinking = msg.get("thinking").and_then(|v| v.as_str()).unwrap_or("");

        let row = format!("{},{},{},{}", 
            escape_csv(role),
            escape_csv(timestamp),
            escape_csv(text),
            escape_csv(thinking)
        );
        lines.push(row);
    }

    Ok(lines.join("\n"))
}
