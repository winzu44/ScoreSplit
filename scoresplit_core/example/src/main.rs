use opencv::highgui;
use opencv::imgcodecs::{imread, IMREAD_GRAYSCALE};
use opencv::imgproc::{self, COLOR_BGR2GRAY};
use opencv::prelude::*;
use opencv::videoio::VideoCapture;
use opencv::videoio::CAP_ANY;
use scoresplit_core::detector::Detector;
use scoresplit_core::location::Location;
use scoresplit_core::splits::Split;
use scoresplit_core::splits::Splits;
use scoresplit_core::video_frame_editor::base64_to_mat;
use scoresplit_core::video_frame_editor::mat_to_base64;
use scoresplit_core::video_frame_editor::trim;

/// create splits from seqence images (sequence)
fn create_ssplt() {
    let image_1 = imread("sequence/1.jpg", IMREAD_GRAYSCALE).unwrap();
    let window = "window";
    // score loc
    let score_loc = Location::new(16.5, 79.0, 25.0, 5.0).unwrap();
    // let score_image = trim(image_1.clone(), score_loc).unwrap();
    // // test apply detect score
    // let detector =
    //     Detector::new("models/text-detection.rten", "models/text-recognition.rten").unwrap();
    // try to detect score
    // let score = detector.get_score(score_image.clone()).unwrap();
    // println!("{:?}", score);
    // highgui::imshow(window, &score_image).unwrap();
    // highgui::wait_key(0).unwrap();
    // trigger image loc
    let trigger_loc = Location::new(25.0, 12.0, 50.0, 10.0).unwrap();
    let trigger_image = trim(image_1, trigger_loc).unwrap();
    // highgui::named_window(window, 1).unwrap();
    // highgui::imshow(window, &trigger_image).unwrap();
    // highgui::wait_key(0).unwrap();
    // save .ssplt file
    let mut split = Splits::new();
    let trigger_image_str = mat_to_base64(trigger_image).unwrap();
    split.add_split(trigger_image_str.as_str(), trigger_loc, score_loc);
    split.save("test.ssplt").unwrap();
}
fn run_ssplit() {
    let window = "window";
    let mut video = VideoCapture::from_file("sequence/tc4_test.mp4", CAP_ANY).unwrap();

    // load ssplt
    let splits = Splits::load("test.ssplt").unwrap();
    // get first split
    let split = splits.get(0).unwrap().clone();
    let trigger_image = base64_to_mat(&split.trigger_image).unwrap();
    let trigger_loc = split.trigger_location;
    let score_loc = split.score_location;
    let detector =
        Detector::new("models/text-detection.rten", "models/text-recognition.rten").unwrap();
    loop {
        let mut frame = Mat::default();
        video.read(&mut frame).unwrap();
        // highgui::imshow(window, &frame).unwrap();
        // trim and try to detect trigger
        let trimmed = trim(frame.clone(), trigger_loc).unwrap();
        let mut grayed = Mat::default();
        imgproc::cvt_color_def(&trimmed, &mut grayed, COLOR_BGR2GRAY).unwrap();
        let res = Detector::check_trigger(grayed.clone(), trigger_image.clone(), 0.99).unwrap();
        // if detected trigger image, try to get score
        if res {
            let score_image = trim(frame.clone(), score_loc).unwrap();
            let score = detector.get_score(score_image);
            println!("{:?}", score);
        }

        highgui::imshow(window, &frame).unwrap();

        let key = highgui::wait_key(1).unwrap();
        if key > 0 && key != 255 {
            break;
        }
    }
}
fn main() {
    create_ssplt();
    run_ssplit();
}
