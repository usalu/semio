import {readFileSync, readdirSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {dirname, join, resolve} from "node:path";
import {readRustSourceClosureV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = "/Users/ueli/.l/3f08/c/e577aed28ddf";
const manifests: string[] = [];
function walk(dir: string) {
  for (const e of readdirSync(dir, {withFileTypes: true})) {
    if (e.name.startsWith(".") || ["node_modules", "target"].includes(e.name)) continue;
    const path = join(dir, e.name);
    if (e.isDirectory()) walk(path);
    else if (e.name === "Cargo.toml") manifests.push(path);
  }
}
for (const dir of ["🧰️framework", "✏️s", "🌎️hub"]) walk(join(root, dir));
const packages = new Map<string, {manifest: string; data: any}>();
for (const manifest of manifests) {
  try { const data = Bun.TOML.parse(readFileSync(manifest, "utf8")) as any; if (data.package?.name) packages.set(data.package.name, {manifest, data}); } catch {}
}
const wasm = process.argv[2] === "wasm", queue = [wasm ? "semio-hub-bim-component" : "semio-plugin-describe"], seen = new Set<string>();
const cfg = wasm ? ["target_os=wasi", "target_arch=wasm32", "target_family=wasm", "target_pointer_width=32", "target_endian=little", "target_env=p2"] : ["unix", "target_os=macos", "target_arch=aarch64", "target_family=unix", "target_pointer_width=64", "target_endian=little"];
while (queue.length) {
  const name = queue.shift()!;
  if (seen.has(name)) continue;
  seen.add(name);
  const row = packages.get(name);
  if (!row) continue;
  const dir = dirname(row.manifest), deps = {...row.data.dependencies, ...row.data["build-dependencies"]};
  for (const [key, value] of Object.entries(deps) as [string, any][]) {
    if (value?.optional) continue;
    const dependency = typeof value === "object" && value.package ? value.package : key;
    if (packages.has(dependency)) queue.push(dependency);
  }
  const entries = [row.data.lib?.path, ...(row.data.bin ?? []).map((bin: any) => bin.path)].filter(Boolean);
  for (const entry of entries) {
    try {
      await readRustSourceClosureV1([resolve(dir, entry)], root, cfg, async path => {try {return await readFile(path);} catch (e: any) {if (e.code === "ENOENT" || e.code === "ENOTDIR") return null; throw e;}}, {manifestDirectory: dir, generated: () => {}});
    } catch (e) { console.log(name, entry, String(e)); }
  }
}
console.log(`Scanned ${seen.size} local dependency names; optional, target-specific and feature-selected dependencies were not included.`);
