import { readdirSync, statfsSync, statSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [owner, policy, directory] = process.argv.slice(2);
const { pruneSpillObjectsV1 } = await import(pathToFileURL(resolve(owner)).href);
const { spillBoundBytesV1 } = await import(pathToFileURL(resolve(policy)).href);
const spill = join(directory, "w", "spill");
const spillBytes = readdirSync(spill, { withFileTypes: true })
  .filter(entry => entry.isFile() && /^[0-9a-f]{64}$/u.test(entry.name))
  .reduce((bytes, entry) => bytes + statSync(join(spill, entry.name)).size, 0);
const space = (path: string) => {
  const volume = statfsSync(path);
  return { availableBytes: volume.bavail * volume.bsize, totalBytes: volume.blocks * volume.bsize, spillBytes };
};
const before = space(directory);
const host = space(process.cwd());
const boundBytes = Math.min(spillBoundBytesV1(before), spillBoundBytesV1(host));
const report = pruneSpillObjectsV1(directory, { boundBytes });
console.log(JSON.stringify({ before, host, after: space(directory).availableBytes, report }));
