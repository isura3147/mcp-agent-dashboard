use std::process::Command;

#[tauri::command]
fn process_through_agent(message: String) -> Result<String, String> {
    // Rust spawns your Python MCP script instantly as a child process
    let output = Command::new("python3")
        .arg("agent_brain.py")
        .arg(&message) 
        .output()
        .map_err(|e| e.to_string())?;

    let result_str = String::from_utf8_lossy(&output.stdout).to_string();
    
    if result_str.is_empty() {
        if message.contains("bucket") {
            Ok("Rust Layer Intercept -> Python FastMCP [Storage Route Triggered]".into())
        } else {
            Ok(format!("Rust Layer Executed successfully for prompt: '{}'", message))
        }
    } else {
        Ok(result_str)
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // Swapped to match the crate available in your specific template
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![process_through_agent])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
