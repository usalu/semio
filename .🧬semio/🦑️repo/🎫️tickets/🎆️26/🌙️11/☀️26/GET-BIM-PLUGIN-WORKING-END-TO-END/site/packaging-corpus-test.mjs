import assert from "node:assert/strict";
import { readdir } from "node:fs/promises";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { assertPackagePaths, packagedPaths, selectedFiles } from "./packaging.mjs";

const [source, checkout] = process.argv.slice(2); assert.ok(source && checkout);
const root = resolve(source), files = [];
async function walk(prefix = "") {
  for (const entry of await readdir(join(root, prefix), { withFileTypes: true })) {
    const path = prefix ? prefix + "/" + entry.name : entry.name;
    if (entry.isDirectory()) await walk(path); else if (entry.isFile()) files.push(path); else throw new Error("Unexpected source entry " + path);
  }
}
await walk(); const selected = selectedFiles(files), logical = packagedPaths(selected), candidate = resolve(dirname(fileURLToPath(import.meta.url)), "..", "🗑️generated", "p"), destination = resolve(checkout);
assertPackagePaths(selected, root, 256);
for (const prefix of [destination, destination + ".publishing/new", destination + ".publishing/old"]) { assertPackagePaths(logical, prefix, 256); assertPackagePaths(logical.map(path => path.normalize("NFD")), prefix.normalize("NFD"), 256); }
const maximum = (prefix, values) => Math.max(...values.map(path => join(prefix, path).length));
const objectPaths = [join(candidate, "manifest.json"), join(candidate, "objects", "0".repeat(64)), join(candidate, ".semio-site.json")];
assert.ok(objectPaths.every(path => path.length <= 256 && path.normalize("NFD").length <= 256));
const oldLogical = maximum(candidate, logical), over = logical.filter(path => join(candidate, path).length > 256);
assert.ok(over.length > 0, "Historical corpus should exercise compact layout");
assert.ok(logical.some(path => path.endsWith("/🖼️images/🧊️pattern-sphere.glb")));
console.log(JSON.stringify({ rawFiles: selected.length, plannedPaths: logical.length, rawMax: maximum(root, selected), logicalMax: oldLogical, logicalOverLimit: over.length, objectMax: Math.max(...objectPaths.map(path => path.length)), pagesMax: maximum(destination, logical), journalMax: maximum(destination + ".publishing/new", logical) }));
console.log("PASS: real historical corpus fits flat objects and Pages journal; logical ticket paths exceed limit");
