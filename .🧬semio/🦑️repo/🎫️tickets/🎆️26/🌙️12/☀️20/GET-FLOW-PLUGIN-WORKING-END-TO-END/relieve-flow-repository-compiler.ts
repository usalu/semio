import { lstatSync, realpathSync, statfsSync, statSync } from "node:fs";
import { resolve } from "node:path";
import { readLaneV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts";
import { compilerActiveInLaneV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧹️gc/🛡️compilers/🟦️.ts";
import { removeIdleLaneV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts";
import { endRunV1, readRunOwnerV1, runOwnerStateV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🏃️run-owner/🟦️.ts";

const workspace = realpathSync(process.cwd());
const root = resolve(workspace, ".cache/b/r/m/u");
const minimum = 5138;
const candidates = [
  {id: "pf4c46", crate: "semio-plugin-actor-input-decoder", usedMs: 1797839438057},
  {id: "p93c39", crate: "semio-os-flow-host", usedMs: 1797839499934},
];
if (process.argv.includes("--settled-flow-numeric")) {
  const log = await Bun.file(resolve(import.meta.dir, "🗑️generated/native-flow-laws-numeric.log")).text();
  if (!log.includes("[repo cargo] building in lane p1758f (warm)") ||
      !log.includes("test math_oracle_output_reaches_native_canvas_preview ... ok") ||
      !log.includes("test result: ok. 1 passed; 0 failed;")) throw Error("Successful Flow numerical run and exact lane required");
  candidates.push({id: "p1758f", crate: "semio-os-flow-host-laws", usedMs: 1797850099215});
}
if (realpathSync(root) !== root || statSync(root).dev === statSync(workspace).dev) throw Error("Exact mounted repository compiler image required");

/** 🧮️ Measures available physical bytes on the mounted compiler filesystem. */
function freeMiB(): number {
  const {bavail, bsize} = statfsSync(root, {bigint: true});
  return Number(bavail * bsize / 1048576n);
}

if (process.argv.includes("--ended-flow-runs")) {
  const runs = resolve(root, "../components/runs");
  if (realpathSync(runs) !== runs || statSync(runs).dev !== statSync(root).dev) throw Error("Exact compiler run storage required");
  for (const id of ["wEB1qGR", "woVId0l", "wI15qyz"]) {
    const before = freeMiB();
    if (before >= minimum) break;
    const path = resolve(runs, id);
    if (!lstatSync(path,{throwIfNoEntry:false})?.isDirectory() ||
        realpathSync(path) !== path || !lstatSync(resolve(path,"r/report.md"),{throwIfNoEntry:false})?.isFile() ||
        runOwnerStateV1(readRunOwnerV1(path)) === "live") continue;
    const trimmed = endRunV1(path);
    console.log(JSON.stringify({id, trimmed, beforeMiB: before, afterMiB: freeMiB()}));
  }
}

for (const candidate of candidates) {
  const before = freeMiB();
  if (before >= minimum) break;
  const lane = readLaneV1(root, candidate.id);
  if (!lane || lane.workspace !== "3f08bbea4d32" || lane.usedMs !== candidate.usedMs ||
      lane.crates?.length !== 1 || lane.crates[0] !== candidate.crate ||
      compilerActiveInLaneV1(root, candidate.id)) continue;
  const retired = removeIdleLaneV1(root, candidate.id, Date.now());
  console.log(JSON.stringify({id: candidate.id, retired, beforeMiB: before, afterMiB: freeMiB()}));
}
console.log(JSON.stringify({requiredMiB: minimum, availableMiB: freeMiB()}));
