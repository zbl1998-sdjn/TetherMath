// Compares the library with the JavaScript calculators. Build: see .github/workflows/test.yml
#include <math.h>
#include <stdio.h>

#include "TetherMath.h"
#include "cases.h"

using namespace TetherMath;

static int checks = 0;
static int failures = 0;

static void near(const char *what, double got, double want, double absolute = 1e-4) {
  checks++;
  if (fabs(got - want) <= absolute + 3e-4 * fabs(want)) return;
  failures++;
  printf("FAIL %s: got %.6f, want %.6f\n", what, got, want);
}

static void compareWithCalculators() {
  for (const double *c : CASES) {
    const Cable cable = {(float)c[0], (float)c[1]};
    const float length = c[2], bends = c[3], climb = c[4], mu = c[5], speed = c[7], density = c[8];
    const bool wet = c[6] > 0;
    const float perM = wet ? wetPullPerM(cable, mu, speed, climb, density) : dryPullPerM(cable, mu, climb);
    near("weight", wet ? weightInWater(cable, density) : weightInAir(cable), c[9], 1e-5);
    near("pull per meter", perM, c[10], 1e-5);
    near("pull at robot", pullAtRobot(perM, length, bends, mu), c[11], 0.02);
    near("bends last", pullIfBendsComeLast(perM, length, bends, mu), c[12], 0.05);
    if (c[10] > 0.001) near("reach", reachM(perM, c[13], bends / length, mu), c[14], 0.05);
  }
}

static void trackerFollowsTheRoute() {
  PullTracker tracker(0.1f, 0.35f);
  tracker.straight(100);
  near("tracker straight", tracker.pullN(), 10);
  tracker.bend(-90);
  near("tracker bend", tracker.pullN(), 10 * exp(0.35 * M_PI / 2));
  near("tracker left", tracker.metersLeft(20), (20 - 10 * exp(0.35 * M_PI / 2)) / 0.1, 0.01);
  near("tracker at limit", tracker.metersLeft(10), 0);
  tracker.straight(-5);
  near("tracker distance", tracker.distanceM(), 100);
  tracker.reset();
  near("tracker reset", tracker.pullN() + tracker.distanceM(), 0);
}

static void slopesMatchTheCalculators() {
  for (const double *s : SLOPES) {
    near("on the slope", pullLeftOnSlope(s[0], s[1], s[2]), s[3], 1e-3);
    near("on the way back", pullLeftOnReturn(s[0], s[1], s[2]), s[4], 1e-3);
  }
  near("half speed", pullLeftInWater(80, 2, 1), 60);
  near("too fast", pullLeftInWater(80, 1.5f, 2), 0);
  near("no full speed", pullLeftInWater(80, 0, 1), 0);
}

static void limitsAndLight() {
  near("no pull, no limit", reachM(0, 50, 0.1f, 0.35f), -1);
  near("no usable pull", reachM(0.1f, 0, 0, 0.35f), 0);
  near("loss", routeLossDb(5, 0.35f, 1.8f), 3.55);
  near("margin", linkMarginDb(-9, -25, 3.55f), 12.45);
  near("light reach", linkReachKm(-9, -25, 0.35f, 1.8f, 3), 32);
  near("no light left", linkReachKm(-9, -10, 0.35f, 1.8f, 3), 0);
}

int main() {
  compareWithCalculators();
  trackerFollowsTheRoute();
  slopesMatchTheCalculators();
  limitsAndLight();
  printf("%d checks, %d failures\n", checks, failures);
  return failures ? 1 : 0;
}
