# TetherMath

An Arduino library for robots on a tether: ROVs, pipe crawlers and ground robots. It estimates how hard the cable pulls at the robot, how many meters are left, and how much light margin a fiber link has.

[![test](https://github.com/zbl1998-sdjn/TetherMath/actions/workflows/test.yml/badge.svg)](https://github.com/zbl1998-sdjn/TetherMath/actions/workflows/test.yml)

## Follow the pull while the robot drives

```cpp
#include <TetherMath.h>

const TetherMath::Cable CAT5E = {6.0, 27.0};  // diameter in mm, grams per meter
const float FRICTION = TetherMath::FRICTION_IN_PIPE;

TetherMath::PullTracker tracker(TetherMath::dryPullPerM(CAT5E, FRICTION), FRICTION);

tracker.straight(100);              // from the odometer, in meters
tracker.bend(45);                   // from the compass, in degrees
float pull = tracker.pullN();       // 12.2 N
float left = tracker.metersLeft(40);  // 300 m until the cable pulls with 40 N
```

A straight meter adds weight × friction. A bend multiplies the pull that is already in the cable by e^(friction × angle). That is why a bend at the far end costs much more than the same bend at the entrance.

## Functions

| Function | Result |
| --- | --- |
| `weightInAir`, `weightInWater` | Weight of the cable in N per meter |
| `dryPullPerM`, `wetPullPerM` | Pull that one meter of straight cable adds, with slope and water drag |
| `pullAfterBend` | Pull behind a bend |
| `pullAtRobot` | Pull at the robot with the bends spread evenly over the route |
| `pullIfBendsComeLast` | The worst case: all bends at the far end |
| `reachM` | Distance at which the pull reaches a limit |
| `pullLeftOnSlope`, `pullLeftOnReturn` | Pull that a ground robot has left on a slope, and on the way back |
| `pullLeftInWater` | Thrust that an ROV has left for its tether |
| `routeLossDb`, `linkMarginDb`, `linkReachKm` | Loss, margin and longest route of a fiber link |

Units: m, mm, g per m, N, degrees, dB, dBm. Use a water density of `SEA_WATER` for the sea.

## What the numbers are worth

- All results are estimates. The friction of 0.35 is a planning value for a pipe. Real pipes lie between about 0.2 and 0.5.
- Measure the pull of your robot with a luggage scale and use half of it. The rest is needed for driving and steering.
- The tests compare every function with the [JavaScript calculators](https://github.com/zbl1998-sdjn/rov-fiber-tether-tools), which list the formulas and sources. The examples compile for Arduino Uno, MKR WiFi 1010 and ESP32. Nobody has run the library on a robot yet. Please [tell us](https://github.com/zbl1998-sdjn/TetherMath/issues) how your measurements compare.
- Do not use it as a safety device.

The same calculation with drawings runs in the browser: [cable pull calculator](https://www.fiberopticlinks.com/tools/cable-pull-calculator/) and [link budget calculator](https://www.fiberopticlinks.com/tools/optical-link-budget-calculator/).

For Rust there is a [crate with the same functions](rust/).

## Who makes this

OPTYRON supplies [fiber optic spools and transceivers](https://www.fiberopticlinks.com/) for civilian robots. The library works for any cable. MIT License.
