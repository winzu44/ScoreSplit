use std::sync::{Arc, Mutex};
use tauri::Manager;
mod split_manager;
mod video_manager;
use split_manager::SplitManager;
use split_manager::{add_split, save_splits};
use video_manager::{crop_frame, detect_score, get_frame, open_video, seek_video};
// Learn more about Tauri commands at https://tauri.app/develop/calling-rust/

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .plugin(tauri_plugin_opener::init())
        .invoke_handler(tauri::generate_handler![
            open_video,
            seek_video,
            get_frame,
            crop_frame,
            detect_score,
            add_split,
            save_splits
        ])
        .setup(|app| {
            // create SplitManager after launch app
            let split_manager = SplitManager::new();
            app.manage(Mutex::new(split_manager));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
