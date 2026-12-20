
import assert from "node:assert/strict";
import { existsSync, readFileSync, realpathSync, statSync, statfsSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const sources = "/Users/ueli/.l/o/3f08/c/9f0c61f79116";
const cache = "/Users/ueli/.l/o/3f08/x/p-d3308c31/m/u";
const victim = "qc477bf";
const retained = "p6990cb";
const running = "q264079";
const device = 16777259;
const root = dirname(fileURLToPath(import.meta.url));
const lane = (name: string) => join(cache, "l", name);
const liveLaunch = readFileSync(join(root, "🗑️generated", "raster-react-2110.log"), "utf8");
const coldLaunch = readFileSync(join(root, "🗑️generated", "raster-react-2101.log"), "utf8");
assert.equal(realpathSync(cache), cache);
assert.equal(statSync(cache).dev, device);
assert.equal(statSync(lane(victim)).dev, device);
assert(existsSync(lane(retained)));
assert(liveLaunch.includes("digest 9f0c61f79116234c56c64eaafbee05ba5b69e8a449e68cbf0e9abfca341fce44"));
assert(liveLaunch.includes("CARGO_TARGET_DIR=" + lane(running) + "/t-ce555540"));
assert(!liveLaunch.includes("CARGO_TARGET_DIR=" + lane(victim) + "/t-ce555540"));
assert(coldLaunch.includes("CARGO_TARGET_DIR=" + lane(victim) + "/t-ce555540"));
assert(coldLaunch.includes("Cancelled (SIGINT); leases released."));
const metadata = JSON.parse(readFileSync(join(lane(victim), "lane.json"), "utf8"));
assert.equal(metadata.workspace, "3f08bbea4d32");
assert.deepEqual(metadata.crates, ["semio-plugin-describe"]);

const directory = "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🟦️.ts";
const { removeIdleLaneV1 } = await import(pathToFileURL(join(sources, directory)).href);
const available = () => {
  const stat = statfsSync(cache, { bigint: true });
  return Number(stat.bavail * stat.bsize / 1048576n);
};
const before = available();
const removed = removeIdleLaneV1(
  cache,
  victim,
  Date.now(),
  (event: string, detail: Record<string, unknown>) => console.log(event, JSON.stringify(detail)),
  (error: unknown) => console.error("Receipt retention refused", String(error)),
);
const after = available();
assert(existsSync(lane(retained)));
assert(existsSync(lane(running)));
console.log(JSON.stringify({ victim, removed, beforeMiB: before, afterMiB: after, retained, running }));
assert(removed && !existsSync(lane(victim)), "Managed lane owner did not retire the obsolete descriptor lane");
