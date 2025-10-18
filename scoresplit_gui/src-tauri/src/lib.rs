use std::sync::{Arc, Mutex};
use tauri::Manager;
mod split_creator;
mod split_player;
mod video_manager;
use split_creator::SplitManager;
use split_creator::{add_split, save_splits, set_properties};
use split_player::{json_test, video_test};
use video_manager::{crop_frame, detect_score, get_frame, open_video, seek_video, get_properties};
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
            get_properties,
            get_frame,
            crop_frame,
            detect_score,
            add_split,
            save_splits,
            set_properties,
            video_test,
            json_test,
        ])
        .setup(|app| {
            // create SplitManager after launch app
            let split_creator = SplitManager::new();
            app.manage(Mutex::new(split_creator));
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
