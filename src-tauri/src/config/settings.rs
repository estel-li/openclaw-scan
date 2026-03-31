use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;
use tauri::Manager;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    pub concurrent_threads: usize,
    pub port_number: u16,
    pub ip_range: String,
    pub save_path: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            concurrent_threads: 100,
            port_number: 18789,
            ip_range: String::new(),
            save_path: String::new(),
        }
    }
}

pub fn get_settings_path(app: &tauri::AppHandle) -> PathBuf {
    app.path()
        .app_data_dir()
        .expect("Failed to get app data directory")
        .join("settings.json")
}

pub fn load_settings(app: &tauri::AppHandle) -> Settings {
    let path = get_settings_path(app);
    if path.exists() {
        let content = fs::read_to_string(&path).unwrap_or_default();
        serde_json::from_str(&content).unwrap_or_default()
    } else {
        Settings::default()
    }
}

pub fn save_settings(app: &tauri::AppHandle, settings: &Settings) -> Result<(), String> {
    let path = get_settings_path(app);

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Failed to create directory: {}", e))?;
    }

    let content = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Failed to serialize settings: {}", e))?;

    fs::write(&path, content).map_err(|e| format!("Failed to write settings: {}", e))?;

    Ok(())
}

pub fn get_default_save_path(app: &tauri::AppHandle) -> String {
    app.path()
        .app_data_dir()
        .expect("Failed to get app data directory")
        .to_string_lossy()
        .to_string()
}
