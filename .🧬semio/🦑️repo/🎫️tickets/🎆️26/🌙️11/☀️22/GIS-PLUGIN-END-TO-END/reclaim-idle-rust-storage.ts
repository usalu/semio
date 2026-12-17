import { statfsSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [owner, store, action] = process.argv.slice(2);
const { estimateUnitStorageV1, reclaimUnitStorageV1 } = await import(pathToFileURL(resolve(owner)).href);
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
const collect = action === "estimate" ? estimateUnitStorageV1 : reclaimUnitStorageV1;
const bytes = needBytes > 0 ? await collect(store, needBytes, { signal: stop.signal }) : 0;
console.log(JSON.stringify({ action, before, after: available(), needBytes, bytes }));
