use crate::location::Location;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json;
use std::collections::hash_map::HashMap;
use std::{
    fs::{self, File},
    io::Write,
    ops::{Deref, DerefMut},
};

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Split {
    pub name: String,
    pub personal_best_score: u64,
    pub trigger_image: String,
    pub trigger_location: Location,
    pub score_location: Location,
}

/// manager of .ssplt file
// #[derive(Deserialize, Serialize, Debug)]
// pub struct Splits {
//     pub splits: Vec<Split>,
// }

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Splits {
    pub frame_rate: f64,
    pub res_x: u32,
    pub res_y: u32,
    pub current_splits: HashMap<usize, Split>,
}

impl Splits {
    /// create new .ssplt generator
    pub fn new(frame_rate: f64, res_x: u32, res_y: u32) -> Self {
        let current_splits = HashMap::new();
        Self {
            frame_rate,
            res_x,
            res_y,
            current_splits,
        }
    }
    /// add new split to current splites
    /// * - name(&str) : name of split (e.g. stage 1)
    /// * - trigger_image(&str) : base64 encoded trigger image
    /// * - trigger_location(Location) : location of trigger image
    /// * - score_location(Location) : location of score
    pub fn add_split(
        &mut self,
        name: &str,
        trigger_image: &str,
        trigger_location: Location,
        score_location: Location,
    ) {
        let name = name.to_string();
        let personal_best_score = 0;

        let trigger_image = trigger_image.to_string();
        let split = Split {
            name,
            personal_best_score,
            trigger_image,
            trigger_location,
            score_location,
        };
        // get count of split, then set key of hashmap
        let split_index = self.current_splits.len();
        self.current_splits.insert(split_index, split);
    }
    /// export current .ssplt file
    /// * - file_path(&str) : .ssplt file path
    pub fn save(&mut self, file_path: &str) -> Result<()> {
        // create file
        let mut file = File::create(file_path)?;
        let json_str = serde_json::to_string_pretty(&self)?;
        // convert struct to json string,then push it to created file
        file.write_all(json_str.as_bytes())?;
        Ok(())
    }

    /// loads .ssplt file and convert the file to Splits struct
    /// * - file_path(&str) : .ssplt file path
    pub fn load(file_path: &str) -> Result<Self> {
        // load ssplt file
        let res = fs::read_to_string(file_path)?;

        let splits: Splits = serde_json::from_str(&res)?;
        println!("Splits : {:?}", splits);
        Ok(splits)
    }
}

#[cfg(test)]
mod generator_tests {
    use crate::location::Location;

    use super::Splits;
    #[test]
    fn test_gen() {
        let frame_rate = 60.0;
        let res_x = 1980;
        let res_y = 1080;
        let mut gen = Splits::new(frame_rate, res_x, res_y);
        for i in 0..10 {
            let image = i.to_string();
            let val = i as f64;
            let name = i.to_string();
            let trigger_loc = Location::new(val, val, val, val).unwrap();
            let score_loc = Location::new(val, val, val, val).unwrap();
            gen.add_split(&name, image.as_str(), trigger_loc, score_loc);
        }

        let j = serde_json::to_string(&gen).unwrap();
        println!("{:?}", j);
    }
    #[test]
    fn test_save() {
        let frame_rate = 60.0;
        let res_x = 1980;
        let res_y = 1080;
        let mut gen = Splits::new(frame_rate, res_x, res_y);
        // add 10 splits
        for i in 0..10 {
            let image = i.to_string();
            let val = i as f64;
            let name = i.to_string();
            let trigger_loc = Location::new(val, val, val, val).unwrap();
            let score_loc = Location::new(val, val, val, val).unwrap();
            gen.add_split(&name, image.as_str(), trigger_loc, score_loc);
        }
        gen.save("test.ssplt").unwrap();
    }

    #[test]
    fn test_load() {
        let ssplt_file = "test.ssplt";
        let splits = Splits::load(ssplt_file).unwrap();
        for i in splits.current_splits {
            println!("{:?}", i);
        }
    }
}
