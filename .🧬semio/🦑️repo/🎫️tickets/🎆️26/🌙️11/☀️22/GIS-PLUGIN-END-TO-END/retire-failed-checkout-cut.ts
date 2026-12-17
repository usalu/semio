import { readFile } from "node:fs/promises";
import { statfsSync } from "node:fs";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const [owner, digest] = process.argv.slice(2);
if (!/^[a-f0-9]{64}$/.test(digest ?? "")) throw new Error("Provide the complete digest of a failed generated checkout");
const { checkoutSnapshotBaseV1, checkoutSnapshotIdV1, retireCheckoutSnapshotV1 } = await import(pathToFileURL(resolve(owner)).href);
const base = checkoutSnapshotBaseV1(workspace);
const id = checkoutSnapshotIdV1(digest);
const receipt = JSON.parse(await readFile(join(base, id, ".snapshot.json"), "utf8"));
if (receipt.digest !== digest) throw new Error("The generated checkout digest differs from the requested cut");
const freeBytes = () => {
  const sample = statfsSync(base);
  return sample.bavail * sample.bsize;
};
const before = freeBytes();
const retired = await retireCheckoutSnapshotV1({ workspace, id });
console.log(JSON.stringify({ id, retired, before, after: freeBytes() }));
