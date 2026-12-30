import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative, resolve } from "node:path";
import { inflateSync } from "node:zlib";

const root = resolve(process.argv[2] ?? "../staffage.semio-tech.com");
const requirePacked = process.argv.includes("--packed");
const catalog = resolve("🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog");
const read = (file) => readFileSync(file, "utf8");
const unpack = (text) => JSON.parse(inflateSync(Buffer.from(text, "base64")).toString());
const manifest = JSON.parse(read(join(catalog, "🔣️.json")));
const folders = new Map(manifest.categories.map(({ id, folder }) => [id, folder]));
const sources = new Map(manifest.entries.map(({ category, id }) => [id, join(catalog, folders.get(category), id)]));
const pending = new Set(manifest.entries.flatMap(({ id, styles }) => styles.map((style) => `${id}/${style}`)));
const has = (id, style) => assert(pending.delete(`${id}/${style}`), `Unexpected or duplicate rendition ${id}/${style}`);
const scales = ["50", "100", "200", "500"];
const views = ["elevation", "front", "plan"];
const assets = join(root, "assets");
let total = 0;
let largest = 0;
let files = 0;
let longest = 0;
let packedStyles = 0;

function measure(folder) {
  for (const entry of readdirSync(folder, { withFileTypes: true })) {
    if (entry.name === ".git" || entry.name === ".DS_Store") continue;
    const file = join(folder, entry.name);
    if (entry.isDirectory()) {
      measure(file);
      continue;
    }
    assert(entry.isFile(), file);
    const size = statSync(file).size;
    total += size;
    largest = Math.max(largest, size);
    longest = Math.max(longest, file.length);
    files++;
    assert(!/\.staffage-(unfinished|swap)$/u.test(file), file);
  }
}

for (const name of readdirSync(assets)) {
  if (!name.startsWith("🔣") || !name.endsWith(".js")) continue;
  const file = read(join(assets, name));
  assert(!file.includes("STAFFAGE_DEFERRED:"), name);
  const body = /^(?:var|const|let)\s+([^\s=]+)\s*=\s*(.*);\s*export\s*\{\s*\1 as default\s*\};?\s*$/su.exec(file)?.[2] ?? "";
  if (body.startsWith('{"codec":"deflate-base64"') || body.startsWith("JSON.parse(")) {
    const packed = !body.startsWith("JSON.parse(");
    const json = packed ? inflateSync(Buffer.from(JSON.parse(body).data, "base64")).toString("utf8") : JSON.parse(body.slice(11, -1));
    const { rendition } = JSON.parse(json);
    if (!rendition) continue;
    const { asset, style } = rendition;
    has(asset, style);
    const source = read(join(sources.get(asset), "🎭️styles", style, "🔣️.json"));
    assert.equal(json, packed ? source : JSON.stringify(JSON.parse(source)), `Stale styled rendition ${asset}/${style}`);
    if (packed) packedStyles++;
    for (const scale of scales) {
      for (const view of views) assert(rendition.representations[scale].geometry[view].length, `${asset}/${style}/${scale}/${view}`);
      assert(rendition.volumes[scale].body.length, `${asset}/${style}/${scale}/body`);
    }
  } else if (body.startsWith('{"drawings":')) {
    const payload = JSON.parse(body);
    const { id } = unpack(payload.header);
    has(id, "realistic");
    const source = read(join(sources.get(id), "🔣️.json")).replaceAll("\r\n", "\n");
    assert.equal(payload.revision, `sha256:${createHash("sha256").update(source).digest("hex")}`, `Stale realistic asset ${id}`);
    assert.deepEqual(payload.issues, [], id);
    for (const scale of scales) {
      const drawing = unpack(payload.drawings[scale]);
      for (const view of views) assert(drawing[view].length, `${id}/${scale}/${view}`);
      assert(unpack(payload.scales[scale]).body.length, `${id}/${scale}/body`);
    }
  }
}

assert(!pending.size, `Missing ${pending.size} catalog modules, including ${[...pending].slice(0, 10).join(", ")}`);
if (requirePacked) assert.equal(packedStyles, manifest.entries.reduce((count, item) => count + item.styles.filter((style) => style !== "realistic").length, 0));
measure(root);
assert(total < 1_000_000_000, `Published files total ${total} bytes`);
assert(longest <= 256, `Longest path contains ${longest} characters`);
console.log({ directory: relative(process.cwd(), root), assets: sources.size, renditions: manifest.entries.reduce((count, item) => count + item.styles.length, 0), packedStyles, files, total, largest, longest });
