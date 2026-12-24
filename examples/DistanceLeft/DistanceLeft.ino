/*
  A crawler drives 100 m into a pipe, turns 45 degrees and drives on.
  The sketch prints the estimated pull of the cable and the meters that are left.
  Replace the two loops with values from your odometer and your compass.
*/
#include <TetherMath.h>

const TetherMath::Cable CABLE = {6.0, 27.0};  // Cat 5e: 6 mm, 27 g per meter
const float USABLE_PULL = 40.0;               // N, measure it with a scale and keep a reserve

TetherMath::PullTracker tracker(TetherMath::dryPullPerM(CABLE, TetherMath::FRICTION_IN_PIPE), TetherMath::FRICTION_IN_PIPE);

void report() {
  Serial.print(tracker.distanceM(), 0);
  Serial.print(F(" m, pull "));
  Serial.print(tracker.pullN(), 1);
  Serial.print(F(" N, meters left "));
  Serial.println(tracker.metersLeft(USABLE_PULL), 0);
}

void setup() {
  Serial.begin(115200);
  for (int i = 0; i < 10; i++) tracker.straight(10);
  report();
  tracker.bend(45);
  report();
  for (int i = 0; i < 10; i++) tracker.straight(10);
  report();
}

void loop() {}
