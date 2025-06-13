use crate::location::Location;

struct Split {
    trigger_image: String,
    trigger_location: Location,
    score_location: Location,
}

/// Generator of .ssplt file
struct Generator {
    splits: Vec<Split>,
}

impl Generator {
    /// create new .ssplt generator
    pub fn new() -> Self {
        Generator { splits: vec![] }
    }
    /// add new split to current splites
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
    }
    /// export current .ssplt file
    pub fn save() {}
}

#[cfg(test)]
mod generator_tests {
    #[test]
    fn test_gen() {}
}
