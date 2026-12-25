//! Cable pull, reach and fiber link margin for robots on a tether.
//!
//! An ROV, a pipe crawler or a ground robot pulls its cable behind it. This crate
//! estimates how hard the cable pulls at the robot, how far the robot gets before the
//! cable stops it, and how much light margin a fiber link has left.
//!
//! ```
//! use tethermath::{pull_at_robot, reach_m, Cable, FRICTION_IN_PIPE};
//!
//! // Cat 5e: 6 mm, 27 g per meter, dragged through a level pipe
//! let cable = Cable::new(6.0, 27.0);
//! let per_m = cable.dry_pull_per_m(FRICTION_IN_PIPE, 0.0);
//!
//! // 500 m with bends of 180° in total
//! let pull = pull_at_robot(per_m, 500.0, 180.0, FRICTION_IN_PIPE);
//! assert!((pull - 84.4).abs() < 0.1); // N
//!
//! // The same kind of route, if the robot can spend 40 N on its cable
//! let reach = reach_m(per_m, 40.0, 180.0 / 500.0, FRICTION_IN_PIPE).unwrap();
//! assert!((reach - 303.5).abs() < 1.0); // m
//! ```
//!
//! # The model
//!
//! * A straight meter adds weight × friction × cos(slope) + weight × sin(slope).
//! * A bend multiplies the pull that is already in the cable by e^(friction × angle),
//!   the capstan equation. The same bend costs most at the far end of the route.
//! * Under water the cable weighs less, and the water rubs along its skin.
//!
//! The formulas are the ones behind the
//! [cable pull calculator](https://www.fiberopticlinks.com/tools/cable-pull-calculator/) and the
//! [link budget calculator](https://www.fiberopticlinks.com/tools/optical-link-budget-calculator/),
//! which show the same calculation as a drawing. The tests compare this crate with the
//! [JavaScript source](https://github.com/zbl1998-sdjn/rov-fiber-tether-tools) of those calculators.
//!
//! # What the numbers are worth
//!
//! All results are estimates. [`FRICTION_IN_PIPE`] is a planning value; real pipes lie between
//! about 0.2 and 0.5. Measure the pull of your robot with a luggage scale and spend only half of it
//! on the cable. Nobody has compared this crate with a robot in the field yet. Do not use it as a
//! safety device.
//!
//! Units: m, mm, g per m, kg, N, degrees, dB, dBm.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

mod cable;
mod link;
mod route;
mod slope;
mod tracker;

pub use cable::Cable;
pub use link::{link_margin_db, link_reach_km, route_loss_db};
pub use route::{pull_after_bend, pull_at_robot, pull_if_bends_come_last, reach_m};
pub use slope::{pull_left_in_water, pull_left_on_return, pull_left_on_slope};
pub use tracker::PullTracker;

/// Standard gravity in m/s².
pub const GRAVITY: f64 = 9.80665;
/// Density of fresh water in kg/m³.
pub const FRESH_WATER: f64 = 1000.0;
/// Density of sea water in kg/m³.
pub const SEA_WATER: f64 = 1025.0;
/// Drag coefficient of water that flows along the cable.
pub const SKIN_DRAG: f64 = 0.02;
/// Planning value for a cable that slides through a pipe. Real pipes: about 0.2 to 0.5.
pub const FRICTION_IN_PIPE: f64 = 0.35;
