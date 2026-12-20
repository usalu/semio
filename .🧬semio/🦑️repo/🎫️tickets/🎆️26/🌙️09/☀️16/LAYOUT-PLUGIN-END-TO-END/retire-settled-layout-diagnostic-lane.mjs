import { existsSync, lstatSync, readFileSync, statfsSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const owner = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane");
const { lanePathsV1, laneRestartHeldV1 } = await import(pathToFileURL(join(owner, "🟦️.ts")).href);
const { evictIdleLanesForSpaceV1, samePoolFilesystemV1 } = await import(pathToFileURL(join(owner, "🏊️pool/🟦️.ts")).href);
const store = "/Users/ueli/.l/3f08/x/p-16c1dec9/m";
const root = join(store, "u");
const lane = "p9beffe";
const gateBytes = 4352 * 1024 ** 2;
const paths = lanePathsV1(root, lane);
const attempt = join(store, "components/runs/wcPmQb5");
const freeBytes = () => {
  const { bsize, bavail } = statfsSync(root);
  return bsize * bavail;
};

if (!existsSync(paths.base)) {
  console.log(JSON.stringify({ lane, removed: false, absent: true, freeBytes: freeBytes() }));
  process.exit(0);
}

const base = lstatSync(paths.base);
const expectedOrigin = "c846d243a89d80eb268522212bc48854f1840bd168bb4a32594606cdd37e9b4f";
function matchesClosedAttempt() {
  const current = lstatSync(paths.base);
  if (!current.isDirectory() || current.isSymbolicLink() || current.ino !== base.ino || !samePoolFilesystemV1(lstatSync(root).dev, current.dev)) return false;
  const record = JSON.parse(readFileSync(join(paths.base, "lane.json"), "utf8"));
  const snapshot = JSON.parse(readFileSync(join(paths.base, "semio-snapshot-root.json"), "utf8"));
  const report = readFileSync(join(attempt, "r/report.md"), "utf8");
  return record.id === lane && record.origin === expectedOrigin && record.crates.join() === "semio-hub-layout-component"
    && snapshot.root === "/Users/ueli/.l/3f08/c/3d1f2460c8fd"
    && report.includes("| Failed units | 1 |") && /\| prototype-00 \| prototype \| wasm32-wasip2 \| [^|]+\| [^|]+\| 101 \| semio-hub-layout-component \|/u.test(report);
}

if (!matchesClosedAttempt()) throw Error("Exact settled Layout compiler lane required");
const before = freeBytes();
const held = laneRestartHeldV1(root, lane, Date.now());
console.log(JSON.stringify({ lane, held, freeBytes: before, gateBytes }));
if (held || before >= gateBytes || !process.argv.includes("--apply")) process.exit(0);

const removed = await evictIdleLanesForSpaceV1(root, {
  gateBytes,
  hostFreeBytes: freeBytes,
  eligible: id => id === lane && matchesClosedAttempt(),
}, Date.now(), (event, details) => console.log(JSON.stringify({ event, details })));
console.log(JSON.stringify({ removed, freeBytes: freeBytes(), recoveredBytes: freeBytes() - before }));
