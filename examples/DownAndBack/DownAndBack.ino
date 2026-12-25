/*
  Before a robot drives down a ramp: does it get back up?
  The sketch reads the slope in degrees from the serial monitor.
  Put the pull and the mass of your robot in, or read the slope from a tilt sensor.
*/
#include <TetherMath.h>

const float ROBOT_PULL = 163.0;  // N on level ground, an example: measure yours with a scale
const float ROBOT_KG = 50.0;

void setup() {
  Serial.begin(115200);
  Serial.println(F("Ramp down, in degrees?"));
}

void loop() {
  const float ramp = Serial.parseFloat();
  if (ramp <= 0) return;
  const float left = TetherMath::pullLeftOnReturn(ROBOT_PULL, ROBOT_KG, -ramp);
  Serial.print(ramp, 1);
  Serial.print(F(" degrees: "));
  if (left <= 0) {
    Serial.println(F("it gets down, but not back up"));
    return;
  }
  Serial.print(left, 0);
  Serial.println(F(" N left for the cable on the way back"));
}
