use crate::detector;
use crate::location::Location;
use crate::video_frame_editor::trim;

use super::detector::*;
use opencv::imgcodecs::imread;
use opencv::imgcodecs::IMREAD_COLOR_RGB;
use opencv::imgcodecs::IMREAD_GRAYSCALE;
use opencv::imgproc::cvt_color_def;
use opencv::imgproc::COLOR_BGR2GRAY;
use opencv::prelude::*;
use opencv::{highgui, videoio, Result};

fn hoge() {
    let window = "video capture";
    highgui::named_window(window, highgui::WINDOW_AUTOSIZE).unwrap();
    highgui::named_window("target", highgui::WINDOW_AUTOSIZE).unwrap();
    // let mut cam = videoio::VideoCapture::new("sample_imgs/video.mp4", videoio::CAP_ANY).unwrap(); // 0 is the default camera
    let mut cam =
        videoio::VideoCapture::from_file("sample_imgs/video.mp4", videoio::CAP_ANY).unwrap();
    let opened = videoio::VideoCapture::is_opened(&cam).unwrap();
    if !opened {
        panic!("Unable to open default camera!");
    }
    let target_path = "sample_imgs/target_small.jpg";
    let target = imread(target_path, IMREAD_GRAYSCALE).unwrap();
    let detector =
        Detector::new("models/text-detection.rten", "models/text-recognition.rten").unwrap();
    loop {
        // get frame and check if can it causes trigger
        let mut frame = Mat::default();
        cam.read(&mut frame).unwrap();
        if frame.size().unwrap().width > 0 {
            // trim image
            let loc = Location::new(15.0, 10.0, 70.0, 12.0).unwrap();
            // highgui::imshow(window, &frame).unwrap();
            let trimed = trim(frame.clone(), loc).unwrap();
            let mut grayed_trimed = Mat::default();
            cvt_color_def(&trimed, &mut grayed_trimed, COLOR_BGR2GRAY).unwrap();

            highgui::imshow(window, &grayed_trimed).unwrap();
            // apply template maching
            let res = Detector::check_trigger(target.clone(), grayed_trimed, 0.90).unwrap();
            // get score if detected trigger
            if res {
                let loc = Location::new(15.0, 75.0, 28.0, 12.0).unwrap();
                let score_frame = trim(frame, loc).unwrap();
                if let Ok(score) = detector.get_score(score_frame) {
                    println!("score : {:?}", score);
                }
                // highgui::imshow("target", &score_frame).unwrap();
            }

            println!("{:?}", res);
        }
        let key = highgui::wait_key(1).unwrap();
        if key > 0 && key != 255 {
            break;
        }
    }
}

#[cfg(test)]
mod video_manager_tests {
    use super::hoge;
    #[test]
    fn test_video() {
        hoge();
    }
}
