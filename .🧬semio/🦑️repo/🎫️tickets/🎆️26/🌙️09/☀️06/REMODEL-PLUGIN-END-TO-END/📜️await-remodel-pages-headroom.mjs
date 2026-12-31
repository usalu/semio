import assert from "node:assert/strict";
import { statfsSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [cache, lane, digest, ...flags] = process.argv.slice(2);
assert.ok(cache && /^q[a-f0-9]{6}$/u.test(lane ?? "") && /^[a-f0-9]{64}$/u.test(digest ?? ""));
assert.ok(flags.length === 0 || flags.length === 1 && flags[0] === "--once");
const workspace = process.cwd();
const library = resolve(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library");
const units = resolve(library, "⚡️caching/🦀️cargo/🗃️unit-cache");
const readUnit = file => import(pathToFileURL(resolve(units, file)).href);
const [
  { laneAffinityV1, lanePathsV1, readLaneV1 },
  { planLaneGrowthV1 },
  { measureForecastV1, readForecastV1 },
  { growthReservationDirectoryV1, readGrowthReservationsV1, reservedByPeersV1 },
  { headroomFloorBytesV1 },
] = await Promise.all([
  readUnit("🧵️lane/🟦️.ts"),
  readUnit("🧹️gc/🔮️growth/🟦️.ts"),
  readUnit("🧹️gc/🔮️growth/🟦️forecast.ts"),
  readUnit("🧹️gc/🔮️growth/🟦️reservation.ts"),
  readUnit("🧹️gc/🏦️headroom/🟦️.ts"),
]);
const root = resolve(cache);
const record = readLaneV1(root, lane);
assert.deepEqual(record?.crates, ["semio-plugin-describe"], "The observed descriptor lane identity changed.");
const affinity = laneAffinityV1(record.workspace, record.crateKey);
const forecast = affinity === undefined ? undefined : readForecastV1(root, affinity);
assert.ok(Number.isSafeInteger(forecast?.settled), "The managed descriptor growth forecast is unavailable.");
const ledger = growthReservationDirectoryV1();
const stopping = new AbortController();
let child;
for (const signal of ["SIGINT", "SIGTERM"]) process.on(signal, () => {
  stopping.abort();
  child?.kill(signal);
});

let reportAt = 0;
for (;;) {
  if (stopping.signal.aborted) process.exit(130);
  const nowMs = Date.now();
  const physical = statfsSync(root);
  const { bytes, incrementalBytes } = measureForecastV1(lanePathsV1(root, lane).base);
  const volumeBytes = physical.blocks * physical.bsize;
  const freeBytes = physical.bavail * physical.bsize;
  const floorBytes = headroomFloorBytesV1(volumeBytes);
  const { reservedBytes, peers } = reservedByPeersV1({
    rows: readGrowthReservationsV1(ledger, nowMs), image: root, lane, hostBound: true, nowMs,
  });
  const result = planLaneGrowthV1({
    volumeBytes, freeBytes, floorBytes, reservedBytes, laneBytes: bytes,
    laneIncrementalBytes: incrementalBytes, incremental: "off", settledBytes: forecast.settled, peakBytes: forecast.peak ?? null,
  });
  if (result.verdict === "admit" || nowMs >= reportAt || flags.includes("--once")) {
    console.log(JSON.stringify({ kind: "remodel-descriptor-storage-observation", freeBytes, floorBytes, reservedBytes, peers, ...result }));
    reportAt = nowMs + 60_000;
  }
  if (flags.includes("--once")) break;
  if (result.verdict === "admit") {
    child = Bun.spawn(["repo", "./📜️script.ts", "dev", "browser-site", "remodel", "release", `--component-source=${digest}`], {
      cwd: workspace, stdin: "ignore", stdout: "inherit", stderr: "inherit",
      env: { ...process.env, SEMIO_REPO_SEAL: "promote", SEMIO_DIAGNOSTICS: "timing", CARGO_BUILD_JOBS: "1", SEMIO_OFFLOAD: "never" },
    });
    const status = await child.exited;
    console.log(`Remodel Pages release owner exited ${status}`);
    process.exit(stopping.signal.aborted ? 130 : status);
  }
  await Bun.sleep(15_000);
}
