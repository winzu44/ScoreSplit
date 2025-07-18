use std::ffi::c_int;

use crate::location::Location;

use anyhow::{anyhow, bail, Result};
use base64::{engine::general_purpose, Engine};
use opencv::core::{Mat, MatTraitConst, Rect, Vector, VectorToVec};
use opencv::imgcodecs::{imdecode, imencode_def, IMREAD_GRAYSCALE};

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

/// convet .jpg encoded base64 str to OpenCV Mat(gray scale)
pub fn base64_to_mat(base64_str: &str) -> Result<Mat> {
    let image_vec = general_purpose::STANDARD.decode(base64_str)?;
    let image_mat = Mat::from_bytes::<u8>(&image_vec)?;
    let image = imdecode(&image_mat, IMREAD_GRAYSCALE)?;
    Ok(image)
}

/// convert Mat to base64 str
pub fn mat_to_base64(mat: Mat) -> Result<String> {
    let mut buf = Vector::<u8>::default();
    // encode to .jpg image
    if imencode_def(".jpg", &mat, &mut buf)? {
        // convert .jpg image to base64 string
        let buf_vec = buf.to_vec();
        let res = general_purpose::STANDARD.encode(&buf_vec);
        Ok(res)
    } else {
        bail!("Failed to convert Mat to base64");
    }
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
        let path = "sample_imgs/whole.jpg";
        let image = imread(path, IMREAD_GRAYSCALE).unwrap();
        let loc = Location::new(10.0, 10.0, 50.0, 50.0).unwrap();
        let trimmed = trim(image, loc).unwrap();
        highgui::imshow(window, &trimmed).unwrap();
        highgui::wait_key(0).unwrap();
    }
}
