use tauri::command;
use std::fs;

#[command]
pub async fn read_file_context(path: String) -> Result<String, String> {
    let content = fs::read_to_string(&path).map_err(|e| e.to_string())?;
    let max_len = 8000;
    if content.len() > max_len {
        Ok(format!("{}...\n[Truncated for length]", &content[..max_len]))
    } else {
        Ok(content)
    }
}

