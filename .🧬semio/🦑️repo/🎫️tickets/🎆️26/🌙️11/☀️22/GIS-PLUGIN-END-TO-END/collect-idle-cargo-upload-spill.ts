import { statfsSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [owner, directory] = process.argv.slice(2);
const { pruneSpillObjectsV1 } = await import(pathToFileURL(resolve(owner)).href);
const freeBytes = () => {
  const volume = statfsSync(directory);
  return volume.bavail * volume.bsize;
};
const before = freeBytes();
const report = pruneSpillObjectsV1(directory);
console.log(JSON.stringify({ before, after: freeBytes(), report }));
