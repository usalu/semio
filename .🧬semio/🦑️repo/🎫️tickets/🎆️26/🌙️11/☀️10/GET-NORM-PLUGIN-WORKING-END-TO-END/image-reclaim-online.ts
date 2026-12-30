/** ♻️ Gives the freed blocks of one mounted cache image back to the disk with the image's own online kick, under the same shared lease as the repository's reclaim, whose registered script does not load since 20 December.
 * usage: bun image-reclaim-online.ts <image directory> */
import { execFile } from "node:child_process";
import { randomBytes } from "node:crypto";
import { existsSync } from "node:fs";
import { join, resolve } from "node:path";
const root = "/Users/ueli/Documents/semio", process_ = join(root, "🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript"), storage = join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget");
const { createNativeImageKickPortV1, kickNativeImageV1 } = await import(join(process_, "📦️artifacts/🏗️native-build/💾️storage/🍎️image/👟️kick/🟦️.ts"));
const { acquireResourceLease } = await import(join(process_, "🔒️leases/🟦️.ts"));
const { repositoryLeaseDirectoryV1 } = await import(join(storage, "📥️opening/🟦️.ts"));
const directory = resolve(process.argv[2] ?? ""), image = join(directory, "fixed.dmg"), mountPoint = join(directory, "m");
if (!existsSync(image) || !existsSync(mountPoint)) throw new Error("an image directory with fixed.dmg and m is required");
const run = (program: string, args: readonly string[], signal?: AbortSignal) => new Promise<string>((done, fail) => execFile(program, [...args], { maxBuffer: 1 << 26, signal }, (error, out, err) => (error ? fail(new Error(`${program} ${args[0]}: ${err || error.message}`)) : done(out))));
const signal = AbortSignal.timeout(180000), lease = await acquireResourceLease({ directory: repositoryLeaseDirectoryV1(root), resource: `native-fixed-image:${directory}`, mode: "shared", owner: randomBytes(12).toString("hex"), signal, timeoutMs: 0 });
try {
  console.log(JSON.stringify(await kickNativeImageV1(createNativeImageKickPortV1(process.platform, { image, mountPoint, run }), { check: () => signal.throwIfAborted() })));
} finally { lease.release(); }
