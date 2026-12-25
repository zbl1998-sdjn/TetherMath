//! Compares the crate with values that the JavaScript calculators worked out.
//! cases.csv and slopes.csv come from ../test/make-cases.mjs, not from this crate.
use tethermath::*;

fn rows(text: &str) -> Vec<Vec<f64>> {
    let number = |cell: &str| cell.parse().expect("a number");
    text.lines().filter(|line| !line.starts_with('#')).map(|line| line.split(',').map(number).collect()).collect()
}

fn near(what: &str, got: f64, want: f64) {
    assert!((got - want).abs() <= 1e-9 + 2e-8 * want.abs(), "{what}: got {got}, want {want}");
}

#[test]
fn pulls_match_the_calculators() {
    let cases = rows(include_str!("cases.csv"));
    assert_eq!(cases.len(), 225);
    for c in cases {
        let cable = Cable::new(c[0], c[1]);
        let (length, bends, climb, friction, wet, speed, density) = (c[2], c[3], c[4], c[5], c[6] > 0.0, c[7], c[8]);
        let (weight, per_m) = if wet {
            (cable.weight_in(density), cable.wet_pull_per_m(friction, speed, climb, density))
        } else {
            (cable.weight_in_air(), cable.dry_pull_per_m(friction, climb))
        };
        near("weight", weight, c[9]);
        near("pull per meter", per_m, c[10]);
        near("pull at robot", pull_at_robot(per_m, length, bends, friction), c[11]);
        near("bends last", pull_if_bends_come_last(per_m, length, bends, friction), c[12]);
        near("reach", reach_m(per_m, c[13], bends / length, friction).unwrap_or(-1.0), c[14]);
    }
}

#[test]
fn slopes_match_the_calculators() {
    let slopes = rows(include_str!("slopes.csv"));
    assert!(slopes.len() > 50);
    for s in slopes {
        let (pull, robot_kg, climb) = (s[0], s[1], s[2]);
        near("on the slope", pull_left_on_slope(pull, robot_kg, climb), s[3]);
        near("on the way back", pull_left_on_return(pull, robot_kg, climb), s[4]);
    }
}

#[test]
fn edges_of_the_route() {
    assert_eq!(reach_m(0.0, 50.0, 0.1, 0.35), None);
    assert_eq!(reach_m(0.1, 0.0, 0.0, 0.35), Some(0.0));
    assert_eq!(reach_m(0.1, 50.0, 0.0, 0.35), Some(500.0));
    assert_eq!(pull_at_robot(0.1, 500.0, 0.0, 0.35), 50.0);
    near("almost straight", pull_at_robot(0.1, 500.0, 1e-9, 0.35), 50.0);
    assert_eq!(pull_left_in_water(80.0, 1.5, 0.0), 80.0);
    assert_eq!(pull_left_in_water(80.0, 1.5, 2.0), 0.0);
    assert_eq!(pull_left_in_water(80.0, 0.0, 0.5), 0.0);
    near("half speed", pull_left_in_water(80.0, 2.0, 1.0), 60.0);
}

#[test]
fn light() {
    near("loss", route_loss_db(5.0, 0.35, 1.8), 3.55);
    near("reach", link_reach_km(-9.0, -25.0, 0.35, 1.8, 3.0), 32.0);
    assert_eq!(link_reach_km(-9.0, -10.0, 0.35, 1.8, 3.0), 0.0);
    assert_eq!(link_reach_km(-9.0, -25.0, 0.0, 1.8, 3.0), 0.0);
}

#[test]
fn tracker_follows_the_route() {
    let mut tracker = PullTracker::new(0.1, 0.35);
    tracker.straight(100.0);
    near("straight", tracker.pull_n(), 10.0);
    tracker.bend(-90.0);
    let after = pull_after_bend(10.0, 90.0, 0.35);
    near("bend", tracker.pull_n(), after);
    near("left", tracker.meters_left(20.0).unwrap(), (20.0 - after) / 0.1);
    assert_eq!(tracker.meters_left(10.0), Some(0.0));
    tracker.straight(-5.0);
    tracker.straight(f64::NAN);
    near("distance", tracker.distance_m(), 100.0);
    tracker.reset();
    assert_eq!(tracker, PullTracker::new(0.1, 0.35));
    assert_eq!(PullTracker::new(0.0, 0.35).meters_left(20.0), None);
}
