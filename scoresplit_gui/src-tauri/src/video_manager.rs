use anyhow::{bail, Result};

use opencv::core::{Mat, MatTraitConst, Rect, ToInputArray, Vector, VectorToVec};
use opencv::imgcodecs::{imdecode, imencode_def, IMREAD_GRAYSCALE};
use opencv::videoio::VideoCapture;
use opencv::videoio::VideoCaptureTrait;
use opencv::videoio::VideoCaptureTraitConst;
use opencv::videoio::CAP_ANY;
use opencv::videoio::CAP_PROP_FRAME_COUNT;
use opencv::videoio::CAP_PROP_POS_FRAMES;
use scoresplit_core::video_frame_editor::mat_to_base64;
use std::sync::{Arc, Mutex};
use tauri::AppHandle;
use tauri::{Builder, Manager};
use tauri_plugin_dialog::DialogExt;
/// VideoManager handles video from file, using opencv
pub struct VideoManager {
    pub cap: Arc<Mutex<VideoCapture>>,
    pub max_frame_count: f64,
}

/// check value is in (0 <= x <= 1)
fn is_in_range(val: f64) -> bool {
    (0.0..=100.0).contains(&val)
}

impl VideoManager {
    /// create new VideoManager object from file path
    /// * - file_path(&str) : path of video file
    pub fn new(file_path: &str) -> Result<Self> {
        let cap = VideoCapture::from_file(file_path, CAP_ANY)?;
        let max_frame_count = cap.get(CAP_PROP_FRAME_COUNT)?;
        let cap = Arc::new(Mutex::new(cap));
        // get max frame count
        let mgr = VideoManager {
            cap,
            max_frame_count,
        };
        Ok(mgr)
    }

    /// seek video
    /// * - seek_time(f64) : seek position (0.0 ~ 100.0)
    pub fn seek(&mut self, seek_time: f64) -> Result<()> {
        // check range of seek_time is correct
        if !is_in_range(seek_time) {
            bail!("Invalid seek time");
        }
        // convert percentage to frame count
        let frame_pos = self.max_frame_count * (seek_time / 100.0);
        if let Ok(mut cap) = self.cap.lock() {
            cap.set(CAP_PROP_POS_FRAMES, frame_pos)?;
        }
        Ok(())
    }
    /// get current frame as base64 encoded string
    pub fn get_current_frame(&mut self) -> Result<String> {
        // get current frame as Mat
        if let Ok(mut cap) = self.cap.lock() {
            let mut frame = Mat::default();
            cap.read(&mut frame)?;
            // convert mat to base64 string
            let frame_str = mat_to_base64(frame)?;
            return Ok(frame_str);
        }
        bail!("Failed to get current frame");
    }
}

#[tauri::command]
pub async fn test_command(app_handle: AppHandle) {
    println!("called from frontend");
    // open file dialog, then create and manager VideoManager object
    if let Some(file) = app_handle.dialog().file().blocking_pick_file() {
        if let Ok(video_manager) = VideoManager::new(&file.to_string()) {
            app_handle.manage(video_manager);
        }
    }

    let data = app_handle.state::<VideoManager>();
}

#[cfg(test)]
mod video_manager_tests {
    use super::VideoManager;
    #[test]
    fn test_video_manager() {
        let mut mgr = VideoManager::new(
            "/home/winzu44/Documents/ScoreSplit/scoresplit_core/sample_imgs/sequence/tc4_test.mp4",
        )
        .unwrap();
        mgr.seek(25.0).unwrap();
        let val = mgr.get_current_frame().unwrap();
        println!("{val}");
    }
}
