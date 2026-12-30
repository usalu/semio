import {strict as assert} from "node:assert";
import {mkdirSync} from "node:fs";
import {join} from "node:path";
import {applyPatch, createTwoFilesPatch} from "diff";
import {readPatchStageV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🎭️stage-run/🩹️patch/🟦️.ts";
import {readLandPolicyV1} from "../../../../../../../🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚉️land/🟦️.ts";
import fixture from "./normal-range.fixture.json" with {type: "json"};

const root = "✏️s/🔌️plugins/🔋️energy/🔨️modules/⚡️simulation/⚙️engine/📐️geometry";
const owner = join(root, "🦀️.rs"), tests = join(root, "🧪️tests", "🔬️unit", "🦀️.rs");
const before = `fn normalize(v: [f64; 3]) -> [f64; 3] {
    from_vec3(to_vec3(v).normalize())
}`;
const after = `fn normalize(v: [f64; 3]) -> [f64; 3] {
    if !v.iter().all(|coordinate| coordinate.is_finite()) {
        return [f64::NAN; 3];
    }
    let largest = v[0].abs().max(v[1].abs()).max(v[2].abs());
    if largest == 0.0 {
        return [0.0; 3];
    }
    let scaled = v.map(|coordinate| coordinate / largest);
    let length = scaled[0].hypot(scaled[1]).hypot(scaled[2]);
    if largest < f64::from(1e-8_f32) / length {
        return [0.0; 3];
    }
    scaled.map(|coordinate| coordinate / length)
}`;
const oldOwner = await Bun.file(owner).text(), oldTests = await Bun.file(tests).text();
assert.equal(oldOwner.split(before).length, 2, "normalization preimage");
const oldDescription = "/// 📐️ A completed Newell sum uses the same native vector normalization as the numerical geometry engine.";
assert.equal(oldOwner.split(oldDescription).length, 2, "normalization description");
const updated = oldOwner.replace(before, after).replace(oldDescription, "/// 📐️ A completed Newell sum is normalized in f64.");
function float(value: number): string {
  const text = String(value);
  return /[.e]/u.test(text) ? text : text + ".0";
}
const vector = (items: number[]) => "[" + items.map(float).join(", ") + "]";
const rows = fixture.cases.map(row => {
  const magnitude = Math.hypot(...row.reference);
  return `        ("${row.name}", ${vector(row.components)}, ${vector(row.reference.map(part => magnitude ? part / magnitude : 0))}),`;
}).join("\n");
const updatedTests = oldTests + `
#[test]
fn polygon_normals_keep_the_direction_over_the_f64_range() {
    let cases: &[(&str, [f64; 3], [f64; 3])] = &[
${rows}
    ];
    for (name, vector, expected) in cases {
        let actual = normalize_polygon_normal(*vector);
        for (coordinate, reference) in actual.into_iter().zip(*expected) {
            assert!((coordinate - reference).abs() < 1e-14, "{name}: {actual:?}");
        }
    }

    let roof = [[0.0, 0.0, 0.0], [1e10, 0.0, 0.0], [1e10, 1e10, 0.0], [0.0, 1e10, 0.0]];
    let normal = polygon_normal(&roof);
    assert_eq!(normal, [0.0, 0.0, 1.0]);
    assert_eq!(surface_tilt_azimuth(normal, 0.0).tilt_deg, 0.0);
    assert!(!polygon_lies_on_plane(&[[1.0, 1.0, 2.0]], &roof, 0.001));
    assert!(normalize_polygon_normal([f64::INFINITY, 0.0, 0.0]).iter().all(|part| part.is_nan()));
}
`;

const sha = (source: string) => new Bun.CryptoHasher("sha256").update(source).digest("hex");
const entries = [[owner, oldOwner, updated], [tests, oldTests, updatedTests]] as const;
const patch = entries.map(([path, original, changed]) => {
  const delta = createTwoFilesPatch("a/" + path, "b/" + path, original, changed, "", "");
  assert.equal(applyPatch(original, delta, {fuzzFactor: 0}), changed);
  return delta.replace(/^={3,}\n/u, `diff --git a/${path} b/${path}\n`)
    .replace(/^(--- a\/[^\n]*?)\t\n/gmu, "$1\n").replace(/^(\+\+\+ b\/[^\n]*?)\t\n/gmu, "$1\n");
}).join("");
const directory = join(import.meta.dirname, "🗑️generated", "normal-range-v2");
mkdirSync(directory);
const stage = {version: 1, lane: "normal-range", patch: "normal.patch", patchSha256: sha(patch),
  files: entries.map(([path, original, changed]) => ({path, pre: sha(original), post: sha(changed)}))};
await Bun.write(join(directory, stage.patch), patch);
await Bun.write(join(directory, "patch-stage.json"), JSON.stringify(stage, null, 2) + "\n");
const checked = readPatchStageV1(process.cwd(), directory, readLandPolicyV1());
assert.equal(checked.changeset.entries.length, 2);
checked.verify();
console.log(JSON.stringify({directory, patchSha256: stage.patchSha256, files: stage.files}));
