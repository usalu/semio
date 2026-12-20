import { existsSync, lstatSync, readFileSync, statfsSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const owner = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane");
const { lanePathsV1, laneRestartHeldV1 } = await import(pathToFileURL(join(owner, "🟦️.ts")).href);
const { evictIdleLanesForSpaceV1, samePoolFilesystemV1 } = await import(pathToFileURL(join(owner, "🏊️pool/🟦️.ts")).href);
const root = "/Users/ueli/.l/3f08/x/p-16c1dec9/m/u";
const gateBytes = 7680 * 2 ** 20;
const attempts = [
  {
    lane: "p541e83", origin: "224bf39e3e813ebcede5606b096efbde9203ce130b0ee54491217c5ea41b133e",
    cut: "019fce245886", generation: "w3bZF8C", failure: /E0428.*ListDeltaView/u,
    log: "layout-dec20-native-outcome-retry.log",
  },
  {
    lane: "p7de319", origin: "6b2dbb5652877367dd8f6a1fc80ec4516604fd899f169e8557315e6703b0257e",
    cut: "1717d0aeb5f6", generation: "wNdy6G2", failure: /E0599.*retained_output/u,
    log: "layout-dec20-mutation-diff-retry.log",
  },
];
const parse = path => JSON.parse(readFileSync(path, "utf8"));
const freeBytes = () => {
  const { bsize, bavail } = statfsSync(root);
  return bsize * bavail;
};
const guards = new Map();
for (const attempt of attempts) {
  const paths = lanePathsV1(root, attempt.lane);
  if (!existsSync(paths.base)) continue;
  const evidence = readFileSync(join(import.meta.dir, "🗑️generated", attempt.log), "utf8");
  if (!evidence.includes("/c/" + attempt.cut) || !evidence.includes("/runs/" + attempt.generation) ||
      !attempt.failure.test(evidence) || !evidence.includes("Cancelled (SIGINT); leases released.")) {
    throw Error("Cancelled Layout owner evidence is missing for " + attempt.lane);
  }
  const original = lstatSync(paths.base);
  const exactLane = () => {
    const current = lstatSync(paths.base);
    if (!current.isDirectory() || current.isSymbolicLink() || current.ino !== original.ino ||
        !samePoolFilesystemV1(lstatSync(root).dev, current.dev)) return false;
    const metadata = parse(join(paths.base, "lane.json"));
    const snapshot = parse(join(paths.base, "semio-snapshot-root.json"));
    return metadata.id === attempt.lane && metadata.origin === attempt.origin &&
      metadata.crates.join() === "semio-hub-layout-component" &&
      snapshot.root === "/Users/ueli/.l/3f08/c/" + attempt.cut;
  };
  if (!exactLane()) throw Error("Unexpected Layout lane identity for " + attempt.lane);
  guards.set(attempt.lane, exactLane);
}
const now = Date.now();
const before = freeBytes();
const held = [...guards.keys()].filter(lane => laneRestartHeldV1(root, lane, now));
console.log(JSON.stringify({ candidates: [...guards.keys()], held, freeBytes: before, gateBytes }));
if (before >= gateBytes || !process.argv.includes("--apply")) process.exit(0);
const removed = await evictIdleLanesForSpaceV1(root, {
  gateBytes,
  hostFreeBytes: freeBytes,
  eligible: id => !laneRestartHeldV1(root, id, Date.now()) && guards.get(id)?.() === true,
}, now, (event, details) => console.log(JSON.stringify({ event, details })));
console.log(JSON.stringify({ removed, freeBytes: freeBytes(), recoveredBytes: freeBytes() - before }));
