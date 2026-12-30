/** 🧭️ Checks whether route-only domain code still forces the drawing pipeline into the startup entry. */
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const [baseline, candidate, scope] = process.argv.slice(2);

async function startup(file) {
  const chunks = JSON.parse(await readFile(file, "utf8"));
  const index = new Map(chunks.map(chunk => [chunk.file, chunk]));
  const entries = chunks.filter(chunk => chunk.entry && chunk.facade?.endsWith("/🌐️.html"));
  assert.equal(entries.length, 1, "Expected one site entry");
  const initial = new Set();
  const pending = entries.map(chunk => chunk.file);
  while (pending.length > 0) {
    const name = pending.pop();
    if (initial.has(name)) continue;
    const chunk = index.get(name);
    assert(chunk, `Missing chunk ${name}`);
    initial.add(name);
    pending.push(...chunk.imports);
  }
  const start = [...initial].map(name => index.get(name));
  return {
    bytes: start.reduce((total, chunk) => total + chunk.bytes, 0),
    modules: start.flatMap(chunk => chunk.modules).filter(module => module.rendered > 0),
    rendered: chunks.flatMap(chunk => chunk.modules).filter(module => module.rendered > 0),
  };
}

const [before, after] = await Promise.all([startup(baseline), startup(candidate)]);
const deferred = ["/🧮️pipeline/🟦️.ts", "/🔭️viewpoints/🟦️.ts"];
if (scope === "catalog" || scope === "bootstrap") deferred.push("/🧍️staffage/🔨️modules/🗂️catalog/🟦️.ts");
for (const suffix of deferred) {
  assert(before.modules.some(module => module.id.endsWith(suffix)), `Baseline does not start with ${suffix}`);
  assert(!after.modules.some(module => module.id.endsWith(suffix)), `Candidate still starts with ${suffix}`);
  assert(after.rendered.some(module => module.id.endsWith(suffix)), `Candidate omitted the deferred runtime ${suffix}`);
}
if (scope === "bootstrap") {
  const isManifest = module => module.id.startsWith("\0staffage-document:") && module.id.endsWith("/🗂️catalog/🔣️.json.mjs");
  const isAssetIndex = module => module.id.endsWith("/📚️catalog/📦️documents/🟦️.ts");
  for (const [label, matches] of [["full manifest", isManifest], ["asset index", isAssetIndex]]) {
    assert(!after.modules.some(matches), `The ${label} is in the startup closure`);
    assert(after.rendered.some(matches), `The release is missing the deferred ${label}`);
  }
}
assert(after.bytes < before.bytes, "Static entry must shrink");
console.log(JSON.stringify({ baselineBytes: before.bytes, candidateBytes: after.bytes, deferred }));
