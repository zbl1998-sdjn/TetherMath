#include "TetherMath.h"

#include <math.h>

namespace TetherMath {

namespace {

constexpr float PI_F = 3.14159265358979f;
constexpr float NO_LIMIT = -1.0f;

float radians_(float degrees) { return degrees * PI_F / 180.0f; }

/* Friction acts on the weight across the slope, the weight itself acts along it. */
float slopePull(float weightN, float friction, float climbDeg) {
  const float angle = radians_(climbDeg);
  return friction * fabsf(weightN) * cosf(angle) + weightN * sinf(angle);
}

/* A cable that slides down by itself does not push the robot. */
float notNegative(float value) { return value > 0 ? value : 0; }

}  // namespace

float weightInAir(const Cable &cable) { return cable.gramsPerM / 1000.0f * GRAVITY; }

float weightInWater(const Cable &cable, float waterDensity) {
  const float radiusMm = cable.diameterMm / 2.0f;
  const float litersPerKm = PI_F * radiusMm * radiusMm;
  const float grams = cable.gramsPerM - litersPerKm * waterDensity / 1000.0f;
  return grams / 1000.0f * GRAVITY;
}

float dryPullPerM(const Cable &cable, float friction, float climbDeg) {
  return notNegative(slopePull(weightInAir(cable), friction, climbDeg));
}

float wetPullPerM(const Cable &cable, float friction, float waterSpeed, float climbDeg, float waterDensity) {
  const float skin = 0.5f * waterDensity * SKIN_DRAG * PI_F * (cable.diameterMm / 1000.0f) * waterSpeed * fabsf(waterSpeed);
  return notNegative(slopePull(weightInWater(cable, waterDensity), friction, climbDeg) + skin);
}

float pullAfterBend(float pullN, float bendDeg, float friction) {
  return pullN * expf(friction * radians_(fabsf(bendDeg)));
}

float pullAtRobot(float pullPerM, float lengthM, float bendsDeg, float friction) {
  const float growth = friction * radians_(fabsf(bendsDeg));
  const float straight = pullPerM * lengthM;
  if (growth < 0.001f) return straight * (1.0f + growth / 2.0f);  // expf(x) - 1 loses digits near zero
  return straight * (expf(growth) - 1.0f) / growth;
}

float pullIfBendsComeLast(float pullPerM, float lengthM, float bendsDeg, float friction) {
  return pullAfterBend(pullPerM * lengthM, bendsDeg, friction);
}

float reachM(float pullPerM, float limitN, float bendsDegPerM, float friction) {
  if (limitN <= 0) return 0;
  if (pullPerM <= 0) return NO_LIMIT;
  const float growthPerM = friction * radians_(fabsf(bendsDegPerM));
  const float straight = limitN / pullPerM;
  const float x = straight * growthPerM;
  if (x < 0.001f) return straight * (1.0f - x / 2.0f);
  return logf(1.0f + x) / growthPerM;
}

float pullLeftOnSlope(float pullN, float robotKg, float climbDeg) {
  const float angle = radians_(climbDeg);
  const float left = pullN * cosf(angle) - robotKg * GRAVITY * sinf(angle);
  return notNegative(left < pullN ? left : pullN);
}

float pullLeftOnReturn(float pullN, float robotKg, float climbDeg) { return pullLeftOnSlope(pullN, robotKg, -climbDeg); }

float pullLeftInWater(float thrustN, float fullSpeed, float waterSpeed) {
  if (fullSpeed <= 0) return 0;
  const float share = waterSpeed / fullSpeed;
  return thrustN * notNegative(1.0f - share * share);
}

float linkMarginDb(float txDbm, float sensitivityDbm, float lossDb) { return txDbm - sensitivityDbm - lossDb; }

float routeLossDb(float km, float dbPerKm, float otherDb) { return km * dbPerKm + otherDb; }

float linkReachKm(float txDbm, float sensitivityDbm, float dbPerKm, float otherDb, float reserveDb) {
  if (dbPerKm <= 0) return 0;
  return notNegative(linkMarginDb(txDbm, sensitivityDbm, otherDb + reserveDb) / dbPerKm);
}

void PullTracker::straight(float meters) {
  if (meters <= 0) return;
  pull += perM * meters;
  distance += meters;
}

void PullTracker::bend(float degrees) { pull = pullAfterBend(pull, degrees, mu); }

void PullTracker::reset() {
  pull = 0;
  distance = 0;
}

float PullTracker::metersLeft(float limitN) const {
  if (pull >= limitN) return 0;
  return perM > 0 ? (limitN - pull) / perM : NO_LIMIT;
}

}  // namespace TetherMath
