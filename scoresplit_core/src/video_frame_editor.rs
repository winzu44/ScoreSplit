use std::ffi::c_int;

use opencv::core::{Mat, MatTraitConst, Rect};

use crate::location::Location;
use anyhow::Result;

const MULTIPLY: f64 = 0.01;
/// trim Mat frame fro location
/// * - image(Mat) : frame that want to trim
/// * - location(Location) : trim location
pub fn trim(image: Mat, location: Location) -> Result<Mat> {
    let size = image.size()?;
    let x = MULTIPLY * location.x * size.width as f64;
    let y = MULTIPLY * location.y * size.height as f64;
    let width = MULTIPLY * location.width * size.width as f64;
    let height = MULTIPLY * location.height * size.height as f64;

    let roi = Rect::new(x as c_int, y as c_int, width as c_int, height as c_int);
    let cropped = Mat::roi(&image, roi)?;
    Ok(cropped.clone_pointee())
}

#[cfg(test)]
mod video_frame_editor_tests {
    use opencv::{
        highgui,
        imgcodecs::{imread, IMREAD_GRAYSCALE},
    };

    use crate::location::Location;

    use super::trim;
    #[test]
    fn test_trim() {
        let window = "window";
        highgui::named_window(window, 1).unwrap();
        let path = "sample_data/whole.png";
        let image = imread(path, IMREAD_GRAYSCALE).unwrap();
        let loc = Location::new(10.0, 10.0, 50.0, 50.0).unwrap();
        let trimmed = trim(image, loc).unwrap();
        highgui::imshow(window, &trimmed).unwrap();
        highgui::wait_key(0).unwrap();
    }
}
