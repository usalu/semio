/** 🕸️ Binds, optimizes and publishes the browser engines the site links (surface and node graph) from their linked wasm. Usage (cwd: frozen copy, environment of env.sh): bun engines.ts <folder with the wasm32-unknown-unknown artifacts> <wasm-bindgen> */
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { join } from "node:path";
const root = process.cwd(), [, , artifacts, bindgen] = process.argv as string[];
const { frameworkOsEngineDeliveriesV1 } = await import(join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🏗️builder/🌐️vite/📥️artifacts/🕸️engines/🟦️.ts"));
const { repositoryCachePartitionRootDataV1 } = await import(join(root, "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/📦️packages/🟦️typescript/💾️storage/🟦️.ts"));
const run = (command: string, args: string[]) => { if (spawnSync(command, args, { stdio: "inherit" }).status !== 0) throw Error(`${command} failed`); };
for (const row of frameworkOsEngineDeliveriesV1(repositoryCachePartitionRootDataV1(root, "products"), { version: 1, mode: "release", facet: "renderer" })) {
  if (row.id !== "surface" && row.id !== "graph") continue;
  const manifest = join(root, row.sourceOwner, "../../🧩️component/📦️packages/🦀️rust/Cargo.toml"), crate = (Bun.TOML.parse(readFileSync(manifest, "utf8")) as { package: { name: string } }).package.name.replaceAll("-", "_");
  if (!existsSync(join(artifacts!, `${crate}.wasm`))) { console.log(row.id, "not built, kept"); continue; }
  const base = row.files[1].slice(0, -3), folder = row.root;
  rmSync(folder, { recursive: true, force: true });
  mkdirSync(folder, { recursive: true });
  run(bindgen!, [join(artifacts!, `${crate}.wasm`), "--out-dir", folder, "--typescript", "--target", "web", "--out-name", base]);
  const wasm = join(folder, `${base}_bg.wasm`), before = statSync(wasm).size;
  run(process.env.SEMIO_WASM_OPT_BIN!, [wasm, "-Oz", "--strip-debug", "--strip-producers", "--enable-bulk-memory", "--enable-bulk-memory-opt", "--enable-call-indirect-overlong", "--enable-extended-const", "--enable-multivalue", "--enable-mutable-globals", "--enable-nontrapping-float-to-int", "--enable-reference-types", "--enable-sign-ext", "-o", `${wasm}.opt`]);
  renameSync(`${wasm}.opt`, wasm);
  writeFileSync(join(folder, ".semio-artifact.json"), JSON.stringify({ version: 1, owner: row.request.owner, files: readdirSync(folder).filter((name) => !name.startsWith(".")).sort() }));
  console.log(row.id, (before / 1e6).toFixed(1), "to", (statSync(wasm).size / 1e6).toFixed(1), "MB", folder);
}
