import { statfsSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [collectorOwner, compilerOwner, store, action] = process.argv.slice(2);
const { collectIdleLanesV1 } = await import(pathToFileURL(resolve(collectorOwner)).href);
const { compilerActiveInLaneV1 } = await import(pathToFileURL(resolve(compilerOwner)).href);
if (action !== "estimate" && action !== "reclaim") throw new Error("Specify estimate or reclaim");

const available = () => {
  const sample = statfsSync(store);
  return sample.bavail * sample.bsize;
};
const before = available();
const needBytes = Math.max(0, 8 * 1024 ** 3 - before);
const stop = new AbortController();
process.once("SIGINT", () => stop.abort());
process.once("SIGTERM", () => stop.abort());

const result = await collectIdleLanesV1(join(store, "u"), {
  dryRun: action === "estimate",
  needBytes: () => needBytes,
  compilerActive: lane => compilerActiveInLaneV1(store, lane, {}),
  report: { language: "en", write: line => console.log(line) },
  signal: stop.signal,
});
console.log(JSON.stringify({ action, before, after: available(), needBytes, ...result }));
