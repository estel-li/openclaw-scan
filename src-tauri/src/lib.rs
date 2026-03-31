mod config;
mod scanner;

use config::{get_default_save_path, load_settings, save_settings, Settings};
use scanner::{parse_ip_range, scan_ips, ScanProgress, ScanResult};
use std::fs;
use tauri::{AppHandle, Emitter};

#[tauri::command]
async fn start_scan(
    app: AppHandle,
    ip_range: String,
    port: u16,
    concurrency: usize,
) -> Result<Vec<ScanResult>, String> {
    let ips = parse_ip_range(&ip_range)?;
    let _total = ips.len();

    let (progress_tx, mut progress_rx) = tokio::sync::mpsc::unbounded_channel::<ScanProgress>();

    let app_clone = app.clone();
    tokio::spawn(async move {
        while let Some(progress) = progress_rx.recv().await {
            let _ = app_clone.emit("scan-progress", progress);
        }
    });

    let progress_tx_clone = progress_tx.clone();

    let ips_clone = ips.clone();
    let scan_handle = tokio::spawn(async move {
        scan_ips(ips_clone, port, concurrency, progress_tx_clone).await
    });

    let results = scan_handle.await.map_err(|e| format!("Scan failed: {}", e))?;

    Ok(results)
}

#[tauri::command]
fn get_settings(app: AppHandle) -> Result<Settings, String> {
    Ok(load_settings(&app))
}

#[tauri::command]
fn update_settings(app: AppHandle, settings: Settings) -> Result<(), String> {
    save_settings(&app, &settings)
}

#[tauri::command]
fn get_default_save_path_cmd(app: AppHandle) -> String {
    get_default_save_path(&app)
}

#[tauri::command]
fn export_results(results: Vec<ScanResult>, save_path: String) -> Result<String, String> {
    let timestamp = chrono_lite_timestamp();
    let filename = format!("scan_results_{}.txt", timestamp);

    let full_path = if save_path.is_empty() {
        filename
    } else {
        format!("{}/{}", save_path, filename)
    };

    let mut content = String::new();
    content.push_str("OpenClaw Port Scan Results\n");
    content.push_str(&"=".repeat(50));
    content.push('\n');
    content.push_str(&format!("Scan Time: {}\n", timestamp));
    content.push_str(&format!("Total Hosts Scanned: {}\n", results.len()));
    content.push_str(&format!(
        "Open Ports Found: {}\n",
        results.iter().filter(|r| r.is_open).count()
    ));
    content.push('\n');

    let open_results: Vec<&ScanResult> = results.iter().filter(|r| r.is_open).collect();

    if open_results.is_empty() {
        content.push_str("No open ports found.\n");
    } else {
        content.push_str(&format!(
            "{:<20} {:<10} {:<15}\n",
            "IP Address", "Port", "Status"
        ));
        content.push_str(&"-".repeat(45));
        content.push('\n');
        for result in open_results {
            content.push_str(&format!(
                "{:<20} {:<10} {:<15}\n",
                result.ip, result.port, "OPEN"
            ));
        }
    }

    fs::write(&full_path, content).map_err(|e| format!("Failed to write file: {}", e))?;

    Ok(full_path)
}

fn chrono_lite_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let duration = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap();
    let secs = duration.as_secs();
    let days = secs / 86400;
    let years = days / 365 + 1970;
    let ydays = days % 365;
    let months = ydays / 30;
    let day = ydays % 30 + 1;
    let hour = (secs % 86400) / 3600;
    let minute = (secs % 3600) / 60;
    let second = secs % 60;
    format!(
        "{:04}-{:02}-{:02}_{:02}:{:02}:{:02}",
        years,
        months + 1,
        day,
        hour,
        minute,
        second
    )
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let settings = load_settings(app.handle());
            if settings.save_path.is_empty() {
                let default_path = get_default_save_path(app.handle());
                let mut settings = settings;
                settings.save_path = default_path;
                let _ = save_settings(app.handle(), &settings);
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            start_scan,
            get_settings,
            update_settings,
            get_default_save_path_cmd,
            export_results,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
