import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { createTwoFilesPatch } from "diff";
import Parser from "web-tree-sitter";
import { readPatchStageV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import { readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";

const root = process.cwd(), policy = readLandPolicyV1(), dir = resolve(import.meta.dir, "🗑️generated");
const shading = readPatchStageV1(root, resolve(dir, "overhang"), policy);
const area = readPatchStageV1(root, resolve(dir, "area-safe"), policy);
const descriptor = JSON.parse(readFileSync(resolve(dir, "overhang/patch-stage.json"), "utf8"));
assert.equal(descriptor.patchSha256, "0d48455347893dc278b1093e2fbc97a2e6a81ed46c7f6d4054eae10a67b05b09");
const images = new Map([...shading.changeset.bytes].map(([path, bytes]) => [path, Buffer.from(bytes).toString("utf8")]));
const areaImages = new Map([...area.changeset.bytes].map(([path, bytes]) => [path, Buffer.from(bytes).toString("utf8")]));
const find = (map: Map<string, string>, suffix: string) => { const matches = [...map.keys()].filter(p => p.endsWith(suffix)); assert.equal(matches.length, 1, suffix); return matches[0]!; };
const decode = find(images, "deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any/🦀️.rs");
const areaDecode = areaImages.get(decode)!;
const helper = areaDecode.match(/fn aperture_area\(corners: &\[\[f64; 3\]\]\) -> f64 \{[\s\S]*?\n\}/u)?.[0]; assert(helper);
const change = (text: string, before: string, after: string) => { assert.equal(text.split(before).length, 2, before); return text.replace(before, after); };
let merged = images.get(decode)!;
merged = change(merged, "//#endregion 🔖️Readers", `${helper}\n//#endregion 🔖️Readers`);
merged = change(merged, "let area = crate::geometry::surface_area_m2(&corners);", "let area = aperture_area(&corners);");
images.set(decode, merged);
const unitPath = find(areaImages, "🧪️tests/🔬️unit/🦀️.rs");
let unit = areaImages.get(unitPath)!;
const duplicateIntegration = "\n#[test]\nfn imported_skewed_window_uses_aperture_area()";
assert.equal(unit.split(duplicateIntegration).length, 2);
unit = unit.slice(0, unit.indexOf(duplicateIntegration)) + "\n";
unit = change(unit, "fn aperture_area_preserves_skew_and_far_origin()", "fn shading_aperture_area_preserves_skew_and_far_origin()");
images.set(unitPath, unit);
const importRoot = find(images, "🚪️io/📥️import/🦀️.rs");
let tests = images.get(importRoot)!;
tests = change(tests, `        let mut skewed = value.clone();
        let opening = skewed.as_object_mut().unwrap().get_mut("FenestrationSurface:Detailed").unwrap().as_object_mut().unwrap().get_mut("East Window").unwrap().as_object_mut().unwrap();
        let ring = [[8.0,2.0,2.2],[8.0,1.0,0.2],[8.0,4.0,0.2],[8.0,3.0,2.2]];`, `        for (ring, expected) in [([[8.0,2.0,2.2],[8.0,1.0,0.2],[8.0,4.0,0.2],[8.0,3.0,2.2]], 4.0), ([[100_000_000.0,0.0,0.0],[100_000_001.0,0.0,0.0],[100_000_001.0,2.0,0.0],[100_000_000.0,2.0,0.0]], 2.0)] {
        let mut skewed = value.clone();
        let opening = skewed.as_object_mut().unwrap().get_mut("FenestrationSurface:Detailed").unwrap().as_object_mut().unwrap().get_mut("East Window").unwrap().as_object_mut().unwrap();`);
tests = change(tests, `        assert!((skewed.model.fenestrations.iter().find(|w| w.name == "East Window").unwrap().area_m2 - 4.0).abs() < 1e-10);`, `        assert!((skewed.model.fenestrations.iter().find(|w| w.name == "East Window").unwrap().area_m2 - expected).abs() < 1e-10);
        }`);
const block = tests.match(/        for \(ring, expected\) in \[[\s\S]*?\n        \}\n(?=        let mut resized)/u)?.[0]; assert(block);
const blockLines = block.trimEnd().split("\n");
tests = change(tests, block, blockLines.map((line, i) => i > 0 && i < blockLines.length - 1 ? `    ${line}` : line).join("\n") + "\n");
tests = change(tests, "fn bestest_fin_width_matches_energyplus_and_reimports()", "fn shading_bestest_fin_width_matches_energyplus_and_reimports()");
tests = change(tests, "fn fin_width_uses_host_oriented_rectangle()", "fn shading_fin_width_uses_host_oriented_rectangle()");
images.set(importRoot, tests);
const encoder = find(images, "🧬️encoder/🦀️.rs");
assert(images.get(encoder)!.includes("epjson.mechanical-ventilation-unsupported"));
assert(images.get(decode)!.includes("let area = aperture_area(&corners);"));
assert(!images.get(decode)!.includes("let area = crate::geometry::surface_area_m2(&corners);"));
await Parser.init(); const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
const sha = (s: string) => createHash("sha256").update(s).digest("hex");
let patch = ""; const rows = [];
for (const [path, post] of images) {
  assert(!parser.parse(post).rootNode.hasError(), path);
  const pre = readFileSync(resolve(root, path), "utf8");
  patch += createTwoFilesPatch(`a/${path}`, `b/${path}`, pre, post, "", "")
    .replace(/^={3,}\n/u, `diff --git a/${path} b/${path}\n`)
    .replace(/^(--- a\/[^\n]*?)\t\n/gmu, "$1\n")
    .replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu, "$1\n");
  rows.push({ path, pre: sha(pre), post: sha(post) });
}
shading.verify(); area.verify();
const dest = resolve(dir, "shading-area"); mkdirSync(dest, { recursive: true });
writeFileSync(resolve(dest, "changes.patch"), patch);
writeFileSync(resolve(dest, "patch-stage.json"), JSON.stringify({ version: 1, lane: "shading-area", patch: "changes.patch", patchSha256: sha(patch), files: rows, inputs: descriptor.inputs }, null, 2));
const result = readPatchStageV1(root, dest, policy);
for (const [path, post] of images) assert.equal(Buffer.from(result.changeset.bytes.get(path)!).toString("utf8"), post);
result.verify(); console.log(JSON.stringify({ patchSha256: sha(patch), files: rows.length, tests: 3, ventilationRefusalRetained: true }));
