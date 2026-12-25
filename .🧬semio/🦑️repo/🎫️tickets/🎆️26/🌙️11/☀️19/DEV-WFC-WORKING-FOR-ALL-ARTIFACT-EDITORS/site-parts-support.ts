// Writes the browser support of a products store from the current sources: the shard worker (which unpacks the packed cores)
// and the preview2 shim. Run: node <this file> <checkout> <products root> <prototype|release>
import { mkdir, readdir, rm, writeFile } from "node:fs/promises";
import { join, relative, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [checkout, products, mode] = process.argv.slice(2).map((value, index) => (index < 2 ? resolve(value) : value));
const load = (path: string) => import(pathToFileURL(join(checkout!, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin", path)).href);
const { shardWorkerSource } = await load("🌐️browser-bundle/🏗️materialization/🧵️shard-worker-source/🟦️.ts");
const { ensurePreview2ShimVendorAt } = await load("🌐️browser-bundle/🏗️materialization/🩹️preview2-shim-patches/🟦️.ts");
const { SHARD_WORKER_FILE } = await load("🌐️browser-bundle/🏗️materialization/🧾️contract/🟦️.ts");
const { PREVIEW2_VENDOR_RELATIVE } = await load("🌐️browser-bundle/🕸️imports/🟦️.ts");
const { MODULE_SHARD_DIRECTORY } = await load("📇️registry/📦️deployment/🟦️.ts");

const modules = join(products!, "browser", mode!, "modules");
const walk = async (folder: string): Promise<string[]> =>
  (await Promise.all((await readdir(folder, { withFileTypes: true })).map(async (entry) => (entry.isDirectory() ? walk(join(folder, entry.name)) : [join(folder, entry.name)])))).flat();
const publish = async (directory: string, owner: string, fill: (folder: string) => void | Promise<void>): Promise<void> => {
  const folder = join(modules, directory);
  await rm(folder, { recursive: true, force: true });
  await mkdir(folder, { recursive: true });
  await fill(folder);
  const files = (await walk(folder)).map((path) => relative(folder, path).replaceAll("\\", "/")).filter((path) => path !== ".semio-artifact.json").sort();
  await writeFile(join(folder, ".semio-artifact.json"), JSON.stringify({ version: 1, owner, files }));
};
await publish(MODULE_SHARD_DIRECTORY, "browser-support:shard", (folder) => writeFile(join(folder, SHARD_WORKER_FILE), shardWorkerSource()));
await publish(PREVIEW2_VENDOR_RELATIVE, "browser-support:preview2", (folder) => ensurePreview2ShimVendorAt(folder, checkout!));
console.log("support: shard worker and preview2 shim written");
