import assert from "node:assert/strict";
import { dirname, resolve } from "node:path";
const root = process.cwd();
const [graphPath, overlayPath] = process.argv.slice(2);
const overlay = new Map(Object.entries(await Bun.file(overlayPath).json()));
const { graph: { units } } = await Bun.file(graphPath).json();
const { readRustSourceClosureV1 } = await import(resolve("🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/📥️source/🟦️.ts"));
const utf8 = new TextEncoder();
const read = async path => {
  const virtual = overlay.get(resolve(path));
  if (virtual !== undefined) return utf8.encode(virtual);
  const local = Bun.file(path);
  return await local.exists() ? await local.bytes() : null;
};
const cfg = Bun.spawnSync(["rustc", "--print", "cfg", "--target", "wasm32-wasip2"]);
assert.equal(cfg.exitCode, 0, cfg.stderr.toString());
const rows = [];
const seen = new Set();
for (const unit of units) {
  if (unit.kind !== "library" || unit.provenance.kind !== "workspace" || seen.has(unit.entry)) continue;
  seen.add(unit.entry);
  const sources = await readRustSourceClosureV1([unit.entry], root, [...cfg.stdout.toString().trim().split("\n"), ...unit.features.map(feature => "feature=" + JSON.stringify(feature))], read, { manifestDirectory: dirname(unit.manifest), generated: () => undefined });
  if (!sources.some(source => overlay.has(resolve(source.path)))) continue;
  const bytes = sources.reduce((total, entry) => total + entry.bytes, 0);
  const lines = sources.reduce((total, entry) => total + entry.activeLines, 0);
  rows.push({ name: unit.name, files: sources.length, bytes, lines });
}
rows.sort((a, b) => b.bytes - a.bytes);
console.log(JSON.stringify(rows, null, 2));
process.exitCode = Number(rows.some(row => row.files > 32 || row.bytes > 262144 || row.lines > 4000));
