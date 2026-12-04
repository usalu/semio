import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import path from "node:path";

const root = path.resolve(import.meta.dirname, "../../../../../../..");
const companions = path.join(root, "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧷️companions");
const custody = "original_media_command_custody_tests";

async function closure(name) {
  const seen = new Map();
  async function visit(file) {
    file = path.resolve(file);
    if (seen.has(file)) return;
    const data = await readFile(file);
    seen.set(file, data.length);
    if (!file.endsWith(".rs")) return;
    const source = data.toString();
    const patterns = [/#\s*\[\s*path\s*=\s*"([^"]+)"\s*\]\s*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*;/g, /include(?:_str|_bytes)?!\s*\(\s*"([^"]+)"/g];
    for (const pattern of patterns) for (const match of source.matchAll(pattern)) await visit(path.resolve(path.dirname(file), match[1]));
  }
  const base = path.join(companions, name);
  const manifest = await readFile(path.join(base, "📦️packages/🦀️rust/Cargo.toml"), "utf8");
  const lib = manifest.match(/\[lib\]\s*path\s*=\s*"([^"]+)"/)[1];
  await visit(path.resolve(base, "📦️packages/🦀️rust", lib));
  const bytes = [...seen.values()].reduce((a, b) => a + b, 0);
  assert.ok(bytes <= Number(manifest.match(/maxSourceBytes\s*=\s*(\d+)/)[1]), `${name}: ${bytes} bytes`);
  assert.ok(seen.size <= Number(manifest.match(/maxSourceFiles\s*=\s*(\d+)/)[1]), `${name}: ${seen.size} files`);
  return { bytes, files: seen.size, source: await readFile(path.join(base, "🦀️.rs"), "utf8") };
}

const retained = await closure("🍎️tests-01");
const runtime = await closure("🪙️tests-08-2");
assert.ok(!retained.source.includes(custody));
assert.equal(runtime.source.split(custody).length - 1, 1);
console.log(JSON.stringify({ retained: { bytes: retained.bytes, files: retained.files }, runtime: { bytes: runtime.bytes, files: runtime.files } }));
