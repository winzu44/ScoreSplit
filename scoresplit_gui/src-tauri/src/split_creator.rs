use anyhow::{bail, Result};
use scoresplit_core::location::Location;
use scoresplit_core::splits::Splits;
use serde::{Deserialize, Serialize};
use std::sync::Mutex;
use tauri::AppHandle;
use tauri::{Builder, Manager};
use tauri_plugin_dialog::DialogExt;

#[derive(Serialize, Deserialize, Debug)]
pub struct SplitFromFront {
    image: String,
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

pub struct SplitManager {
    pub splits: Splits,
}

impl SplitManager {
    /// create new SplitManager
    pub fn new() -> Self {
        // default properties are 0, need to re-set it
        let frame_rate = 0.0;
        let res_x = 0;
        let res_y = 0;
        let splits = Splits::new(frame_rate, res_x, res_y);
        SplitManager { splits }
    }
    /// set properties of ssplt
    /// * - frame_rate(f64) : frame rate of video
    /// * - res_x(u32) : resolution of x (width)
    /// * - res_y(u32) : resolution of y (height)
    pub fn set_properties(&mut self, frame_rate: f64, res_x: u32, res_y: u32) {
        self.splits.frame_rate = frame_rate;
        self.splits.res_x = res_x;
        self.splits.res_y = res_y;
    }

    /// add split to current Splits
    pub fn add_split(
        &mut self,
        name: &str,
        trigger_image: &str,
        trigger_loc: Location,
        score_loc: Location,
    ) {
        self.splits
            .add_split(name, trigger_image, trigger_loc, score_loc);
    }

    /// save current splits
    pub fn save_splits(&mut self, file_path: &str) -> Result<()> {
        self.splits.save(file_path)?;
        Ok(())
    }
}
#[tauri::command]
pub fn set_properties(
    app_handle: AppHandle,
    frame_rate: f64,
    res_x: u32,
    res_y: u32,
) -> Result<(), String> {
    let state = app_handle.state::<Mutex<SplitManager>>();
    if let Ok(mut split_manager) = state.lock() {
        split_manager.set_properties(frame_rate, res_x, res_y);
    }
    Ok(())
}

#[tauri::command]
// add split from current score/trigger info and split name
pub fn add_split(
    app_handle: AppHandle,
    name: &str,
    split_score: SplitFromFront,
    split_trigger: SplitFromFront,
) -> Result<(), String> {
    // create locatoins from info of front end
    let score_loc = Location::new(
        split_score.x,
        split_score.y,
        split_score.width,
        split_score.height,
    )
    .map_err(|err| err.to_string())?;
    let trigger_loc = Location::new(
        split_trigger.x,
        split_trigger.y,
        split_trigger.width,
        split_trigger.height,
    )
    .map_err(|err| err.to_string())?;
    let trigger_image = split_trigger.image;
    let state = app_handle.state::<Mutex<SplitManager>>();
    if let Ok(mut split_manager) = state.lock() {
        split_manager.add_split(name, &trigger_image, trigger_loc, score_loc);
    }
    Ok(())
}

#[tauri::command]
/// Open dialog, and save current splits as .ssplt file
pub async fn save_splits(app_handle: AppHandle) -> Result<(), String> {
    let state = app_handle.state::<Mutex<SplitManager>>();
    if let Ok(mut split_manager) = state.lock() {
        // open file dialog and save file as .ssplt
        if let Some(file_path) = app_handle
            .dialog()
            .file()
            .add_filter("ssplt file", &["ssplt"])
            .blocking_save_file()
        {
            println!("{:?}", file_path);
            split_manager
                .save_splits(&file_path.to_string())
                .map_err(|err| err.to_string())?;
        }
    }
    Ok(())
}
