import { statfsSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const [laneOwner, ledgerOwner] = process.argv.slice(2);
const { snapshotBaseV1, snapshotPruneBackingV1 } = await import(pathToFileURL(resolve(laneOwner)).href);
const { cacheLedgerV1 } = await import(pathToFileURL(resolve(ledgerOwner)).href);
const quietMs = cacheLedgerV1().areas.find(area => area.id === "source-snapshots")?.collect?.quietMs;
if (!Number.isSafeInteger(quietMs) || quietMs < 0) throw new Error("Missing authored snapshot lane quiet time");

const base = await snapshotBaseV1(workspace);
const availableBytes = () => {
  const sample = statfsSync(base);
  return sample.bavail * sample.bsize;
};
const stop = new AbortController();
process.once("SIGINT", () => stop.abort());
process.once("SIGTERM", () => stop.abort());

const before = availableBytes();
const targetAvailableBytes = 8 * 1024 ** 3;
const retired = await snapshotPruneBackingV1(base, base, Date.now(), { targetAvailableBytes, quietMs, availableBytes }, {
  signal: stop.signal,
  progress: lane => console.log(JSON.stringify({ checkpoint: "eligible-idle-lane", lane })),
});
console.log(JSON.stringify({ before, after: availableBytes(), targetAvailableBytes, quietMs, retired }));
