import { join, resolve } from "node:path";
import { laneImageLockV1, reclaimLeakedLaneImagesV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts";
import { repositoryCacheBudgetV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🟦️.ts";
import { createNativeImageShardDarwinLifecycleV1, NATIVE_IMAGE_SHARD_V1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts";
import { createNativeImageDetachPortV1, createNativeImageExecRunnerV1 } from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🔁️detach/🟦️.ts";

const apply = process.argv[2] === "apply", allowed = ["p75107", "pefb5f"], root = resolve(".cache/b/r/m/u");
// The rust partition has no home image any more, so laneImagePortsV1 answers nothing: the same ports over its plain directory.
const directory = resolve(".cache/b/r"), run = createNativeImageExecRunnerV1({ maxBuffer: 8 * 1048576, timeout: NATIVE_IMAGE_SHARD_V1.commandMilliseconds });
const ports = { directory, rule: repositoryCacheBudgetV1(resolve(".")).partitions.rust.imageShards, platform: process.platform, now: Date.now, lifecycle: createNativeImageShardDarwinLifecycleV1({ run }), lock: laneImageLockV1(root), hostFreeBytes: () => 0,
  holders: async (layout: any) => (await createNativeImageDetachPortV1({ cwd: directory, run, sleep: async () => {} }).holders(layout.mountPoint)).length } as any;
console.log("ports", JSON.stringify({ directory: ports.directory, enabled: ports.rule.enabled, holders: ports.holders !== undefined }));
const candidates: string[] = [], holders: Record<string, number> = {};
const listing = { ...ports, holders: async (shard: any) => { const count = ports.holders ? await ports.holders(shard) : 0; holders[shard.id] = count; return count; }, lifecycle: { ...ports.lifecycle, retire: async (shard: any) => { candidates.push(shard.id); throw new Error("listing only"); } } };
await reclaimLeakedLaneImagesV1(root, listing, Date.now());
console.log("would retire", JSON.stringify(candidates), "holders", JSON.stringify(holders));
if (apply) {
  if (candidates.length === 0 || candidates.some(id => !allowed.includes(id))) throw new Error("Refused: the candidates are not within " + allowed.join(", "));
  const guarded = { ...ports, lifecycle: { ...ports.lifecycle, retire: async (shard: any) => { const id = shard.id; if (!allowed.includes(id)) throw new Error("not allowed: " + id); try { await ports.lifecycle.retire(shard); } catch (error) { console.log("retire failed", id, String((error as Error).message).slice(0, 300)); throw error; } } } };
  console.log(JSON.stringify(await reclaimLeakedLaneImagesV1(root, guarded, Date.now())));
}
