import {readFileSync, readdirSync} from "node:fs";
import {readFile} from "node:fs/promises";
import {dirname, join, relative, resolve} from "node:path";
import {readRustSourceClosureV1} from "../../../../../../../🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts";

const root = "/Users/ueli/Documents/semio";
const cap = 200 * 1024 * 1024;
const check = () => { if (process.memoryUsage().rss > cap) throw Error("Scout stopped at 200 MiB RSS guard"); };
const packages = new Map<string, {manifest: string; data: any}>();
let manifests = 0, invalid = 0, duplicates = 0;
function walk(dir: string) {
  check();
  for (const e of readdirSync(dir, {withFileTypes: true})) {
    if (e.name.startsWith(".") || ["node_modules", "target", "🗑️generated", "🤖️generated"].includes(e.name)) continue;
    const file = join(dir, e.name);
    if (e.isDirectory()) walk(file);
    else if (e.name === "Cargo.toml") {
      manifests++;
      try { const data = Bun.TOML.parse(readFileSync(file, "utf8")) as any; if (data.package?.name) { if (packages.has(data.package.name)) duplicates++; else packages.set(data.package.name, {manifest:file,data}); } } catch { invalid++; }
    }
  }
}
for (const dir of ["🧰️framework", "✏️s", "🌎️hub"]) walk(join(root, dir));
const queue = ["semio-hub-bim-component"], seen = new Set<string>();
const cfg = ["target_os=wasi", "target_arch=wasm32", "target_family=wasm", "target_pointer_width=32", "target_endian=little", "target_env=p2"];
let entries = 0, missing = 0;
while (queue.length) {
  check();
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
  const sources = [row.data.lib?.path, ...(row.data.bin ?? []).map((bin: any) => bin.path)].filter(Boolean);
  for (const entry of sources) {
    entries++;
    try {
      await readRustSourceClosureV1([resolve(dir, entry)], root, cfg, async file => {check(); try{return await readFile(file);} catch (e: any) {if (e.code === "ENOENT" || e.code === "ENOTDIR") return null; throw e;}}, {manifestDirectory: dir, generated: () => {}});
    } catch (e) {
      if (String(e).includes("200 MiB RSS guard")) throw e;
      missing++;
      console.log(JSON.stringify({package:name, manifest:relative(root,row.manifest), entry, error:String(e)}));
    }
  }
}
console.log(JSON.stringify({manifests, invalid, duplicates, visitedNames:seen.size, entries, findings:missing, rss:process.memoryUsage().rss, cfg}));
