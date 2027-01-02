/** 🧹️ Reclaims one superseded private Raster source cut through the checkout collector. */
import { readdir, statfs } from "node:fs/promises";
import { basename, dirname, join, relative, resolve } from "node:path";
import { pruneCheckoutSnapshotsV1 } from "../../../../../../../../🧰️framework/🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🟦️.ts";

const [oldRoot, nativeRoot, frontendRoot] = process.argv.slice(2);
if (!oldRoot || !nativeRoot || !frontendRoot) throw Error("Three exact private Raster source roots required");
const privateBase = dirname(oldRoot);
const old = basename(oldRoot);
const named = [nativeRoot, frontendRoot].map(root => {
  if (dirname(root) !== privateBase || !/^[a-f0-9]{12}$/u.test(basename(root))) throw Error("Raster source roots must share one private store");
  return basename(root);
});
const lane = process.env.SEMIO_LAND_CACHE;
if (!lane || !/^[a-f0-9]{12}$/u.test(old) || named.includes(old) || relative(resolve(lane), privateBase).startsWith("..")) {
  throw Error("Refusing to collect outside the Raster source store");
}
const entries = await readdir(privateBase, { withFileTypes: true });
const ids = entries.filter(entry => entry.isDirectory() && /^[a-f0-9]{12}$/u.test(entry.name)).map(entry => entry.name);
if (!ids.includes(old) || !named.every(id => ids.includes(id))) throw Error("The superseded and retained cuts must all be present");
const hold = ids.filter(id => id !== old);
const free = async () => { const volume = await statfs(privateBase); return volume.bavail * volume.bsize; };
const request = {
  workspace: process.cwd(), state: join(import.meta.dir, "../🗑️generated/private-prune-state"),
  keep: hold, retained: hold.length, minimumFreeBytes: 0, onEvent: console.log,
};
const candidates = await pruneCheckoutSnapshotsV1({ ...request, dryRun: true });
if (candidates.length !== 1 || candidates[0] !== old) throw Error("The checkout collector must select only the superseded Raster cut");
const before = await free();
const removed = await pruneCheckoutSnapshotsV1(request);
if (removed.length !== 1 || removed[0] !== old) throw Error("The superseded Raster cut could not be retired");
console.log(JSON.stringify({ retired: old, retained: named, receivedFreeBytes: (await free()) - before }));
