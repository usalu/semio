// Puts the engine packages a wfc site loads into a products store without the graph service: from a built engine wasm
// (bindings by wasm-bindgen, shrunk by wasm-opt when given), else a copy of the prototype package, which it says.
// Run: node <this file> <checkout> <products root> <prototype|release>
// Environment: SITE_SURFACE_WASM, SITE_GRAPH_WASM, SITE_WASM_BINDGEN, SITE_WASM_OPT
import { spawnSync } from "node:child_process";
import { cp, mkdir, readdir, readFile, rm, stat, writeFile } from "node:fs/promises";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";

const [checkout, products, mode] = process.argv.slice(2).map((value, index) => (index < 2 ? resolve(value) : value));
const load = (path: string) => import(pathToFileURL(join(checkout!, "🧰️framework", path)).href);
const { repositoryWasmPackageRequestV1 } = await load("🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/📦️artifacts/🕸️wasm/📋️contract/🟦️.ts");
const catalog = JSON.parse(await readFile(join(checkout!, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/📇️catalog.json"), "utf8"));
const run = (command: string, args: string[]): void => {
  if (spawnSync(command, args, { stdio: "inherit" }).status !== 0) throw new Error(`${command} failed`);
};

for (const [id, variable] of [["surface", "SITE_SURFACE_WASM"], ["graph", "SITE_GRAPH_WASM"]] as const) {
  const engine = catalog.packages.find((row: { id: string }) => row.id === id);
  const request = (selected: string) => repositoryWasmPackageRequestV1(products, { version: 1, mode: selected, sourceOwner: engine.sourceOwner });
  const target = request(mode!).path, prototype = request("prototype").path, wasm = process.env[variable];
  if (!wasm) {
    if (target !== prototype) {
      await rm(target, { recursive: true, force: true });
      await cp(prototype, target, { recursive: true });
    }
    console.log(`engine ${id}: PROTOTYPE package (${variable} not set), ${((await stat(join(target, `${engine.wasmBaseName}_bg.wasm`))).size / 1e6).toFixed(1)} MB`);
    continue;
  }
  const manifest = JSON.parse(await readFile(join(prototype, "package.json"), "utf8"));
  await rm(target, { recursive: true, force: true });
  await mkdir(target, { recursive: true });
  run(process.env.SITE_WASM_BINDGEN ?? "wasm-bindgen", [resolve(wasm), "--out-dir", target, "--typescript", "--target", "web", "--out-name", engine.wasmBaseName]);
  const binary = join(target, `${engine.wasmBaseName}_bg.wasm`);
  if (process.env.SITE_WASM_OPT) run(process.env.SITE_WASM_OPT, ["-Oz", "--all-features", binary, "-o", binary]);
  await writeFile(join(target, "package.json"), JSON.stringify({ ...manifest, semioWasmOwner: { ...manifest.semioWasmOwner, mode } }, null, 2) + "\n");
  await writeFile(join(target, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: request.call(null, mode!).owner, files: (await readdir(target)).filter((name) => name !== ".semio-artifact.json").sort() }));
  console.log(`engine ${id}: ${((await stat(binary)).size / 1e6).toFixed(1)} MB from ${wasm}`);
}
