use std::{path::Path, time::Instant};

use anyhow::{anyhow, bail, Result};
use base64::{engine::general_purpose, Engine};
use ocrs::{ImageSource, OcrEngine, OcrEngineParams, TextLine};
use opencv::{
    core::{min_max_loc, Mat, MatTraitConst, MatTraitConstManual, Point, Vector, VectorToVec},
    imgcodecs::{
        imdecode, imencode_def, imread, IMREAD_ANYCOLOR, IMREAD_COLOR_RGB, IMREAD_GRAYSCALE,
    },
    imgproc::{
        cvt_color_def, match_template, match_template_def, COLOR_BGR2GRAY, TM_CCOEFF_NORMED,
    },
};
use rten::Model;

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

struct Detector {
    engine: OcrEngine,
}
impl Detector {
    pub fn new() -> Result<Self> {
        // create ocr engine
        let detection_model_path = Path::new("./models/text-detection.rten");
        let rec_model_path = Path::new("./models/text-recognition.rten");
        let detection_model = Model::load_file(detection_model_path)?;
        let rec_model = Model::load_file(rec_model_path)?;
        let params = OcrEngineParams {
            detection_model: Some(detection_model),
            recognition_model: Some(rec_model),
            ..Default::default()
        };
        let engine = OcrEngine::new(params)?;
        Ok(Detector { engine })
    }
    /// check trigger of current frame
    /// use OpenCV's template match
    /// * - current_frame: Mat of current frame
    /// * - trigger_image: Mat of trigger image

    pub fn check_trigger(current_frame: Mat, trigger_image: Mat, threshold: f64) -> Result<bool> {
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
    pub fn get_score(&self, current_frame: Mat) -> Result<i32> {
        // preapre image
        let size = current_frame.size()?;
        // create ImageSource from Mat
        let img_source = ImageSource::from_bytes(
            current_frame.data_bytes()?,
            (size.width as u32, size.height as u32),
        )?;
        // do ocr process
        let ocr_input = self.engine.prepare_input(img_source)?;
        let word_rects = self.engine.detect_words(&ocr_input)?;
        let line_rects = self.engine.find_text_lines(&ocr_input, &word_rects);
        let line_texts = self.engine.recognize_text(&ocr_input, &line_rects)?;
        // ignore if detected lines > 1 (only accepts one line)
        if line_texts.len() > 1 {
            bail!("Failed to get score (too many deteced lines)");
        }
        // get detected string
        if let Some(Some(text_line)) = line_texts.first() {
            let text = text_line.to_string();
            // then convert string to i32
            let val = text.parse::<i32>()?;
            return Ok(val);
        }

        bail!("Failed to get score");
    }
    /*
    println!("hoge");
    let detection_model_path = Path::new("./text-detection.rten");
    let rec_model_path = Path::new("./text-recognition.rten");

    let detection_model = Model::load_file("src/text-detection.rten").unwrap();
    let rec_model = Model::load_file("src/text-recognition.rten").unwrap();
    let params = OcrEngineParams {
        detection_model: Some(detection_model),
        recognition_model: Some(rec_model),
        ..Default::default()
    };

    let engine = OcrEngine::new(params).unwrap();
    let image = imread("src/tc4_0.png", IMREAD_GRAYSCALE).unwrap();
    let rect = Rect::new(7, 40, 510, 80);
    let trimed = Mat::roi(&image, rect).unwrap().try_clone().unwrap();

    let size = trimed.size().unwrap();
    println!("{:?}", size);
    let img_source = ImageSource::from_bytes(
        trimed.data_bytes().unwrap(),
        (size.width as u32, size.height as u32),
    )
    .unwrap();

    let time = Instant::now();
    let ocr_input = engine.prepare_input(img_source).unwrap();
    let word_rects = engine.detect_words(&ocr_input).unwrap();

    let line_rects = engine.find_text_lines(&ocr_input, &word_rects);
    let line_texts = engine.recognize_text(&ocr_input, &line_rects).unwrap();

    for line in line_texts
        .iter()
        .flatten()
        .filter(|l| l.to_string().len() > 1)
    {
        println!("{}", line);
    }
    println!("time cost : {:?}", time.elapsed());
    */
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

    let res = Detector::check_trigger(image, target, 0.95).unwrap();
    assert!(res);

    // Detector::check_trigger(current_frame, trigger_image)
}

#[test]
fn test_get_score() {
    let detector = Detector::new().unwrap();
    let image = imread("sample_data/score_553_680.png", IMREAD_GRAYSCALE).unwrap();
    let score = detector.get_score(image).unwrap();
    println!("{:?}", score);
    assert_eq!(score, 553_680);
}
