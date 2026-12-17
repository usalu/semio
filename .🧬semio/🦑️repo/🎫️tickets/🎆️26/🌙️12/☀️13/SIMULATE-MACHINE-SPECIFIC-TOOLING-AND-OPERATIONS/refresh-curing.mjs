import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync, writeFileSync } from "node:fs";
import { createRequire } from "node:module";

const require = createRequire(import.meta.url);
const diff = require("diff");
const here = new URL("./", import.meta.url);
const names = ["wet-cure-combined.patch", "wet-cure-kind-tests.patch", "wet-cure-duration.patch", "wet-cure-inspection-status.patch", "wet-cure-capability-laws.patch", "wet-cure-cache.patch", "wet-cure-aligned-coverage.patch", "wet-cure-coverage-helper.patch"];
const originals = new Map();
const updated = new Map();
for (const name of names) {
  for (const section of diff.parsePatch(readFileSync(new URL(name, here), "utf8"))) {
    const path = section.oldFileName.slice(2);
    if (!originals.has(path)) originals.set(path, readFileSync(path, "utf8"));
    let current = updated.get(path) ?? originals.get(path);
    let next = diff.applyPatch(current, section);
    if (next === false && name === "wet-cure-combined.patch" && path.includes("command-surface")) {
      const marker = "#[test]\nfn retained_route_dispositions_are_exact_and_exhaustive()";
      const inserted = section.hunks[0].lines.filter((line) => line.startsWith("+")).map((line) => line.slice(1)).join("\n") + "\n";
      assert.equal(current.split(marker).length, 2);
      current = current.replace(marker, inserted + marker);
      const old = 'SetStock { kind: "cylinder".into() }';
      assert.equal(current.split(old).length, 2);
      next = current.replace(old, 'SetStock { kind: "cylinder".into(), material: None }');
    }
    assert.notEqual(next, false, `${name}: ${path}`);
    updated.set(path, next);
  }
}
let patch = "";
for (const [path, original] of originals) {
  const next = updated.get(path);
  if (next !== original) patch += diff.createTwoFilesPatch(`a/${path}`, `b/${path}`, original, next, "", "");
}
const sha256 = (s) => createHash("sha256").update(s).digest("hex");
const anchors = { patchSha256: sha256(patch), sources: [...originals].filter(([path, value]) => updated.get(path) !== value).map(([path, value]) => ({ path, sha256: sha256(value) })) };
writeFileSync(new URL("wet-cure-combined.patch", here), patch);
writeFileSync(new URL("wet-cure-combined-anchors.json", here), JSON.stringify(anchors, null, 2) + "\n");
console.log(`Refreshed ${anchors.sources.length} source anchors`);
