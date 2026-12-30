/** ♻️ Compacts one idle mounted image with the repository's own reclaim cycle under its exclusive lease taken without waiting; it refuses a held image and never forces a detach. usage: bun compact-idle-image.ts <image directory> [--go] */
import { randomBytes } from "node:crypto";
import { lstatSync } from "node:fs";
import { join, resolve } from "node:path";
const root = "/Users/ueli/Documents/semio", process_ = join(root, "🧰️framework/🔨️modules/🏃️process"), native = join(process_, "📦️artifacts/🏗️native-build/💾️storage/🍎️image");
const { createNativeImageDarwinReclaimPortV1, reclaimNativeImageV1 } = await import(join(native, "♻️reclaim/🟦️.ts"));
const { nativeImageHolderCountV1, createNativeImageExecRunnerV1 } = await import(join(native, "🔁️detach/🟦️.ts"));
const { acquireResourceLease } = await import(join(process_, "📦️packages/🟦️typescript/🔒️leases/🟦️.ts"));
const { repositoryLeaseDirectoryV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts"));
const directory = resolve(process.argv[2] ?? ""), image = join(directory, "fixed.dmg"), mountPoint = join(directory, "m");
const run = createNativeImageExecRunnerV1({ maxBuffer: 1 << 26, timeout: 120000 });
const gib = () => (lstatSync(image).blocks * 512) / 2 ** 30;
const lease = await acquireResourceLease({ directory: repositoryLeaseDirectoryV1(root), resource: `native-fixed-image:${directory}`, mode: "exclusive", owner: randomBytes(12).toString("hex"), signal: AbortSignal.timeout(400000), timeoutMs: 0 });
try {
  const holders = await nativeImageHolderCountV1(run, mountPoint);
  console.log(JSON.stringify({ directory, holders, blocksGiB: gib() }));
  if (holders > 0) throw new Error("image is held");
  if (process.argv.includes("--go")) console.log(JSON.stringify(await reclaimNativeImageV1(createNativeImageDarwinReclaimPortV1({ image, cwd: directory, mountPoint, run, strictNonforced: true }), { check: () => {}, progress: (done: number, total: number) => console.log(`step ${done}/${total}`) })), JSON.stringify({ blocksGiB: gib() }));
} finally { lease.release(); }
process.exit(0);
