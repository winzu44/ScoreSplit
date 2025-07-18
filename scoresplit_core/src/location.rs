use anyhow::{bail, Result};
use serde::{Deserialize, Serialize};
use serde_json;
/// Location of video frame
#[derive(Deserialize, Serialize, Debug, Clone, Copy)]
pub struct Location {
    /// location of left corner x (%) (0.0 ~ 100.0)
    pub x: f64,
    /// location of left corner y (%) (0.0 ~ 100.0)
    pub y: f64,
    /// width (%) of rectangle (0.0 ~ 100.0)
    pub width: f64,
    /// hight (%) of rectangle (0.0 ~ 100.0)
    pub height: f64,
}
/// check value is in (0 <= x <= 1)
fn is_in_range(val: f64) -> bool {
    (0.0..=100.0).contains(&val)
}

impl Location {
    // create Location struct
    pub fn new(x: f64, y: f64, width: f64, height: f64) -> Result<Self> {
        if is_in_range(x) && is_in_range(y) && is_in_range(width) && is_in_range(height) {
            return Ok(Location {
                x,
                y,
                width,
                height,
            });
        }
        bail!("Failed to create Location struct");
    }
}

#[cfg(test)]
mod location_tests {
    use super::Location;

    #[test]
    fn test_location() {
        assert!(Location::new(0.1, 0.1, 0.1, 0.1).is_ok());
        assert!(Location::new(1.1, 0.1, 0.1, 0.1).is_err());
        assert!(Location::new(0.0, 0.0, 0.1, 0.1).is_ok());
    }
}
