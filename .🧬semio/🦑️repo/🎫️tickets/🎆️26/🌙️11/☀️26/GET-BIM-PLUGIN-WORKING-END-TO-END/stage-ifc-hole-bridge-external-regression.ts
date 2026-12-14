import {createHash} from "node:crypto";
import {existsSync, readFileSync, mkdirSync, mkdtempSync, renameSync, writeFileSync} from "node:fs";
import {dirname, join} from "node:path";

const generated = join(import.meta.dir, "🗑️generated");
const stage = join(generated, "zfh-house-bcf-slab-inventory-and-linked-nodes");
const target = join(generated, "house-slab-bridge-external-regression");
const hash = (bytes: string | Buffer) => createHash("sha256").update(bytes).digest("hex");
function verified(path: string, pin: string) {
    const bytes = readFileSync(path);
    if (hash(bytes) !== pin) throw Error("Changed input " + path);
    return bytes.toString();
}
function replaceUnique(source: string, match: string, replacement: string) {
    if (source.split(match).length !== 2) throw Error("Changed test anchor " + match);
    return source.replace(match, replacement);
}
type Case = { id: string; outer: [number, number][]; hole: [number, number][]; rightmost: number; intersectionX: number | null; rayNode: number | null; refinedNode: number | null };
const cases: Case[] = JSON.parse(readFileSync(join(import.meta.dir, "ifc-hole-bridge-cases.json"), "utf8"));
const inventory: [string, string, string, string][] = JSON.parse(verified(join(stage, "inventory.json"), "d2e0dc21f6d35535404d9d39e15997aeeb702073335cb6136658d3f452d7508b"));
const row = inventory.find(([path]) => path.endsWith("/⬜️slabs/🧪️tests/🔬️unit/🦀️.rs"));
if (!row || cases.length !== 4 || existsSync(target)) throw Error("Unexpected bridge fixture state");
const [path, live, base] = row;
verified(path, live);
const source = verified(join(stage, "tree", path), base);
const vertices = (ring: [number, number][]) => ring.map(([x, y]) => ({point: {x, y}, bulge: 0}));
const raw = (value: unknown) => 'r#"' + JSON.stringify(value) + '"#';
const series = cases.map(test => {
    const hit = test.intersectionX === null ? "None" : "Some((" + test.intersectionX.toFixed(1) + ", " + test.rayNode + "))";
    const refined = test.refinedNode === null ? "None" : "Some(" + test.refinedNode + ")";
    return "        (" + [JSON.stringify(test.id), raw(vertices(test.outer)), raw([vertices(test.hole)]), test.rightmost, hit, refined].join(", ") + "),";
}).join("\n");
const prelude = `#[semio_framework_async_macros::async_test]
async fn issued_house_holes_match_warm_clockwise_edges_and_retire() {
    verify_issued_holes(model_with_house_slabs(), &["sl-g", "sl-u"], None);
}

#[semio_framework_async_macros::async_test]
async fn issued_hole_bridges_match_external_geometry_cases() {
    for (name, boundary, holes, rightmost, ray, refinement) in [
${series}
    ] {
        let mut model = model_with_house_slabs();
        let slab = model.slabs.get_mut("sl-g").expect("slab fixture");
        let reject = semio_framework_pack_json::JsonMemberPolicy::Reject;
        slab.boundary = semio_framework_pack_json::from_json_str(boundary, reject).expect("fixture boundary");
        slab.holes = semio_framework_pack_json::from_json_str(holes, reject).expect("fixture hole");
        verify_issued_holes(model, &["sl-g"], Some((name, rightmost, ray, refinement)));
    }
}

fn model_with_house_slabs() -> ModelSnapshot {
    let source = fixture_text!("../../../../../🖼️assets/🏡️house/📸️snapshot.json");
    semio_framework_pack_json::from_json_str(source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("House snapshot")
}

type BridgeFixtureExpectation<'a> = (&'a str, usize, Option<(f64, usize)>, Option<usize>);

fn verify_issued_holes(model: ModelSnapshot, ids: &[&str], expectation: Option<BridgeFixtureExpectation<'_>>) {`;
const header = "#[semio_framework_async_macros::async_test]\nasync fn issued_house_holes_match_warm_clockwise_edges_and_retire() {";
let result = replaceUnique(source, header, prelude);
result = replaceUnique(result, '    let source = fixture_text!("../../../../../🖼️assets/🏡️house/📸️snapshot.json");\n    let model: ModelSnapshot = semio_framework_pack_json::from_json_str(source, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("House snapshot");\n    let snapshot = Arc::new(model);', "    let snapshot = Arc::new(model);");
result = replaceUnique(result, '    for (id, kind) in [("sl-g", SlabIfcRing::Outer), ("sl-g", SlabIfcRing::Hole(0)), ("sl-u", SlabIfcRing::Outer), ("sl-u", SlabIfcRing::Hole(0))] {', '    for (id, kind) in ids.iter().copied().flat_map(|id| [(id, SlabIfcRing::Outer), (id, SlabIfcRing::Hole(0))]) {');
const point = "            assert_eq!(refined_actual, refined);";
result = replaceUnique(result, point, `            if let Some((name, expected_hole, expected_ray, expected_refined)) = expectation {
                assert_eq!(actual.0, expected_hole, "{name}");
                assert_eq!(actual.1.map(|(x, node)| (x.to_bits(), node)), expected_ray.map(|(x, node)| (x.to_bits(), node)), "{name}");
                assert_eq!(refined_actual, expected_refined.map(|node| (expected_hole, node)), "{name}");
            }
${point}`);
const pending = mkdtempSync(target + "-");
const destination = join(pending, "tree", path);
mkdirSync(dirname(destination), {recursive: true});
writeFileSync(destination, result);
const manifest = JSON.stringify([[path, live, base, hash(result)]]) + "\n";
writeFileSync(join(pending, "updates.json"), manifest);
renameSync(pending, target);
console.log(JSON.stringify({manifest: hash(manifest), cases: cases.length}));
