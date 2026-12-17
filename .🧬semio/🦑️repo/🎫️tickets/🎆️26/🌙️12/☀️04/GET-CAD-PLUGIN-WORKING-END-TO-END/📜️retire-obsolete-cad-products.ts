import { lstatSync, readdirSync, realpathSync, statfsSync } from "node:fs";
import { rm } from "node:fs/promises";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

const workspace = fileURLToPath(new URL("../../../../../../../", import.meta.url)).replace(/\/$/u, "");
const base = "../../../../../../../🧰️framework/";
const processBase = `${base}🔨️modules/🏃️process/`;
const budgetBase = `${base}🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/`;
const load = (path: string) => import(new URL(path, import.meta.url).href);
const { repositoryCacheBudgetV1 } = await load(`${budgetBase}🟦️.ts`);
const { repositoryLeaseDirectoryV1 } = await load(`${budgetBase}📥️opening/🟦️.ts`);
const { acquireResourceLease } = await load(`${processBase}🔒️leases/🟦️.ts`);
const { checkoutSnapshotBaseV1, checkoutSnapshotBaseOfV1, checkoutSnapshotIdV1 } = await load(`${processBase}🏗️build/📸️checkout-snapshot/🟦️.ts`);
const { createNativeImageKickPortV1, kickNativeImageV1 } = await load(`${processBase}📦️artifacts/🏗️native-build/💾️storage/🍎️image/👟️kick/🟦️.ts`);
const { captureOwnedCommandV1 } = await load(`${processBase}📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts`);

const [action] = process.argv.slice(2);
if (process.platform !== "darwin" || !["check", "retire"].includes(action)) throw Error("One explicit CAD products operation on the mounted macOS image required");
const cuts = [
  "bd2cf1288883a416ac6e93c8c86d619b335e73d8175c2652fa8c6d479223fb44",
  "a548542a1ca3c106feceb9ac0a035d6c538625669d7336846ecd18b3e4193c01",
];
const { directory } = repositoryCacheBudgetV1(workspace).partitions.products;
const mount = join(directory, "m");
const image = join(directory, "fixed.dmg");
const productCuts = join(mount, "c");
const operation = new AbortController();
const cancel = () => operation.abort(Error("CAD products retirement cancelled"));
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);

const missing = (path: string): void => {
  try { lstatSync(path); } catch (error) { if ((error as NodeJS.ErrnoException).code === "ENOENT") return; throw error; }
  throw Error(`Original source cut still exists at ${path}`);
};
const physicalDirectory = (path: string, device: number): void => {
  const facts = lstatSync(path);
  if (!facts.isDirectory() || facts.dev !== device || realpathSync(path) !== path) throw Error(`Exact physical products directory required at ${path}`);
};
const freeBytes = (path: string): number => { const facts = statfsSync(path); return facts.bavail * facts.bsize; };
const rootDevice = lstatSync(mount).dev;
const assertMounted = () => {
  operation.signal.throwIfAborted();
  if (rootDevice === lstatSync(directory).dev || !lstatSync(image).isFile()) throw Error("A mounted original products image is required");
  physicalDirectory(mount, rootDevice);
  physicalDirectory(productCuts, rootDevice);
};
assertMounted();
const lease = await acquireResourceLease({ directory: repositoryLeaseDirectoryV1(workspace), resource: `native-fixed-image:${directory}`, mode: "exclusive", signal: operation.signal, timeoutMs: 0 });
try {
  const held = cuts.map(digest => {
    assertMounted();
    const snapshotId = checkoutSnapshotIdV1(digest);
    for (const source of new Set([checkoutSnapshotBaseV1(workspace), checkoutSnapshotBaseOfV1(workspace, snapshotId)])) missing(join(source, snapshotId));
    const path = join(productCuts, digest);
    physicalDirectory(path, rootDevice);
    const contents = readdirSync(path).sort();
    if (JSON.stringify(contents) !== JSON.stringify(["browser", "infinite"])) throw Error(`Expected only old CAD build outputs at ${path}`);
    for (const name of contents) physicalDirectory(join(path, name), rootDevice);
    return { digest, path };
  });
  const before = { imageFree: freeBytes(mount), hostFree: freeBytes(directory) };
  if (action === "retire") {
    for (const { digest, path } of held) {
      assertMounted();
      physicalDirectory(path, rootDevice);
      await rm(path, { recursive: true });
      console.log(JSON.stringify({ retired: digest }));
    }
    assertMounted();
    const run = (program: string, args: string[], signal?: AbortSignal) => captureOwnedCommandV1(program, args, directory, { signal: signal ?? operation.signal, output: { maximumBytes: 1048576, maximumLines: 32768 } });
    const port = createNativeImageKickPortV1(process.platform, { image, mountPoint: mount, run, cleanupRun: (program: string, args: string[], signal?: AbortSignal) => captureOwnedCommandV1(program, args, directory, { signal, output: { maximumBytes: 1048576, maximumLines: 32768 } }), signal: operation.signal });
    if (port) console.log(JSON.stringify({ unmap: await kickNativeImageV1(port, { check: assertMounted, progress: (done: number, total: number) => console.log(JSON.stringify({ unmapProgress: [done, total] })) }) }));
  }
  console.log(JSON.stringify({ action, cuts, before, after: { imageFree: freeBytes(mount), hostFree: freeBytes(directory) } }));
} finally {
  lease.release();
  process.removeListener("SIGINT", cancel);
  process.removeListener("SIGTERM", cancel);
}
