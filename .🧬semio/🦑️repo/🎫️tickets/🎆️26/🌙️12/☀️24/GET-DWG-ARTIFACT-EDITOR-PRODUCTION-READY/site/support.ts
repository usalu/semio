/** 🧰️ Publishes what every module of the site shares, from the copy's own sources: the preview2 browser shims and the shard worker. `repo <this file> <copy>` */
import { mkdirSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";

const copy = resolve(process.argv[2]!), plugin = `${copy}/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin`, materialization = `${plugin}/🌐️browser-bundle/🏗️materialization`;
const { ensurePreview2ShimVendorAt } = await import(`${materialization}/🩹️preview2-shim-patches/🟦️.ts`);
const { shardWorkerSource } = await import(`${materialization}/🧵️shard-worker-source/🟦️.ts`);
const { SHARD_WORKER_FILE } = await import(`${materialization}/🧾️contract/🟦️.ts`);
const { PREVIEW2_VENDOR_RELATIVE } = await import(`${plugin}/🌐️browser-bundle/🕸️imports/🟦️.ts`);
const { MODULE_SHARD_DIRECTORY } = await import(`${plugin}/📇️registry/📦️deployment/🟦️.ts`);
const modules = join(copy, ".cache/b/p/m/browser/release/modules");

function publish(relative: string, owner: string, write: (directory: string) => void): void {
  const directory = join(modules, relative);
  mkdirSync(directory, { recursive: true });
  write(directory);
  const files = readdirSync(directory).filter((name) => name !== ".semio-artifact.json").sort();
  writeFileSync(join(directory, ".semio-artifact.json"), JSON.stringify({ version: 1, owner, files }) + "\n");
  console.log(`${relative}: ${files.length} files`);
}

publish(PREVIEW2_VENDOR_RELATIVE, "browser-support:preview2", (directory) => ensurePreview2ShimVendorAt(directory, copy));
publish(MODULE_SHARD_DIRECTORY, "browser-support:shard", (directory) => writeFileSync(join(directory, SHARD_WORKER_FILE), shardWorkerSource()));
