import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { applyPatch, createTwoFilesPatch, parsePatch, reversePatch } from "diff";
import Parser from "web-tree-sitter";
import { readPatchStageV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import { readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";

const root = process.cwd(), generated = resolve(import.meta.dir, "🗑️generated");
const load = (name: string) => JSON.parse(readFileSync(resolve(generated, name, "patch-stage.json"), "utf8"));
const prior = load("shading-area"), area = load("area-safe"), overhang = load("overhang");
assert.equal(prior.patchSha256, "b6d0fd3d3836437f13255dec6664c4a74549769613d13f3487cb3687c347a2fe");
assert.equal(area.patchSha256, "127864acb822e966530478c20efae3b1a3ce301630f95007684ac0e5b801237b");
const sha = (bytes: Uint8Array | string) => createHash("sha256").update(bytes).digest("hex");
const readPatches = (folder: string, desc: { patch: string; patchSha256: string }) => {
  const text = readFileSync(resolve(generated, folder, desc.patch), "utf8"); assert.equal(sha(text), desc.patchSha256); return parsePatch(text);
};
const priorPatches = readPatches("shading-area", prior), areaPatches = readPatches("area-safe", area), oldPatches = readPatches("overhang", overhang);
const section = (patches: ReturnType<typeof parsePatch>, path: string) => { const matches = patches.filter(p => p.newFileName === `b/${path}`); assert.equal(matches.length, 1, path); return matches[0]!; };
const apply = (source: string, patch: ReturnType<typeof parsePatch>[number]) => { const out = applyPatch(source, patch); assert.notEqual(out, false); return out as string; };
const change = (text: string, before: string, after: string) => { assert.equal(text.split(before).length, 2, before); return text.replace(before, after); };
const rows: {path:string;pre:string;post:string}[] = [], images = new Map<string,string>();
for (const row of prior.files) {
  const live = readFileSync(resolve(root, row.path), "utf8");
  let post: string;
  if (row.path.endsWith("🧪️tests/🔬️unit/🦀️.rs")) {
    const mounted = area.files.find((item: {path:string}) => item.path === row.path); assert(mounted); assert.equal(sha(live), mounted.post);
    post = change(live, "    let skewed = [[8.0, 2.0, 2.2], [8.0, 1.0, 0.2], [8.0, 4.0, 0.2], [8.0, 3.0, 2.2]];\n", "");
    post = change(post, "    assert!((aperture_area(&skewed) - 4.0).abs() < 1e-10);\n", "");
    post = change(post, "fn aperture_area_preserves_skew_and_far_origin()", "fn shading_aperture_area_preserves_skew_and_far_origin()");
    post = change(post, "fn imported_skewed_window_uses_aperture_area()", "fn shading_imported_skewed_window_uses_aperture_area()");
  } else {
    const mounted = area.files.find((item: {path:string}) => item.path === row.path);
    const original = mounted ? apply(live, reversePatch(section(areaPatches, row.path))) : live;
    if (mounted) assert.equal(sha(live), mounted.post);
    assert.equal(sha(original), row.pre);
    post = apply(original, section(priorPatches, row.path)); assert.equal(sha(post), row.post);
    if (row.path.endsWith("🚪️io/📥️import/🦀️.rs")) {
      post = apply(original, section(oldPatches, row.path));
      const redundant = post.match(/        let mut skewed = value\.clone\(\);[\s\S]*?        assert!\(\(skewed\.model\.fenestrations\.iter\(\)\.find\(\|w\| w\.name == "East Window"\)\.unwrap\(\)\.area_m2 - 4\.0\)\.abs\(\) < 1e-10\);\n/u)?.[0];
      assert(redundant); post = change(post, redundant, "");
      post = change(post, "fn bestest_fin_width_matches_energyplus_and_reimports()", "fn shading_fin_roundtrip_and_geometry()");
      post = change(post, "}\n\n#[test]\nfn fin_width_uses_host_oriented_rectangle() {\n", "\n");
      assert(!post.includes("100_000_000.0"));
    }
    if (mounted) {
      const helper = live.match(/fn aperture_area\(corners: &\[\[f64; 3\]\]\) -> f64 \{[\s\S]*?\n\}/u)?.[0];
      assert(helper && post.includes(helper));
      assert(post.includes("let area = aperture_area(&corners);"));
    }
  }
  if (row.path.endsWith("🧬️encoder/🦀️.rs")) assert(post.includes("epjson.mechanical-ventilation-unsupported"));
  images.set(row.path, post); rows.push({path: row.path, pre: sha(live), post: sha(post)});
}
await Parser.init(); const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
let patch = "";
for (const row of rows) {
  const post = images.get(row.path)!; assert(!parser.parse(post).rootNode.hasError(), row.path);
  patch += createTwoFilesPatch(`a/${row.path}`, `b/${row.path}`, readFileSync(resolve(root,row.path),"utf8"), post, "", "")
    .replace(/^={3,}\n/u, `diff --git a/${row.path} b/${row.path}\n`)
    .replace(/^(--- a\/[^\n]*?)\t\n/gmu, "$1\n")
    .replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu, "$1\n");
}
const dest = resolve(generated, "shading-rebased"); mkdirSync(dest,{recursive:true});
writeFileSync(resolve(dest,"changes.patch"),patch);
writeFileSync(resolve(dest,"patch-stage.json"),JSON.stringify({version:1,lane:"shading-rebased",patch:"changes.patch",patchSha256:sha(patch),files:rows,inputs:prior.inputs},null,2));
const verified = readPatchStageV1(root,dest,readLandPolicyV1());
for (const [path, post] of images) assert.equal(Buffer.from(verified.changeset.bytes.get(path)!).toString("utf8"),post);
verified.verify(); console.log(JSON.stringify({patchSha256:sha(patch),files:rows.length,fixturePins:prior.inputs.length,ventilationRefusalRetained:true,invalidFarOriginIntegrationRemoved:true}));
