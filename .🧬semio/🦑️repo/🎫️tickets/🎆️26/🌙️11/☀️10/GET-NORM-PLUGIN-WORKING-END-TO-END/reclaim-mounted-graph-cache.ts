#!/usr/bin/env repo
import { lstatSync } from "node:fs";
import { join, resolve } from "node:path";
import { repositoryCacheBudgetV1, repositoryPartitionReclaimDueV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import { repositoryLeaseDirectoryV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🟦️.ts";
import { acquireResourceLease } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🔒️leases/🟦️.ts";
import { captureOwnedCommandV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/🎛️owned-execution/🟦️.ts";
import { nativeImageRootV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🌐️platform/🟦️.ts";
import { nativeImageReclaimMechanismV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/♻️reclaim/🟦️.ts";
import { createNativeImageKickPortV1, kickNativeImageV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️packages/🟦️typescript/📦️artifacts/🏗️native-build/💾️storage/🍎️image/👟️kick/🟦️.ts";

const root = resolve(import.meta.dirname, "../../../../../../..");
const directory = repositoryCacheBudgetV1(root).partitions.graph.directory;
const mechanism = nativeImageReclaimMechanismV1(process.platform);
if (!mechanism || process.platform === "win32") throw Error("The current platform has no online image reclaim");

const controller = new AbortController();
const cancel = () => controller.abort();
process.once("SIGINT", cancel);
process.once("SIGTERM", cancel);
const signal = AbortSignal.any([controller.signal, AbortSignal.timeout(45_000)]);
const lease = await acquireResourceLease({
  directory: repositoryLeaseDirectoryV1(root), resource: "native-fixed-image:" + directory,
  mode: "shared", timeoutMs: 0, signal
});
try {
  const image = join(directory, mechanism.imageName);
  const mountPoint = nativeImageRootV1(directory);
  const backing = lstatSync(image);
  const mount = lstatSync(mountPoint);
  if (!backing.isFile() || backing.nlink !== 1 || backing.size >= 32 * 1024 ** 3 ||
      !mount.isDirectory() || mount.dev === lstatSync(directory).dev)
    throw Error("The designated graph image must be mounted and support return of free blocks");
  if (!repositoryPartitionReclaimDueV1(root, "graph")) throw Error("The graph image is below its reclaim threshold");
  const run = (program: string, args: readonly string[], signal?: AbortSignal) =>
    captureOwnedCommandV1(program, args, directory, { signal, output: { maximumBytes: 1048576, maximumLines: 32768 } });
  const port = createNativeImageKickPortV1(process.platform, { image, mountPoint, run, cleanupRun: run, signal });
  if (!port) throw Error("The current platform has no online image reclaim");
  console.log(await kickNativeImageV1(port, { check: () => signal.throwIfAborted(), progress: (done, total) => console.log(`Graph image reclaim ${done}/${total}`) }));
} finally {
  lease.release();
  process.removeListener("SIGINT", cancel);
  process.removeListener("SIGTERM", cancel);
}
