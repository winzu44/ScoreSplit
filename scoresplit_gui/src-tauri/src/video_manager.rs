use anyhow::{bail, Result};

use opencv::core::{Mat, MatTraitConst, Rect, ToInputArray, Vector, VectorToVec};
use opencv::imgcodecs::{imdecode, imencode_def, IMREAD_GRAYSCALE};
use opencv::videoio::VideoCaptureTraitConst;
use opencv::videoio::CAP_ANY;
use opencv::videoio::CAP_PROP_FRAME_COUNT;
use opencv::videoio::CAP_PROP_FRAME_HEIGHT;
use opencv::videoio::CAP_PROP_POS_FRAMES;
use opencv::videoio::{VideoCapture, CAP_PROP_FPS};
use opencv::videoio::{VideoCaptureTrait, CAP_PROP_FRAME_WIDTH};
use scoresplit_core::detector::Detector;
use scoresplit_core::location::Location;
use scoresplit_core::video_frame_editor::mat_to_base64;
use scoresplit_core::video_frame_editor::*;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use std::time;
use tauri::AppHandle;
use tauri::{Builder, Manager};
use tauri_plugin_dialog::DialogExt;

#[derive(Serialize, Deserialize, Debug)]
pub struct VideoProperties {
    pub frame_rate: f64,
    pub res_x: u32,
    pub res_y: u32,
}
/// VideoManager handles video from file, using opencv
pub struct VideoManager {
    pub cap: Arc<Mutex<VideoCapture>>,
    pub max_frame_count: f64,
    pub current_frame: Mat,
    pub current_cropped_frame: Mat,
    pub detector: Detector,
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
        // check cap is readable
        if let Ok(false) = cap.is_opened() {
            bail!("Couldn't open file");
        }
        let max_frame_count = cap.get(CAP_PROP_FRAME_COUNT)?;
        let cap = Arc::new(Mutex::new(cap));
        let current_frame = Mat::default();
        let current_cropped_frame = Mat::default();
        // create score detector
        let detector = Detector::new()?;
        // get max frame count
        let mgr = VideoManager {
            cap,
            max_frame_count,
            current_frame,
            current_cropped_frame,
            detector,
        };
        Ok(mgr)
    }

    /// update current VideoManager object from file name
    pub fn update(&mut self, file_path: &str) -> Result<()> {
        let cap = VideoCapture::from_file(file_path, CAP_ANY)?;
        // check cap is readable
        if let Ok(false) = cap.is_opened() {
            bail!("Couldn't open file");
        }
        self.max_frame_count = cap.get(CAP_PROP_FRAME_COUNT)?;
        self.cap = Arc::new(Mutex::new(cap));
        self.current_frame = Mat::default();
        self.current_cropped_frame = Mat::default();
        Ok(())
    }

    /// seek video
    /// * - seek_pos(f64) : seek position (0.0 ~ 100.0)
    pub fn seek(&mut self, seek_pos: f64) -> Result<()> {
        // check range of seek_time is correct
        if !is_in_range(seek_pos) {
            bail!("Invalid seek time");
        }
        // convert percentage to frame count
        let frame_pos = self.max_frame_count * (seek_pos / 100.0);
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
            // get current frame position before read
            let pos = cap.get(CAP_PROP_POS_FRAMES)?;
            cap.read(&mut frame)?;
            // then, set frame pos
            cap.set(CAP_PROP_POS_FRAMES, pos)?;
            // store current frame as Mat
            self.current_frame = frame.clone();
            // convert mat to base64 string
            let frame_str = mat_to_base64(frame)?;
            return Ok(frame_str);
        }
        bail!("Failed to get current frame");
    }

    /// crop current frame and return it as base64 encoded string
    pub fn crop_frame(&mut self, x: f64, y: f64, width: f64, height: f64) -> Result<String> {
        let loc = Location::new(x, y, width, height)?;
        let cropped_frame = trim(self.current_frame.clone(), loc)?;
        self.current_cropped_frame = cropped_frame.clone();
        let cropped_frame_str = mat_to_base64(cropped_frame)?;
        Ok(cropped_frame_str)
    }

    /// get score from current cropped frame
    pub fn detect_score(&mut self) -> Result<i32> {
        let score = self
            .detector
            .get_score(self.current_cropped_frame.clone())?;
        Ok(score)
    }
    pub fn get_properties(&mut self) -> Result<VideoProperties> {
        if let Ok(cap) = self.cap.lock() {
            let frame_rate = cap.get(CAP_PROP_FPS)?;
            let res_x = cap.get(CAP_PROP_FRAME_WIDTH)? as u32;
            let res_y = cap.get(CAP_PROP_FRAME_HEIGHT)? as u32;
            let video_properties = VideoProperties {
                frame_rate,
                res_x,
                res_y,
            };
            Ok(video_properties)
        } else {
            bail!("Failed to get video capture object");
        }
    }
}

