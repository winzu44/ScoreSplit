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
        imgcodecs::{imread, IMREAD_GRAYSCALE, IMREAD_UNCHANGED},
    };

    use crate::{
        location::Location,
        video_frame_editor::{base64_to_mat, mat_to_base64},
    };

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
    #[test]
    fn test_conv_mat() {
        let img = imread(
            "/home/winzu44/Pictures/20250821_13h41m09s_grim.png",
            IMREAD_UNCHANGED,
        )
        .unwrap();
        let res = mat_to_base64(img).unwrap();

        println!("{:?}", res);
        let res = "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";
        // then convert base64 to mat
        let image = base64_to_mat(&res).unwrap();
    }
}
