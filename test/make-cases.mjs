// Writes the expected values for the tests. They come from the JavaScript calculators, not from this library.
// node test/make-cases.mjs <folder of rov-fiber-tether-tools>
import { writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const from = (file) => import(pathToFileURL(resolve(process.argv[2], file)).href);
const { pullAlong, pullAt, pullLeft, pullTerms, reachFor, weightPerM } = await from("src/field/cable-pull.mjs");

const CABLES = [[6, 27], [7.6, 43], [2.7, 5.73], [0.65, 0.43], [10, 120]];
const ROUTES = [[50, 0, 0], [500, 180, 0], [1000, 270, 5], [3000, 45, -3], [250, 720, 20]];
const LIMIT_N = 60;

const cases = CABLES.flatMap(([odMm, gPerM]) => ROUTES.flatMap(([lengthM, bendsDeg, climbDeg]) => [0.2, 0.35, 0.5].flatMap((friction) =>
  [[false, 0, 1000], [true, 0.3, 1000], [true, 0.8, 1025]].map(([wet, speedMs, density]) => {
    const cable = { odMm, gPerM, wetG: null };
    const terms = pullTerms({ cable, wet, friction, speedMs, lengthM, bends: 1, angleDeg: bendsDeg, climbDeg, density });
    const reach = reachFor(terms, LIMIT_N);
    const last = pullAlong(terms.a, friction, [{ lengthM, bendDeg: bendsDeg }]);
    return [odMm, gPerM, lengthM, bendsDeg, climbDeg, friction, wet ? 1 : 0, speedMs, density,
      weightPerM(cable, wet, density), terms.a, pullAt(terms, lengthM), last, LIMIT_N, Number.isFinite(reach) ? reach : -1];
  }))));

/** Robots by pull on level ground and mass, on ramps down and up. */
const slopes = [[163, 50], [245, 50], [40, 12], [400, 90]].flatMap(([pullN, massKg]) =>
  [-30, -20, -18, -15, -10, -5, -1, 0, 1, 5, 10, 15, 18, 20, 30].map((climbDeg) =>
    [pullN, massKg, climbDeg, pullLeft({ pullN, massKg, climbDeg }), pullLeft({ pullN, massKg, climbDeg: -climbDeg })]));

const cell = (v) => `${Number(v).toPrecision(9)}`.replace(/^(-?\d+)$/, "$1.0");
const table = (name, rows) => `const double ${name}[][${rows[0].length}] = {\n${rows.map((r) => `  {${r.map(cell).join(", ")}},`).join("\n")}\n};`;
const csv = (head, rows) => `# ${head}\n${rows.map((r) => r.map((v) => `${Number(Number(v).toPrecision(12))}`).join(",")).join("\n")}\n`;

const here = dirname(fileURLToPath(import.meta.url));
const save = (file, text) => writeFileSync(resolve(here, file), text);
save("cases.h", `// Made by make-cases.mjs. Do not edit.\n${table("CASES", cases)}\n\n${table("SLOPES", slopes)}\n`);
save("../rust/tests/cases.csv", csv("diameter,g_per_m,length,bends,climb,friction,wet,speed,density,weight,pull_per_m,pull,bends_last,limit,reach", cases));
save("../rust/tests/slopes.csv", csv("pull,robot_kg,climb,left,left_on_return", slopes));
