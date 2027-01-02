import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { realpathSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { inspectMountedNest } from "./mount-observation.mjs";

const here = dirname(fileURLToPath(import.meta.url));
const args = process.argv.slice(2);
const domEvidence = args[0] === "--dom-evidence";
if (domEvidence) args.shift();
const diagnostics = ["live-contour-target", "immediate-part-shrink", "linked-mesh", "curve-order-live", "curve-hover-stationary", "curve-remove-live", "curve-ready", "curve-structure-live", "curve-pin-live", "curve-fill-live", "curve", "curve-pointer", "curve-pointer-live", "curve-move-live", "canvas-2d", "canvas-2d-live", "resident-edits", "resident-stock", "live-pin", "live-pin-configured", "live-2d", "subset-sum", "german", "fill-tool", "fill-tool-run", "canvas-3d", "canvas-3d-compact", "hover-3d", "hover-3d-stationary", "waiting-3d-live", "waiting-3d-drag-live", "target-3d-live", "target-2d-live", "hover-2d", "live-stock-count", "live-stock-kind", "cold-restore"];
const selected = [];
while (args[0]?.startsWith("--") && diagnostics.includes(args[0].slice(2))) {
  const name = args.shift().slice(2);
  assert.ok(!selected.includes(name), `Duplicate browser diagnostic: ${name}`);
  selected.push(name);
}
if (args[0] === "--help") {
  console.log("Usage: mount-smoke.mjs [--dom-evidence] [--live-contour-target|--immediate-part-shrink|--linked-mesh|--curve-order-live|--curve-hover-stationary|--curve-remove-live|--curve-ready|--curve-structure-live|--curve-pin-live|--curve-fill-live|--curve|--curve-pointer|--curve-pointer-live|--curve-move-live|--canvas-2d|--canvas-2d-live|--resident-edits|--resident-stock|--live-pin|--live-pin-configured|--live-2d|--subset-sum|--german|--fill-tool|--fill-tool-run|--canvas-3d|--canvas-3d-compact|--hover-3d|--hover-3d-stationary|--waiting-3d-live|--waiting-3d-drag-live|--target-3d-live|--target-2d-live|--hover-2d|--live-stock-count|--live-stock-kind|--cold-restore ...] STAGE EXPECTED_COMPONENT_SOURCE_DIGEST EXPECTED_COMPONENT_SHA256 BUILD_2D BUILD_3D NATIVE_RESULT_2D NATIVE_RESULT_3D");
  process.exit(0);
}
const [site, expectedSource, expectedWasm, built2d, built3d, ...nativeResults] = args;
assert.ok(site && built2d && built3d && /^[0-9a-f]{64}$/.test(expectedSource ?? "") && /^[0-9a-f]{64}$/.test(expectedWasm ?? ""),
  "A staged site, independently accepted component digests and managed browser output roots are required.");
assert.equal(nativeResults.length, 2, "Supply both native browser release results.");
const root = realpathSync(site);
const verification = spawnSync("repo", ["tools", "exec", "--light", "python", "--", join(here, "verify.py"), root, expectedSource, expectedWasm, realpathSync(built2d), realpathSync(built3d), ...nativeResults.map(path => realpathSync(path))], {
  stdio: "inherit",
  env: { ...process.env, PYTHONDONTWRITEBYTECODE: "1" },
});
if (verification.error) throw verification.error;
if (verification.status !== 0) process.exit(verification.status ?? 1);

const evidenceRun = process.env.NEST_PAGES_EVIDENCE_RUN;
assert.ok(evidenceRun === undefined || /^[a-z0-9][a-z0-9-]{0,40}$/.test(evidenceRun), "Evidence run must be a short directory name");
const generated = join(here, "..", "🗑️generated", evidenceRun ?? "");
const modes = selected.length ? selected.flatMap((mode) => mode === "live-pin" ? ["live-pin-default", "live-pin-configured"] : [mode]) : [undefined];
const failures = [];
for (const mode of modes) {
  try {
    const evidence = domEvidence || mode?.startsWith("live-pin-") || ["curve-fill-live", "live-contour-target", "immediate-part-shrink", "linked-mesh", "subset-sum", "german", "live-2d", "canvas-2d", "canvas-2d-live", "live-stock-count", "live-stock-kind", "resident-stock", "cold-restore", "hover-3d", "waiting-3d-live", "waiting-3d-drag-live", "target-3d-live", "target-2d-live", "fill-tool-run"].includes(mode);
    await inspectMountedNest(root, mode ? join(generated, mode) : generated, { domEvidence: evidence, diagnostic: mode });
  } catch (error) {
    failures.push(new Error(mode ?? "baseline", { cause: error }));
  }
}
function reportFailure(error, depth = 0) {
  const indentation = "  ".repeat(depth);
  const message = error instanceof Error ? `${error.name}: ${error.message}` : String(error);
  const stack = error instanceof Error ? error.stack : undefined;
  const detail = stack?.includes(message) ? stack : [message, stack].filter(Boolean).join("\n");
  console.error(detail.split("\n").map(line => indentation + line).join("\n"));
  if (error instanceof AggregateError) {
    for (const child of error.errors) reportFailure(child, depth + 1);
  }
  if (error instanceof Error && error.cause !== undefined) reportFailure(error.cause, depth + 1);
}

if (failures.length) {
  console.error("Nest browser verification did not pass every requested check");
  for (const error of failures) reportFailure(error);
  process.exitCode = 1;
}
