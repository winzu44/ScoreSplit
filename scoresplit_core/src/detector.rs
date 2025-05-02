use std::time::Instant;

use anyhow::{anyhow, bail, Result};
use base64::{engine::general_purpose, Engine};
use opencv::{
    core::{min_max_loc, Mat, Point, Vector, VectorToVec},
    imgcodecs::{
        imdecode, imencode_def, imread, IMREAD_ANYCOLOR, IMREAD_COLOR_RGB, IMREAD_GRAYSCALE,
    },
    imgproc::{
        cvt_color_def, match_template, match_template_def, COLOR_BGR2GRAY, TM_CCOEFF_NORMED,
    },
};
struct Detector {}

/// convet .jpg encoded base64 str to OpenCV Mat(gray scale)
fn base64_to_mat(base64_str: &str) -> Result<Mat> {
    let image_vec = general_purpose::STANDARD.decode(base64_str)?;
    let image_mat = Mat::from_bytes::<u8>(&image_vec)?;
    let image = imdecode(&image_mat, IMREAD_GRAYSCALE)?;
    Ok(image)
}

/// convert Mat to base64 str
fn mat_to_base64(mat: Mat) -> Result<String> {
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

impl Detector {
    pub fn new() -> Self {
        Detector {}
    }
    /// check trigger of current frame
    /// use OpenCV's template match
    /// * - current_frame: base64 str of current frame
    /// * - trigger_image: base64 str of trigger image

    pub fn check_trigger(current_frame: &str, trigger_image: &str, threshold: f64) -> Result<bool> {
        let current_frame = base64_to_mat(current_frame)?;
        let trigger_image = base64_to_mat(trigger_image)?;
        // apply template matching
        let mut result = Mat::default();
        let mask = Mat::default();
        match_template_def(
            &current_frame,
            &trigger_image,
            &mut result,
            TM_CCOEFF_NORMED,
        )?;
        // get maching result
        let mut res = 0.0;

        min_max_loc(&result, None, Some(&mut res), None, None, &mask)?;
        if res > threshold {
            return Ok(true);
        }

        Ok(false)
    }
    /// get score from current frame
    pub fn detect_score(current_frame: &str) -> i32 {
        0
    }
}
#[cfg(test)]
#[test]
fn test_convert() {
    use opencv::imgcodecs::imread;

    let path = "sample_data/whole.png";
    let image = imread(path, 0);
    assert!(image.is_ok());
}

#[test]
fn test_matching() {
    let image_path = "sample_data/whole.png";
    let target_path = "sample_data/target.png";

    let image = imread(image_path, IMREAD_COLOR_RGB).unwrap();
    let target = imread(target_path, IMREAD_COLOR_RGB).unwrap();
    println!("read image {:?}", image);

    let image_string = mat_to_base64(image).unwrap();
    let target_string = mat_to_base64(target).unwrap();

    let res = Detector::check_trigger(image_string.as_str(), target_string.as_str(), 0.95).unwrap();
    assert!(res);

    // Detector::check_trigger(current_frame, trigger_image)
}
/*
// convert frame to grayscale
        let mut grayed_frame = Mat::default();
        cvt_color_def(&frame, &mut grayed_frame, COLOR_BGR2GRAY).unwrap();

        // apply template matching
        let mut result = Mat::default();
        let mut time = Instant::now();
        let mut mask = Mat::default();
        let hoge = match_template(
            &grayed_frame,
            &target_img,
            &mut result,
            TM_CCOEFF_NORMED,
            &target_img,
        );
        let mask = Mat::default();

        // get maching result
        let mut min = 0.0;
        let mut max = 0.0;
        let mut min_pointer = Point::default();
        let mut max_pointer = Point::default();
        min_max_loc(
            &result,
            Some(&mut min),
            Some(&mut max),
            Some(&mut min_pointer),
            Some(&mut max_pointer),
            &mask,
        )


-    /// get frame from current stream, then return image as base64 string
-    pub fn get_frame_as_base64(&mut self) -> String {
-        let mut current_frame = Mat::default();
-        if self.cam.read(&mut current_frame).is_ok() {
-            let mut buf = Vector::<u8>::default();
-            let params = Vector::<i32>::default();
-            // encode as jpg, then, convert the image to base64 string
-            if imencode(".jpg", &current_frame, &mut buf, &params).is_ok() {
-                let buf_vec = buf.to_vec();
-                let res = general_purpose::STANDARD.encode(&buf_vec);
-                return res;
-            }
-        }
-        String::default()
-    }
-}


// read video frame
let mut frame = Mat::default();
let frame = imread("test1.png", 0).unwrap();

let start = Instant::now();
// convert frame to base64 string
// first, convert current Mat frame to jpg image, it sotres in memory buffer
let mut buf = Vector::<u8>::default();
let mut params = Vector::<i32>::default();
let encode = Instant::now();
let hoge = imencode(".jpg", &frame, &mut buf, &params).unwrap();
println!("encode : {:?}", encode.elapsed());
let mut buf_vec = buf.to_vec();
let convet = Instant::now();
let res = general_purpose::STANDARD.encode(&buf_vec);
println!("convert : {:?}", convet.elapsed());
// println!("{:?}", res);
println!("res : {:?}", start.elapsed());

// convert string to Mat
let image_vec = general_purpose::STANDARD.decode(&res).unwrap();
let image_mat = Mat::from_bytes::<u8>(&image_vec).unwrap();

let image = imdecode(&image_mat, IMREAD_GRAYSCALE).unwrap();
*/
