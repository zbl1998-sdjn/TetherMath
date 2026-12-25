# tethermath

Cable pull, reach and fiber link margin for robots on a tether: ROVs, pipe crawlers and ground robots. No dependencies.

```rust
use tethermath::{pull_at_robot, Cable, PullTracker, FRICTION_IN_PIPE};

let cable = Cable::new(6.0, 27.0); // Cat 5e: diameter in mm, grams per meter
let per_m = cable.dry_pull_per_m(FRICTION_IN_PIPE, 0.0);

// Before the job: 500 m of pipe with bends of 180° in total
let pull = pull_at_robot(per_m, 500.0, 180.0, FRICTION_IN_PIPE); // 84 N

// During the job: feed it from the odometer and the compass
let mut tracker = PullTracker::new(per_m, FRICTION_IN_PIPE);
tracker.straight(100.0);
tracker.bend(45.0);
let left = tracker.meters_left(40.0); // Some(300 m) until the cable pulls with 40 N
```

## What it answers

| Question | Function |
| --- | --- |
| Does the cable sink or float? | `Cable::weight_in` |
| How hard does the cable pull at the robot? | `pull_at_robot`, `pull_if_bends_come_last` |
| How far does the robot get? | `reach_m` |
| The robot gets down the ramp. Does it get back up? | `pull_left_on_return` |
| How much thrust does an ROV have left in a current? | `pull_left_in_water` |
| Is there enough light at the end of the fiber? | `link_margin_db`, `link_reach_km` |

## What the numbers are worth

- All results are estimates. The friction of 0.35 is a planning value for a pipe. Real pipes lie between about 0.2 and 0.5.
- Measure the pull of your robot with a luggage scale and use half of it. The rest is needed for driving and steering.
- The tests compare the crate with the [JavaScript calculators](https://github.com/zbl1998-sdjn/rov-fiber-tether-tools), which list the formulas and sources. Nobody has compared it with a robot in the field yet. Please [tell us](https://github.com/zbl1998-sdjn/TetherMath/issues) how your measurements compare.
- Do not use it as a safety device.

The same calculation with drawings runs in the browser: [cable pull calculator](https://www.fiberopticlinks.com/tools/cable-pull-calculator/) and [link budget calculator](https://www.fiberopticlinks.com/tools/optical-link-budget-calculator/). For microcontrollers there is an [Arduino library](https://github.com/zbl1998-sdjn/TetherMath) with the same functions.

## Who makes this

OPTYRON supplies [fiber optic spools and transceivers](https://www.fiberopticlinks.com/) for civilian robots. The crate works for any cable. MIT License.
