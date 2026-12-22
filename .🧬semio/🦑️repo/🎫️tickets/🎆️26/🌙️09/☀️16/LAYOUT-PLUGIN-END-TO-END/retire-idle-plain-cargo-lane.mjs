import { lstatSync, readFileSync, statfsSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const laneModule = resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane");
const { lanePathsV1, laneRestartHeldV1 } = await import(pathToFileURL(resolve(laneModule, "🟦️.ts")).href);
const { evictIdleLanesForSpaceV1, readPoolV1, samePoolFilesystemV1 } = await import(pathToFileURL(resolve(laneModule, "🏊️pool", "🟦️.ts")).href);
const root = resolve(".cache/b/r/m/u");
const id = "pdad66";
const lane = lanePathsV1(root, id).base;
const now = Date.now();
const hostFreeBytes = () => {
  const { bavail, bsize } = statfsSync(root);
  return bavail * bsize;
};
const exactIdleLane = candidate => {
  if (candidate !== id || laneRestartHeldV1(root, id, Date.now())) return false;
  const file = lstatSync(lane);
  if (!file.isDirectory() || file.ino !== 108063621 || !samePoolFilesystemV1(lstatSync(".").dev, file.dev)) return false;
  const metadata = JSON.parse(readFileSync(resolve(lane, "lane.json"), "utf8"));
  return metadata.id === id && metadata.workspace === "b83efc33e293" && metadata.crateKey === "02f9543e9bc3" &&
    metadata.createdMs === 1797771364414 && metadata.usedMs === 1797790625205 &&
    metadata.crates.length === 1 && metadata.crates[0] === "semio-s-mutation-vectors";
};
const before = hostFreeBytes();
const candidate = readPoolV1(root, now).find(row => row.id === id);
const eligible = candidate !== undefined && !candidate.claimed && !candidate.held && exactIdleLane(id);
const apply = process.argv.includes("--apply");
const removed = apply && eligible && before < 24 * 2 ** 30
  ? await evictIdleLanesForSpaceV1(root, { gateBytes: 26 * 2 ** 30, eligible: exactIdleLane, hostFreeBytes }, now)
  : [];
console.log(JSON.stringify({ apply, candidate, eligible, before, after: hostFreeBytes(), removed }));
