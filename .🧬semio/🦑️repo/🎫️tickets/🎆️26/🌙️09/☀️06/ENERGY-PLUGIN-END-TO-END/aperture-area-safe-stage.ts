import { strict as assert } from "node:assert";
import { createHash } from "node:crypto";
import { mkdirSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { createTwoFilesPatch } from "diff";
import Parser from "web-tree-sitter";
import { fileURLToPath } from "node:url";
import { readPatchStageV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import { readLandPolicyV1 } from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";

const root = process.cwd(), folder = resolve(import.meta.dir, "🗑️generated/area-safe");
const base = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️import/🧩️deserializers/🗿️artifacts/⚡️epjson/🔖️25.2/✳️any";
const paths = [`${base}/🦀️.rs`, `${base}/🧪️tests/🔬️unit/🦀️.rs`];
const sha = (s: string) => createHash("sha256").update(s).digest("hex");
const fixture = "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🏛️bestest-630/🔋️model.json";
const fixtureSha = "dc00c0c1a278d73623e56c3d8ae5b3c1d4045b57c0f3e41d50440ccace26acb6";
assert.equal(sha(readFileSync(resolve(root, fixture), "utf8")), fixtureSha);
const old = paths.map(p => readFileSync(resolve(root, p), "utf8"));
const replace = (s: string, a: string, b: string) => { assert.equal(s.split(a).length, 2); return s.replace(a, b); };
const helper = `fn aperture_area(corners: &[[f64; 3]]) -> f64 {
    let Some(origin) = corners.first() else { return 0.0 };
    let mut sum = [0.0; 3];
    for pair in corners[1..].windows(2) {
        let a = std::array::from_fn::<_, 3, _>(|i| pair[0][i] - origin[i]);
        let b = std::array::from_fn::<_, 3, _>(|i| pair[1][i] - origin[i]);
        sum[0] += a[1] * b[2] - a[2] * b[1];
        sum[1] += a[2] * b[0] - a[0] * b[2];
        sum[2] += a[0] * b[1] - a[1] * b[0];
    }
    sum[0].hypot(sum[1]).hypot(sum[2]) * 0.5
}`;
let decoder = replace(old[0]!, `fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}`, helper);
decoder = replace(decoder, "let area = if corners.len() == 4 { distance(corners[0], corners[1]) * distance(corners[1], corners[2]) } else { crate::geometry::surface_area_m2(&corners) };", "let area = aperture_area(&corners);");
const tests = `${old[1]}
#[test]
fn aperture_area_preserves_skew_and_far_origin() {
    let skewed = [[8.0, 2.0, 2.2], [8.0, 1.0, 0.2], [8.0, 4.0, 0.2], [8.0, 3.0, 2.2]];
    let far = [[100_000_000.0, 0.0, 0.0], [100_000_001.0, 0.0, 0.0], [100_000_001.0, 2.0, 0.0], [100_000_000.0, 2.0, 0.0]];
    assert!((aperture_area(&skewed) - 4.0).abs() < 1e-10);
    assert!((aperture_area(&far) - 2.0).abs() < 1e-10);
    assert!((aperture_area(&[far[3], far[2], far[1], far[0]]) - 2.0).abs() < 1e-10);
    assert!((aperture_area(&far[..3]) - 1.0).abs() < 1e-10);
}

#[test]
fn imported_skewed_window_uses_aperture_area() {
    let source = include_str!("../../../../../../../../../🧪️tests/🧫️fixtures/🏛️bestest-630/🔋️model.json");
    let encoded = crate::export::epjson::epjson_from_model_json(source).expect("case 630 export");
    let mut document = semio_framework_pack_json::parse(&encoded, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("epJSON");
    let name = "East Window";
    let ring = [[8.0, 2.0, 2.2], [8.0, 1.0, 0.2], [8.0, 4.0, 0.2], [8.0, 3.0, 2.2]];
    assert_eq!(document.get("FenestrationSurface:Detailed").unwrap().get(name).unwrap().get("building_surface_name").and_then(Value::as_str), Some("East Wall"));
    let host = document.get("BuildingSurface:Detailed").unwrap().get("East Wall").unwrap().get("vertices").and_then(Value::as_array).unwrap();
    assert!(host.iter().all(|vertex| vertex.get("vertex_x_coordinate").and_then(Value::as_f64) == Some(8.0)) && ring.iter().all(|point| point[0] == 8.0));
    let opening = document.as_object_mut().unwrap().get_mut("FenestrationSurface:Detailed").unwrap().as_object_mut().unwrap().get_mut(name).unwrap().as_object_mut().unwrap();
    for (index, point) in ring.into_iter().enumerate() {
        for (axis, coordinate) in ["x", "y", "z"].into_iter().zip(point) {
            opening.insert(format!("vertex_{}_{axis}_coordinate", index + 1), Value::from(coordinate));
        }
    }
    let imported = decode_model(&document).expect("import");
    let window = imported.model.fenestrations.iter().find(|window| window.name == name).expect("window");
    assert!((window.area_m2 - 4.0).abs() < 1e-10);
}
`;
const next = [decoder, tests];
await Parser.init();
const parser = new Parser();
parser.setLanguage(await Parser.Language.load(fileURLToPath(import.meta.resolve("tree-sitter-wasms/out/tree-sitter-rust.wasm"))));
for (const image of next) assert(!parser.parse(image).rootNode.hasError());
const patch = paths.map((p, i) => createTwoFilesPatch(`a/${p}`, `b/${p}`, old[i]!, next[i]!, "", "")
  .replace(/^={3,}\n/u, `diff --git a/${p} b/${p}\n`)
  .replace(/^(--- a\/[^\n]*?)\t\n/gmu, "$1\n")
  .replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu, "$1\n")).join("");
mkdirSync(folder, { recursive: true });
writeFileSync(resolve(folder, "area.patch"), patch);
writeFileSync(resolve(folder, "patch-stage.json"), JSON.stringify({ version: 1, lane: "area-safe", patch: "area.patch", patchSha256: sha(patch), files: paths.map((path, i) => ({ path, pre: sha(old[i]!), post: sha(next[i]!) })), inputs: [{ path: fixture, sha256: fixtureSha }] }, null, 2));
const loaded = readPatchStageV1(root, folder, readLandPolicyV1());
for (let i = 0; i < paths.length; i++) assert.equal(Buffer.from(loaded.changeset.bytes.get(paths[i]!)!).toString("utf8"), next[i]);
console.log(JSON.stringify({ patchSha256: sha(patch), files: paths, status: "exact stage admitted; native execution pending" }));
