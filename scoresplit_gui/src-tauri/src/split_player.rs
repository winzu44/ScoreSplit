use std::fs;
use std::thread;
use std::time::Duration;
use std::time::Instant;

use anyhow::{bail, Result};
use opencv::imgproc::{self, COLOR_BGR2GRAY};
use opencv::videoio::VideoCapture;
use opencv::videoio::CAP_ANY;
use opencv::videoio::{CAP_PROP_FPS, CAP_PROP_FRAME_HEIGHT, CAP_PROP_FRAME_WIDTH};
use opencv::{highgui, prelude::*, videoio};
use scoresplit_core::detector::Detector;
use scoresplit_core::splits::Splits;
use scoresplit_core::video_frame_editor::*;
use std::sync::{Arc, Mutex};
use tauri::Manager;
use tauri::{AppHandle, WebviewUrl, WebviewWindowBuilder};

use crate::split_creator::set_properties;

pub struct SplitPlayer {
    pub cap: Arc<Mutex<VideoCapture>>,
    pub splits: Splits,
    pub detector: Arc<Mutex<Detector>>,
    pub duration_secs: u64,
    pub trigger_threshold: f64,
}

impl SplitPlayer {
    /// Create detection manager from video/camera path and ssplt file path
    /// * - video_path(&str) : path of camera or video (e.g. /dev/video0, test.mp4...)
    /// * - ssplt_path(&str) : path of .ssplt file
    pub fn new(
        video_path: &str,
        ssplt_path: &str,
        duration_secs: u64,
        trigger_threshold: f64,
    ) -> Result<Self> {
        let cap = Arc::new(Mutex::new(VideoCapture::from_file(video_path, CAP_ANY)?));
        let splits = Splits::load(ssplt_path)?;
        let detector = Arc::new(Mutex::new(Detector::new()?));
        Ok(SplitPlayer {
            cap,
            splits,
            detector,
            duration_secs,
            trigger_threshold,
        })
    }

    /// launch video player and score detector
    pub fn run_split_player(&mut self) -> Result<()> {
        let arced_cap = Arc::clone(&self.cap);
        let splits = self.splits.clone();
        let arced_detector = Arc::clone(&self.detector);
        let tirgger_threshold = self.trigger_threshold;
        let duration_secs = self.duration_secs;
        let handle = thread::spawn(move || -> Result<()> {
            if let Ok(mut cap) = arced_cap.lock() {
                // set frame rate and resolution from ssplt file
                let frame_rate = splits.frame_rate;
                let res_x = splits.res_x;
                let res_y = splits.res_y;

                cap.set(CAP_PROP_FRAME_WIDTH, res_x as f64)?;
                cap.set(CAP_PROP_FRAME_HEIGHT, res_y as f64)?;
                cap.set(CAP_PROP_FPS, frame_rate)?;

                // create window
                let window_name = "Player";
                highgui::named_window(window_name, highgui::WINDOW_NORMAL)?;
                let split_count = splits.current_splits.len();

                let mut splits_vec = vec![];
                let mut trigger_image_vec = vec![];
                // create vector of trigger location and images
                for count in 0..split_count {
                    if let Some(split) = splits.current_splits.get(&count) {
                        splits_vec.push(split.clone());
                        // convert base64 string to mat on here
                        let trigger_image = base64_to_mat(&split.trigger_image)?;
                        trigger_image_vec.push(trigger_image);
                    }
                }

                // loop until split is out
                let mut current_split_count = 0;
                let mut trigger_duration = Instant::now();
                loop {
                    // exit loop when all split has used
                    if current_split_count >= split_count {
                        break;
                    }
                    let mut frame = Mat::default();
                    cap.read(&mut frame)?;
                    if frame.size()?.width > 0 && frame.size()?.height > 0 {
                        highgui::imshow(window_name, &frame)?;
                    }
                    // crop trigger image
                    let trigger_image = trim(
                        frame.clone(),
                        splits_vec[current_split_count].trigger_location,
                    )?;
                    // convert to grayscale
                    let mut grayed_trigger_image = Mat::default();
                    imgproc::cvt_color_def(
                        &trigger_image,
                        &mut grayed_trigger_image,
                        COLOR_BGR2GRAY,
                    )?;
                    // check trigger_duration has passed
                    if trigger_duration.elapsed().as_secs() > duration_secs
                        || current_split_count == 0
                    {
                        // apply trigger checker
                        let res = Detector::check_trigger(
                            grayed_trigger_image,
                            trigger_image_vec[current_split_count].clone(),
                            tirgger_threshold,
                        )?;
                        // apply score detection when trigger image detected
                        if res {
                            // trim score frame from current frame
                            let score_image = trim(
                                frame.clone(),
                                splits_vec[current_split_count].score_location,
                            )?;
                            if let Ok(detector) = arced_detector.lock() {
                                let score = detector.get_score(score_image)?;
                                println!("score : {:?}", score);
                                current_split_count += 1;
                                // update last detected time
                                trigger_duration = Instant::now();
                            }
                        }
                    }

                    // exit window with q button
                    if highgui::wait_key(1)? == 'q' as i32 {
                        break;
                    }
                }
            }
            Ok(())
        });
        if handle.join().is_err() {
            bail!("Failed to run split player");
        }
        Ok(())
    }
}

