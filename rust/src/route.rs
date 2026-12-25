/// Pull behind a bend in N: the pull before the bend × e^(friction × angle).
///
/// ```
/// // A right angle at a friction of 0.35 adds 73 %
/// let after = tethermath::pull_after_bend(10.0, 90.0, 0.35);
/// assert!((after - 17.33).abs() < 0.01);
/// ```
pub fn pull_after_bend(pull_n: f64, bend_deg: f64, friction: f64) -> f64 {
    pull_n * (friction * bend_deg.abs().to_radians()).exp()
}

/// Pull at the robot in N when the bends are spread evenly over the route.
///
/// `bends_deg` is the sum of all bends; left or right makes no difference.
pub fn pull_at_robot(pull_per_m: f64, length_m: f64, bends_deg: f64, friction: f64) -> f64 {
    let growth = friction * bends_deg.abs().to_radians();
    let straight = pull_per_m * length_m;
    if growth == 0.0 {
        straight
    } else {
        straight * growth.exp_m1() / growth
    }
}

/// Pull at the robot in N when all bends lie at the far end, the worst case.
pub fn pull_if_bends_come_last(pull_per_m: f64, length_m: f64, bends_deg: f64, friction: f64) -> f64 {
    pull_after_bend(pull_per_m * length_m, bends_deg, friction)
}

/// Distance in m at which the pull reaches `limit_n`, with the bends spread evenly.
///
/// Returns `None` when the cable never reaches the limit, for example because it slides
/// down the slope by itself.
pub fn reach_m(pull_per_m: f64, limit_n: f64, bends_deg_per_m: f64, friction: f64) -> Option<f64> {
    if limit_n <= 0.0 {
        return Some(0.0);
    }
    if pull_per_m <= 0.0 {
        return None;
    }
    let straight = limit_n / pull_per_m;
    let growth_per_m = friction * bends_deg_per_m.abs().to_radians();
    if growth_per_m == 0.0 {
        Some(straight)
    } else {
        Some((straight * growth_per_m).ln_1p() / growth_per_m)
    }
}
