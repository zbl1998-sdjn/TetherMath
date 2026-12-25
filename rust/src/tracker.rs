use crate::pull_after_bend;

/// Follows the pull while the robot drives.
///
/// Feed it from the odometer and the compass: straight parts and bends in the order in which
/// the robot meets them.
///
/// ```
/// use tethermath::{Cable, PullTracker, FRICTION_IN_PIPE};
/// let cable = Cable::new(6.0, 27.0);
/// let mut tracker = PullTracker::new(cable.dry_pull_per_m(FRICTION_IN_PIPE, 0.0), FRICTION_IN_PIPE);
/// tracker.straight(100.0);
/// tracker.bend(45.0);
/// assert!((tracker.pull_n() - 12.2).abs() < 0.05);
/// assert!((tracker.meters_left(40.0).unwrap() - 300.0).abs() < 1.0);
/// ```
#[derive(Debug, Clone, PartialEq)]
pub struct PullTracker {
    per_m: f64,
    friction: f64,
    pull: f64,
    distance: f64,
}

impl PullTracker {
    /// A tracker at the entrance of the route.
    pub const fn new(pull_per_m: f64, friction: f64) -> Self {
        Self { per_m: pull_per_m, friction, pull: 0.0, distance: 0.0 }
    }

    /// The robot drove straight on. Zero, negative and undefined distances are ignored.
    pub fn straight(&mut self, meters: f64) {
        if meters > 0.0 {
            self.pull += self.per_m * meters;
            self.distance += meters;
        }
    }

    /// The robot turned. Left or right makes no difference.
    pub fn bend(&mut self, degrees: f64) {
        self.pull = pull_after_bend(self.pull, degrees, self.friction);
    }

    /// Back at the entrance.
    pub fn reset(&mut self) {
        self.pull = 0.0;
        self.distance = 0.0;
    }

    /// Estimated pull at the robot in N.
    pub fn pull_n(&self) -> f64 {
        self.pull
    }

    /// Distance driven in m.
    pub fn distance_m(&self) -> f64 {
        self.distance
    }

    /// Meters straight ahead until the cable pulls with `limit_n`. `None`: it never does.
    pub fn meters_left(&self, limit_n: f64) -> Option<f64> {
        if self.pull >= limit_n {
            Some(0.0)
        } else if self.per_m > 0.0 {
            Some((limit_n - self.pull) / self.per_m)
        } else {
            None
        }
    }
}