#[cfg(test)]
mod split_player_tests {
    use super::SplitPlayer;
    #[test]
    fn test_split_player() {
        // let video_path = "/home/winzu44/Videos/tc4_test.mp4";
        // let video_path = "/home/winzu44/Videos/OBS_Records/2025-10-18 21-11-48.mkv";
        let video_path = "/dev/video0";
        let mut split_player =
            SplitPlayer::new(video_path, "/home/winzu44/Documents/test.ssplt", 3, 0.99).unwrap();
        split_player.run_split_player().unwrap();
    }
}

#[tauri::command]
pub fn video_test(app_handle: AppHandle) {
    let new_window =
        WebviewWindowBuilder::new(&app_handle, "hoge", WebviewUrl::App("test.html".into()))
            .build()
            .unwrap();
    // let detection_mgr = SplitPlayer::new().unwrap();
    // let res = detection_mgr.test();
    // println!("{:?}", res);
}

#[tauri::command]
pub fn json_test() -> Splits {
    let ssplt_file = "/home/winzu44/Documents/test.ssplt";
    let splits = Splits::load(ssplt_file).unwrap();
    splits
}

pub fn test() -> Result<()> {
    // Open the default camera (index 0)
    let file_name = "/dev/video0";
    // let file_name = "/home/winzu44/Videos/tc4_720.mp4";
    // let file_name = "/home/winzu44/Videos/tc4_test.mp4";
    let mut cam = videoio::VideoCapture::from_file(file_name, videoio::CAP_ANY)?;
    let fps = cam.get(videoio::CAP_PROP_FPS)?;
    cam.set(videoio::CAP_PROP_FRAME_WIDTH, 1980.0)?;
    cam.set(videoio::CAP_PROP_FRAME_HEIGHT, 1080.0)?;
    println!("fps : {:?}", fps);
    let delay = 1000.0 / fps;
    if !videoio::VideoCapture::is_opened(&cam)? {
        panic!("Unable to open default camera!");
    }

    let window = "Webcam Feed";
    highgui::named_window(window, highgui::WINDOW_AUTOSIZE)?;

    // for detection test
    let ssplt_file = "/home/winzu44/Documents/test.ssplt";
    let splits = Splits::load(ssplt_file).unwrap();

    let detector = Detector::new().unwrap();
    println!("loaded");

    let split = splits.current_splits.get(&0).unwrap();
    let trigger_loc = split.trigger_location;
    let score_loc = split.score_location;
    // println!("{:?}", split.trigger_image);
    // convert the image to grayscale
    let trigger_image = base64_to_mat(&split.trigger_image)?;
    loop {
        let start_time = Instant::now();
        let mut frame = Mat::default();
        cam.read(&mut frame)?;
        if frame.size()?.width > 0 {
            highgui::imshow(window, &frame)?;
        }
        // apply detection process
        let trigger_trimmed_image = trim(frame.clone(), trigger_loc)?;
        let mut grayed = Mat::default();
        imgproc::cvt_color_def(&trigger_trimmed_image, &mut grayed, COLOR_BGR2GRAY)?;
        let res = Detector::check_trigger(grayed, trigger_image.clone(), 0.99)?;
        //
        let used_time = start_time.elapsed().as_millis();
        let current_delay = delay as i32 - used_time as i32;
        //
        if res {
            println!("fuck");
            let score_image = trim(frame.clone(), score_loc)?;
            let score = detector.get_score(score_image)?;
            println!("{:?}", score);
            // try to detect score
        }
        // // Exit on 'q' key press
        if highgui::wait_key(current_delay)? == 'q' as i32 {
            break;
        }
    }
    Ok(())
}
