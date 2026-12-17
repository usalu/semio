/** 🔬️ Runs the focused Draw rechecks against the same source-verified local browser publication. */
import assert from "node:assert/strict";
import { join, resolve } from "node:path";

const [origin, staged, pin] = Bun.argv.slice(2);
assert(origin && staged && /^[a-f0-9]{64}$/.test(pin ?? ""));
const generated = join(import.meta.dir, "🗑️generated", "performance-dec10");
const previous = Bun.file(join(generated, "fresh-report-paged-canvas-corrected-de.json"));
const deadline = Date.now() + 300_000;
while (!await previous.exists()) {
  assert(Date.now() < deadline, "German smoke report did not arrive");
  await Bun.sleep(2000);
}
const localized = await previous.json();
assert(localized.verifiedBeforeAndAfter && localized.component === pin);

const runner = join(import.meta.dir, "run-fresh-draw-browser.ts");
const jobs = [
  { name: "corrected-broad-recheck", scenario: "vector-workloads", env: { DRAW_REPEAT_TRACE: "1" } },
  { name: "corrected-mixed-recheck", scenario: "viewer-mixed-svg", env: { DRAW_REQUIRE_SVG11_XLINK: "1" } },
  { name: "corrected-jpeg-diagnostics", scenario: "viewer-raster", env: {
    IO28_LARGE_RASTER_FORMAT: "jpeg",
    IO28_RASTER_START: "blank",
    IO28_RASTER_INGRESS_DIAGNOSTICS: "1",
    SEMIO_PROBE_GUEST_DIAGNOSTICS: "1",
  } },
];
let workload: ReturnType<typeof Bun.spawn> | undefined;
let stopping = false;
let status = 0;
const stop = () => {
  stopping = true;
  workload?.kill("SIGTERM");
};
process.once("SIGTERM", stop);
process.once("SIGINT", stop);
try {
  for (const { name, scenario, env } of jobs) {
    if (stopping) break;
    workload = Bun.spawn([
      "repo", "tools", "exec", "--light", "bun", "--",
      runner, origin, resolve(staged), pin!, "en", name, scenario,
    ], {
      env: { ...process.env, DRAW_FRESH_EXISTING_HOST: "1", ...env },
      stdin: "ignore", stdout: "inherit", stderr: "inherit",
    });
    const result = await workload.exited;
    workload = undefined;
    if (status === 0) status = result;
  }
  process.exitCode = stopping ? 130 : status;
} finally {
  process.off("SIGTERM", stop);
  process.off("SIGINT", stop);
}
