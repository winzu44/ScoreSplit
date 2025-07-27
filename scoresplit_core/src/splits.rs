use crate::location::Location;

use anyhow::Result;
use serde::{Deserialize, Serialize};
use serde_json;
use std::{
    fs::{self, File},
    io::Write,
    ops::{Deref, DerefMut},
};

#[derive(Deserialize, Serialize, Debug, Clone)]
pub struct Split {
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
pub struct Splits(pub Vec<Split>);
impl Deref for Splits {
    type Target = Vec<Split>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl DerefMut for Splits {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

impl Splits {
    /// create new .ssplt generator
    pub fn new() -> Self {
        Self(vec![])
    }
    /// add new split to current splites
    /// * - trigger_image(&str) : base64 encoded trigger image
    /// * - trigger_location(Location) : location of trigger image
    /// * - score_location(Location) : location of score
    pub fn add_split(
        &mut self,
        trigger_image: &str,
        trigger_location: Location,
        score_location: Location,
    ) {
        let trigger_image = trigger_image.to_string();
        let split = Split {
            trigger_image,
            trigger_location,
            score_location,
        };
        self.push(split);
    }
    /// export current .ssplt file
    /// * - file_path(&str) : .ssplt file path
    pub fn save(&mut self, file_path: &str) -> Result<()> {
        // create file
        let mut file = File::create(file_path)?;
        let json_str = serde_json::to_string(&self)?;
        // convert struct to json string,then push it to created file
        file.write_all(json_str.as_bytes())?;
        Ok(())
    }

    /// loads .ssplt file and convert the file to Splits struct
    /// * - file_path(&str) : .ssplt file path
    pub fn load(file_path: &str) -> Result<Self> {
        // load ssplt file
        let res = fs::read_to_string(file_path)?;
        let splits: Splits = serde_json::from_str(res.as_str())?;
        Ok(splits)
    }
}

#[cfg(test)]
mod generator_tests {
    use crate::location::Location;

    use super::Splits;
    #[test]
    fn test_gen() {
        let mut gen = Splits::new();
        for i in 0..10 {
            let image = i.to_string();
            let val = i as f64;
            let trigger_loc = Location::new(val, val, val, val).unwrap();
            let score_loc = Location::new(val, val, val, val).unwrap();
            gen.add_split(image.as_str(), trigger_loc, score_loc);
        }

        for i in &*gen {
            println!("{:?}", i);
        }
        let j = serde_json::to_string(&gen).unwrap();
        println!("{:?}", j);
    }
    #[test]
    fn test_save() {
        let mut gen = Splits::new();
        // add 10 splits
        for i in 0..10 {
            let image = i.to_string();
            let val = i as f64;
            let trigger_loc = Location::new(val, val, val, val).unwrap();
            let score_loc = Location::new(val, val, val, val).unwrap();
            gen.add_split(image.as_str(), trigger_loc, score_loc);
        }
        for i in &*gen {
            println!("{:?}", i);
        }
        gen.save("test.ssplt").unwrap();
    }
}
