use crate::GRAVITY;

/// Pull in N that a ground robot has left for its cable on a slope.
///
/// `pull_n` is the pull measured on level ground, `climb_deg` is positive uphill.
/// A climb takes part of the grip and the weight pulls back:
/// pull × cos(slope) − weight × sin(slope). Downhill the result is not raised above `pull_n`.
pub fn pull_left_on_slope(pull_n: f64, robot_kg: f64, climb_deg: f64) -> f64 {
    let angle = climb_deg.to_radians();
    (pull_n * angle.cos() - robot_kg * GRAVITY * angle.sin()).min(pull_n).max(0.0)
}

/// Pull in N that is left when the robot drives the same slope back.
///
/// Check this before a robot goes down a ramp. Zero means that it gets down but not back up.
///
/// ```
/// use tethermath::{pull_left_on_return, pull_left_on_slope};
/// // A 50 kg robot that pulls 163 N on level ground, on a ramp that goes down 20°
/// assert_eq!(pull_left_on_slope(163.0, 50.0, -20.0), 163.0);
/// assert_eq!(pull_left_on_return(163.0, 50.0, -20.0), 0.0);
/// ```
pub fn pull_left_on_return(pull_n: f64, robot_kg: f64, climb_deg: f64) -> f64 {
    pull_left_on_slope(pull_n, robot_kg, -climb_deg)
}

/// Thrust in N that an ROV has left for its tether.
///
/// At `full_speed` nothing is left, and drag grows with the square of the speed.
/// `water_speed` is the speed of the vehicle plus the current against it, in the same unit.
pub fn pull_left_in_water(thrust_n: f64, full_speed: f64, water_speed: f64) -> f64 {
    if full_speed <= 0.0 {
        return 0.0;
    }
    thrust_n * (1.0 - (water_speed / full_speed).powi(2)).max(0.0)
}
