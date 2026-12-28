import { readFileSync, statSync } from "node:fs";
import { resolve, relative, join, isAbsolute, sep } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";
import * as toml from "@iarna/toml";

const [graphPath, sourcePath] = process.argv.slice(2);
const { units } = JSON.parse(readFileSync(graphPath, "utf8"));
const graphRoot = "/Users/ueli/.l/3f08/c/ae223e214c5f";
const source = resolve(sourcePath);
const { createRustSourceAnalysisV1, readRustSourceClosureV1 } = await import(pathToFileURL(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts")).href);
const analysis = createRustSourceAnalysisV1();
const inside = (path: string) => { const local = relative(source, path); return local !== ".." && !local.startsWith(".." + sep) && !isAbsolute(local); };
const read = async (path: string) => { try { return inside(path) && statSync(path).isFile() ? readFileSync(path) : null; } catch { return null; } };
const findings: unknown[] = [];
const failures: unknown[] = [];
let examined = 0;
for (const unit of units) {
  if (!unit.target.name.startsWith("semio_s_artifact_block_") || unit.mode !== "build" || !unit.target.kind.includes("lib")) continue;
  if (!unit.pkg_id.startsWith("path+file:") || !unit.target.src_path.startsWith(graphRoot + "/")) continue;
  const entry = relative(graphRoot, resolve(unit.target.src_path));
  const manifest = relative(graphRoot, fileURLToPath(unit.pkg_id.slice(5).split("#", 1)[0]));
  const cfg = ["target_endian=little", "target_vendor=unknown", "target_os=wasi", "target_family=wasm", "target_arch=wasm32", "target_env=p2", "target_pointer_width=32", "panic=" + (unit.profile.panic ?? "unwind"), ...[8, 16, 32, 64, "ptr"].map(size => "target_has_atomic=" + size), ...unit.features.map((feature: string) => "feature=" + feature)];
  const allowed = new Set(unit.dependencies.map((d: { extern_crate_name: string }) => d.extern_crate_name));
  try {
    const manifestData = toml.parse(readFileSync(join(source, manifest, "Cargo.toml"), "utf8")) as any;
    for (const [name, spec] of Object.entries(manifestData.dependencies ?? {}) as [string, any][]) if (!spec.optional) allowed.add(name.replaceAll("-", "_"));
    const closure = await readRustSourceClosureV1([entry], source, cfg, read, { manifestDirectory: join(source, manifest), generated: () => undefined, compilerGenerated: () => undefined }, analysis, false);
    examined++;
    const files = closure.filter((file: { path: string }) => file.path.endsWith(".rs") && !file.path.includes("🧪️tests"));
    const texts = files.map((file: { path: string }) => ({ path: file.path, text: readFileSync(join(source, file.path), "utf8") }));
    const locals = new Set<string>();
    for (const { text } of texts) for (const m of text.matchAll(/\b(?:mod|as|struct|enum|trait|type)\s+(semio_[a-zA-Z0-9_]+)/g)) locals.add(m[1]);
    for (const { path, text } of texts) {
      const clean = text.replace(/\/\*[\s\S]*?\*\//g, m => m.replace(/[^\n]/g, " ")).replace(/\/\/[^\n]*/g, "").replace(/"(?:\\.|[^"\\])*"/g, '""');
      const lines = clean.split("\n");
      for (let i = 0; i < lines.length; i++) {
        if (/^\s*#\[cfg\(test\)\]/.test(lines[i]) || /\b(?:mod|use)\s+tests\b/.test(lines[i])) continue;
        for (const m of lines[i].matchAll(/(?<![:\w])(semio_[a-zA-Z0-9_]+)\s*::/g)) if (!allowed.has(m[1]) && !locals.has(m[1])) findings.push({ owner: unit.target.name, path, line: i + 1, name: m[1] });
      }
    }
  } catch (error) { failures.push({ owner: unit.target.name, error: String(error) }); }
}
console.log(JSON.stringify({ source, examined, failures, candidates: findings }, null, 2));
