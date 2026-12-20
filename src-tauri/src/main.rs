#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::fs;
use tauri::Manager;

/// Saves a copy of your progress as a plain file in the app data folder,
/// so clearing the webview cache can never wipe it.
#[tauri::command]
fn write_backup(app: tauri::AppHandle, json: String) -> Result<(), String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    fs::write(dir.join("progress.json"), json).map_err(|e| e.to_string())
}

/// Returns the saved progress, or None on first launch.
#[tauri::command]
fn read_backup(app: tauri::AppHandle) -> Option<String> {
    let dir = app.path().app_data_dir().ok()?;
    fs::read_to_string(dir.join("progress.json")).ok()
}

fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![write_backup, read_backup])
        .run(tauri::generate_context!())
        .expect("error while running Harf");
}
