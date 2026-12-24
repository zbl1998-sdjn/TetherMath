/*
  Light margin of a fiber link: 5 km of fiber, two connectors and one splice.
  Take the power and the sensitivity from the data sheet of your transceivers.
*/
#include <TetherMath.h>

const float TX_DBM = -9.0;            // lowest launch power
const float SENSITIVITY_DBM = -25.0;  // receiver sensitivity
const float DB_PER_KM = 0.35;         // single-mode fiber at 1310 nm, factory limit
const float OTHER_DB = 2 * 0.75 + 0.3;
const float RESERVE_DB = 3.0;

void setup() {
  Serial.begin(115200);
  const float loss = TetherMath::routeLossDb(5.0, DB_PER_KM, OTHER_DB);
  Serial.print(F("Loss dB: "));
  Serial.println(loss, 2);
  Serial.print(F("Margin dB: "));
  Serial.println(TetherMath::linkMarginDb(TX_DBM, SENSITIVITY_DBM, loss), 2);
  Serial.print(F("Longest route km: "));
  Serial.println(TetherMath::linkReachKm(TX_DBM, SENSITIVITY_DBM, DB_PER_KM, OTHER_DB, RESERVE_DB), 1);
}

void loop() {}