/// open video selected by filedialog, then create VideoManager
#[tauri::command]
pub async fn open_video(app_handle: AppHandle) -> Result<(), String> {
    println!("called from frontend");
    // open file dialog, then create and manager VideoManager object
    if let Some(file) = app_handle.dialog().file().blocking_pick_file() {
        let video_manager = VideoManager::new(&file.to_string()).map_err(|err| err.to_string())?;
        // update Video if VideoManager has already managed
        if !app_handle.manage(Mutex::new(video_manager)) {
            if let Ok(mut video_manager) = app_handle.state::<Mutex<VideoManager>>().lock() {
                video_manager
                    .update(&file.to_string())
                    .map_err(|err| err.to_string())?;
            }
        }
    }
    Ok(())
}

/// seek current video
/// * - seek_pos : position of video seeking, positoin must be 0.0 ~ 100.0[%]
#[tauri::command]
pub fn seek_video(app_handle: AppHandle, seek_pos: f64) -> Result<(), String> {
    println!("seek to {:?}", seek_pos);
    // get current VideoManager
    let state = app_handle.state::<Mutex<VideoManager>>();
    if let Ok(mut video_manager) = state.lock() {
        video_manager
            .seek(seek_pos)
            .map_err(|err| err.to_string())?;
    }
    Ok(())
}

/// get current frame as baes64 string
#[tauri::command]
pub fn get_frame(app_handle: AppHandle) -> Result<String, String> {
    let state = app_handle.state::<Mutex<VideoManager>>();
    let mut res = String::new();
    if let Ok(mut video_manager) = state.lock() {
        res = video_manager
            .get_current_frame()
            .map_err(|err| err.to_string())?;
    }
    Ok(res)
}

/// crop current frame using location of react-crop
#[tauri::command]
pub fn crop_frame(
    app_handle: AppHandle,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
) -> Result<String, String> {
    let state = app_handle.state::<Mutex<VideoManager>>();
    let mut res = String::new();
    if let Ok(mut video_manager) = state.lock() {
        res = video_manager
            .crop_frame(x, y, width, height)
            .map_err(|err| err.to_string())?;
    }
    Ok(res)
}
/// detect score from current cropped frame
#[tauri::command]
pub fn detect_score(app_handle: AppHandle) -> Result<i32, String> {
    let state = app_handle.state::<Mutex<VideoManager>>();
    let mut res = 0;
    if let Ok(mut video_manager) = state.lock() {
        res = video_manager
            .detect_score()
            .map_err(|err| err.to_string())?;
    }
    Ok(res)
}

#[tauri::command]
pub fn get_properties(app_handle: AppHandle) -> Result<VideoProperties, String> {
    let state = app_handle.state::<Mutex<VideoManager>>();
    if let Ok(mut video_manager) = state.lock() {
        let res = video_manager
            .get_properties()
            .map_err(|err| err.to_string())?;
        return Ok(res);
    }
    Err("Failed to get video properties".to_string())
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
