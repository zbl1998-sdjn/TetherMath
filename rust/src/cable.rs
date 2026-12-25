use crate::{GRAVITY, SKIN_DRAG};
use std::f64::consts::PI;

/// A cable, described by the two numbers on its data sheet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cable {
    /// Outer diameter in mm.
    pub diameter_mm: f64,
    /// Weight in air in g per m, the same number as kg per km.
    pub grams_per_m: f64,
}

impl Cable {
    /// A cable of `diameter_mm` that weighs `grams_per_m` in air.
    pub const fn new(diameter_mm: f64, grams_per_m: f64) -> Self {
        Self { diameter_mm, grams_per_m }
    }

    /// Weight in air in N per m.
    pub fn weight_in_air(&self) -> f64 {
        self.grams_per_m / 1000.0 * GRAVITY
    }

    /// Weight in a liquid in N per m. Negative means that the cable floats.
    ///
    /// `density` is in kg/m³, for example [`SEA_WATER`](crate::SEA_WATER).
    ///
    /// ```
    /// use tethermath::{Cable, FRESH_WATER, SEA_WATER};
    /// let tether = Cable::new(7.6, 46.0);
    /// assert!(tether.weight_in(FRESH_WATER) > 0.0); // sinks in a lake
    /// assert!(tether.weight_in(SEA_WATER) < 0.0); // floats in the sea
    /// ```
    pub fn weight_in(&self, density: f64) -> f64 {
        let liters_per_km = PI * (self.diameter_mm / 2.0).powi(2);
        (self.grams_per_m - liters_per_km * density / 1000.0) / 1000.0 * GRAVITY
    }

    /// Pull that one meter of straight cable adds in air, in N.
    ///
    /// `climb_deg` is positive when the robot drives up. A cable that slides down by itself
    /// does not push the robot, so the result is never negative.
    pub fn dry_pull_per_m(&self, friction: f64, climb_deg: f64) -> f64 {
        on_slope(self.weight_in_air(), friction, climb_deg).max(0.0)
    }

    /// The same in a liquid of `density` kg/m³.
    ///
    /// `water_speed` is the speed of the robot plus the current against it, in m/s.
    pub fn wet_pull_per_m(&self, friction: f64, water_speed: f64, climb_deg: f64, density: f64) -> f64 {
        let skin_m2 = PI * self.diameter_mm / 1000.0;
        let drag = 0.5 * density * SKIN_DRAG * skin_m2 * water_speed * water_speed.abs();
        (on_slope(self.weight_in(density), friction, climb_deg) + drag).max(0.0)
    }
}

/// Friction acts on the weight across the slope, the weight itself acts along it.
fn on_slope(weight_n: f64, friction: f64, climb_deg: f64) -> f64 {
    let angle = climb_deg.to_radians();
    friction * weight_n.abs() * angle.cos() + weight_n * angle.sin()
}
