/*
  TetherMath - cable pull and optical link margin for tethered robots.

  Estimates how hard a cable pulls at an ROV, pipe crawler or ground robot,
  how far the robot gets, and how much light margin a fiber link has left.
  All results are estimates. Friction is an assumption until you measure it.

  MIT License, OPTYRON, https://www.fiberopticlinks.com/tools/
*/
#ifndef TETHER_MATH_H
#define TETHER_MATH_H

namespace TetherMath {

constexpr float GRAVITY = 9.80665f;        // m/s2
constexpr float FRESH_WATER = 1000.0f;     // kg/m3
constexpr float SEA_WATER = 1025.0f;       // kg/m3
constexpr float SKIN_DRAG = 0.02f;         // drag coefficient along the cable
constexpr float FRICTION_IN_PIPE = 0.35f;  // planning value, real pipes: about 0.2 to 0.5

struct Cable {
  float diameterMm;
  float gramsPerM;  // weight in air
};

/* Weight in N per meter. Negative in water means that the cable floats. */
float weightInAir(const Cable &cable);
float weightInWater(const Cable &cable, float waterDensity = FRESH_WATER);

/* Pull that one meter of straight cable adds, in N. climbDeg: positive = the robot drives up. */
float dryPullPerM(const Cable &cable, float friction, float climbDeg = 0);

/* The same under water. waterSpeed: robot speed plus current against it, in m/s. */
float wetPullPerM(const Cable &cable, float friction, float waterSpeed, float climbDeg = 0,
                  float waterDensity = FRESH_WATER);

/* Pull behind a bend: pull before the bend x e^(friction x angle). */
float pullAfterBend(float pullN, float bendDeg, float friction);

/* Pull at the robot when the bends are spread evenly over the route. bendsDeg: sum of all bends. */
float pullAtRobot(float pullPerM, float lengthM, float bendsDeg, float friction);

/* Pull at the robot when all bends lie at the far end, the worst case. */
float pullIfBendsComeLast(float pullPerM, float lengthM, float bendsDeg, float friction);

/* Distance in m at which the pull reaches limitN. bendsDegPerM: bends per meter of route.
   Returns a negative number when the cable never reaches the limit. */
float reachM(float pullPerM, float limitN, float bendsDegPerM, float friction);

/* Pull in N that a ground robot has left for its cable on a slope. pullN: measured on level ground.
   climbDeg: positive = uphill. Downhill the result is not raised above pullN. */
float pullLeftOnSlope(float pullN, float robotKg, float climbDeg);

/* What is left when the robot drives the same slope back. 0 = it gets down but not back up. */
float pullLeftOnReturn(float pullN, float robotKg, float climbDeg);

/* Thrust in N that an ROV has left for its tether. Both speeds in the same unit.
   waterSpeed: speed of the vehicle plus the current against it. */
float pullLeftInWater(float thrustN, float fullSpeed, float waterSpeed);

/* Optical power left above the receiver sensitivity, in dB. */
float linkMarginDb(float txDbm, float sensitivityDbm, float lossDb);

/* Loss of a fiber route in dB. otherDb: connectors, splices, bends and joints together. */
float routeLossDb(float km, float dbPerKm, float otherDb);

/* Longest route in km that still leaves reserveDb. Returns 0 when nothing is left. */
float linkReachKm(float txDbm, float sensitivityDbm, float dbPerKm, float otherDb, float reserveDb);

/*
  Follows the pull while the robot drives. Feed it from the odometer and the
  compass: straight parts and bends in the order in which the robot meets them.
*/
class PullTracker {
 public:
  PullTracker(float pullPerM, float friction) : perM(pullPerM), mu(friction) {}
  void straight(float meters);
  void bend(float degrees);  // left or right makes no difference
  void reset();
  float pullN() const { return pull; }
  float distanceM() const { return distance; }
  float metersLeft(float limitN) const;  // straight ahead, without more bends

 private:
  float perM;
  float mu;
  float pull = 0;
  float distance = 0;
};

}  // namespace TetherMath

#endif
