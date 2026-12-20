import { readFileSync, statfsSync } from "node:fs";
import { resolve } from "node:path";

const root = "/Users/ueli/.l/3f08/x/p-16c1dec9/m/u";
const lane = "pc5dd88";
const runPath = ".cache/f/runs/20261220T105411044Z-4868-hkzns5/run.json";
const { readLaneV1, removeLaneV1 } = await import(resolve("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🟦️.ts"));

const run = JSON.parse(readFileSync(runPath, "utf8"));
if (run.state !== "failed" || run.exitCode !== 1) {
  throw new Error("The recorded guest build is not in its terminal failed state.");
}

const now = Date.now();
const expected = {
  id: lane,
  session: "a3fba9d52db0.a1r5wnmrbav",
  agent: "01a29126-58c7-75c1-80e3-72731b4f6dfe",
  origin: "f74b62ef8ecb660da45ed1117be8233668c018782ae6ca3f9d1c78d0e5dead7a",
  usedMs: 1797771322471,
  holdUntilMs: 1797773121657,
};
const matches = () => {
  const record = readLaneV1(root, lane);
  return record !== undefined &&
    Object.entries(expected).every(([key, value]) => record[key] === value) &&
    record.crates?.length === 1 && record.crates[0] === "semio-hub-cad-component";
};
if (now < expected.holdUntilMs || !matches()) {
  throw new Error("The exact failed CAD lane is absent, occupied by a newer owner, or held for restart.");
}

const available = () => {
  const volume = statfsSync(root, { bigint: true });
  return volume.bavail * volume.bsize;
};
const before = available();
if (!removeLaneV1(root, lane, "lane", now, matches)) {
  throw new Error("The official lane owner refused to retire the exact failed CAD guest lane.");
}
const after = available();
console.log(JSON.stringify({ retired: lane, freedBytes: String(after - before), availableBytes: String(after) }));
