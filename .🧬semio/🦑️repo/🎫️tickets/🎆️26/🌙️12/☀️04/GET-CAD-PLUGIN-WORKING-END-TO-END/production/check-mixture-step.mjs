/** 🧊️ OpenCASCADE reads the STEP export of old and shared imported solids: `node check-mixture-step.mjs DIRECTORY` after the editor law ran with `SEMIO_CAD_STEP_OUT=DIRECTORY`. Six unit boxes, in millimetres. */
import { spawnSync } from "node:child_process";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";

const reader = join(dirname(fileURLToPath(import.meta.url)), "check-exports-occt.mjs");
const run = spawnSync(process.execPath, [reader, process.argv[2], "mixture.step"], { encoding: "utf8" });
process.stdout.write(run.stdout + run.stderr);
const solids = JSON.parse(run.stdout.split("\n").find((line) => line.startsWith("[")) ?? "[]");
const unit = (solid) => Math.abs(solid.volume - 1e9) <= 1e3 && solid.faces === 6 && solid.size.every((value) => Math.abs(value - 1000) <= 1e-3);
const ok = run.status === 0 && solids.length === 6 && solids.every(unit);
console.log(ok ? "ok   six unit boxes read by OpenCASCADE" : `FAIL ${solids.length} solids`);
process.exit(ok ? 0 : 1);
