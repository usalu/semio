import { existsSync } from "node:fs";
import { resolve } from "node:path";
import { pathToFileURL } from "node:url";

const workspace = process.cwd();
const root = resolve(workspace, ".cache/b/r/m/u");
const laneModule = resolve(workspace, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/🧩️image/🟦️.ts");
const shardModule = resolve(workspace, "🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🧩️shard/🟦️.ts");
const { laneImagePortsV1, retireIdleLaneImagesV1 } = await import(pathToFileURL(laneModule).href);
const { nativeImageShardFoldV1, nativeImageShardLayoutV1, readNativeImageShardLedgerV1 } = await import(pathToFileURL(shardModule).href);
const signal = AbortSignal.timeout(90_000);
const ports = await laneImagePortsV1(root, signal);
if (!ports) throw Error("No owned Rust shard store at the canonical workspace path");
const freeBefore = ports.hostFreeBytes();
const records = [...nativeImageShardFoldV1(readNativeImageShardLedgerV1(ports.directory)).values()];
for (const record of records) {
  const layout = nativeImageShardLayoutV1(ports.directory, record);
  console.log(JSON.stringify({ id: record.id, lanePresent: existsSync(layout.mountPoint), physicalHolders: await ports.holders?.(layout) }));
}
const retired = process.argv.includes("--apply") ? await retireIdleLaneImagesV1(root, ports, Date.now()) : [];
console.log(JSON.stringify({ store: ports.directory, freeBefore, freeAfter: ports.hostFreeBytes(), retired }));
