import assert from "node:assert/strict";
import { readFile, readdir } from "node:fs/promises";
import { resolve } from "node:path";

const root = process.argv[2];
assert.ok(root, "Pass the frozen source root");
const moduleRoot = resolve(root, "🧰️framework/🔨️modules");
const contractRoot = resolve(moduleRoot, "🖱️ui/🧬️contract");
const [contractPaths, projection] = await Promise.all([
  readdir(contractRoot, { recursive: true }),
  readFile(resolve(moduleRoot, "🎠️kernel/📤️return/🔤️json/🖼️ui/🦀️.rs"), "utf8"),
]);

const shapes = source => [...source.matchAll(/^pub struct (\w+)[ \t]*\{[ \t]*(?:\}|([\s\S]*?)^\})/gmu)]
  .map(([, name, body]) => [name, [...(body ?? "").matchAll(/^    pub (\w+):/gmu)].map(field => field[1])]);
const rustSources = contractPaths.filter(path => path.endsWith(".rs") && !path.includes("🧪") && !path.includes("📦"));
const contractFiles = await Promise.all(rustSources.map(path => readFile(resolve(contractRoot, path), "utf8")));
const contract = new Map(), ambiguous = new Set();
for (const source of contractFiles) for (const [type, fields] of shapes(source)) {
  if (contract.has(type)) ambiguous.add(type);
  contract.set(type, fields);
}
const borrowed = new Map(shapes(projection));
for (const type of ["CaptureDestination", "ContainerProps"]) {
  assert.ok(contract.has(type) && borrowed.has(type), "Missing " + type);
}
let checked = 0;
for (const [type, fields] of borrowed) {
  if (!contract.has(type) || ambiguous.has(type)) continue;
  assert.deepEqual(fields, contract.get(type), type + " borrowed JSON fields differ from the canonical UI contract");
  checked += 1;
}
console.log("Borrowed JSON matches", checked, "canonical UI structs");
