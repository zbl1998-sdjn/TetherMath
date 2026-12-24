// Writes the expected values for test.cpp. They come from the JavaScript calculators, not from this library.
// node test/make-cases.mjs <folder of rov-fiber-tether-tools> > test/cases.h
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const from = (file) => import(pathToFileURL(resolve(process.argv[2], file)).href);
const { pullAlong, pullAt, pullTerms, reachFor, weightPerM } = await from("src/field/cable-pull.mjs");

const CABLES = [[6, 27], [7.6, 43], [2.7, 5.73], [0.65, 0.43], [10, 120]];
const ROUTES = [[50, 0, 0], [500, 180, 0], [1000, 270, 5], [3000, 45, -3], [250, 720, 20]];
const row = (values) => `  {${values.map((v) => `${Number(v).toPrecision(9)}`.replace(/^(-?\d+)$/, "$1.0")).join(", ")}},`;

const rows = CABLES.flatMap(([odMm, gPerM]) => ROUTES.flatMap(([lengthM, bendsDeg, climbDeg]) => [0.2, 0.35, 0.5].flatMap((friction) =>
  [[false, 0, 1000], [true, 0.3, 1000], [true, 0.8, 1025]].map(([wet, speedMs, density]) => {
    const cable = { odMm, gPerM, wetG: null };
    const terms = pullTerms({ cable, wet, friction, speedMs, lengthM, bends: 1, angleDeg: bendsDeg, climbDeg, density });
    const limit = 60;
    const reach = reachFor(terms, limit);
    const last = pullAlong(terms.a, friction, [{ lengthM, bendDeg: bendsDeg }]);
    return row([odMm, gPerM, lengthM, bendsDeg, climbDeg, friction, wet ? 1 : 0, speedMs, density,
      weightPerM(cable, wet, density), terms.a, pullAt(terms, lengthM), last, limit, Number.isFinite(reach) ? reach : -1]);
  }))));

console.log(`// Made by make-cases.mjs. Do not edit.\nconst double CASES[][15] = {\n${rows.join("\n")}\n};`);
