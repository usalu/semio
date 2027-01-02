import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { applyPatch, createTwoFilesPatch } from "diff";

const generated = join(import.meta.dirname, "🗑️generated");
const baseReviewSha256 = "d12ab27fa304b8db32eeb35b0fcc56b528d270b9790f5def7ed2d66a2f0681f3";
const hash = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");
const review = await readFile(join(generated, "bim-release-review-r09-ifc-" + baseReviewSha256.slice(0, 20) + ".json"));
assert.equal(hash(review), baseReviewSha256);
const changes = JSON.parse(review.toString("utf8")).changes;
const model = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const paths = [model + "🖌️render/🗺️plan/🦀️.rs", model + "🧬️schema/💡️inferences/🖼️view-linework/🔎️filters/🦀️.rs"];
const inputs = await Promise.all(paths.map(async path => {
    const row = changes.find((change: { path: string }) => change.path === path);
    assert.equal(row?.source, "object");
    const text = await readFile(join(generated, "sheet-objects", row.after), "utf8");
    assert.equal(hash(text), row.after, path);
    return text;
}));
function exact(source: string, from: string, to: string) {
    assert.equal(source.split(from).length, 2, from.slice(0, 80));
    return source.replace(from, to);
}
let [plan, filters] = inputs as [string, string];
const anchor = plan.split("\n").find(line => line.startsWith("use crate::") && line.includes("PlanVertex"));
assert.ok(anchor);
plan = exact(plan, anchor, anchor + "\nuse crate::standards::v1::subsets::any::schema::inferences::view_linework::filters::path_touches_crop;");
plan = exact(plan, `            let outer = ring_in(&region.outer);
            let holes = region.holes.iter().map(|hole| ring_in(hole)).filter(|hole| !hole.is_empty()).collect();
            (!outer.is_empty()).then(|| PlanRegion { outer, holes, ..region.clone() })`, `            if !path_touches_crop(&region.outer, true, &window) {
                return None;
            }
            let outer = ring_in(&region.outer);
            if outer.is_empty() {
                return None;
            }
            let holes = region.holes.iter().map(|hole| ring_in(hole)).filter(|hole| !hole.is_empty()).collect();
            Some(PlanRegion {
                id: region.id.clone(), element: region.element.clone(), kind: region.kind, style: region.style,
                outer, holes, fill: region.fill.clone(),
            })`);
plan = exact(plan, `            let mut runs: Vec<Vec<[f64; 2]>> = Vec::new();
            for span in flat(&line.vertices, line.closed).windows(2) {`, `            if !path_touches_crop(&line.vertices, line.closed, &window) {
                return Vec::new();
            }
            let mut runs: Vec<Vec<[f64; 2]>> = Vec::new();
            for span in flat(&line.vertices, line.closed).windows(2) {`);
plan = exact(plan, `            runs.into_iter().enumerate().map(|(index, run)| PlanPolyline { id: if index == 0 { line.id.clone() } else { format!("{}:{index}", line.id) }, closed: false, vertices: corners(run), ..line.clone() }).collect()`, `            runs.into_iter().enumerate().map(|(index, run)| PlanPolyline {
                id: if index == 0 { line.id.clone() } else { format!("{}:{index}", line.id) },
                element: line.element.clone(), kind: line.kind, style: line.style, closed: false, vertices: corners(run),
            }).collect()`);
plan = exact(plan, "    PlanLinework { regions, polylines, texts, ..plan.clone() }", `    PlanLinework {
        storey: plan.storey.clone(), cut_height: plan.cut_height, cut_elevation: plan.cut_elevation,
        regions, polylines, texts, bounds: plan.bounds, pens: plan.pens.clone(),
    }`);
const opens = '/// ✂️ The plan primitives that touch the crop rectangle';
filters = exact(filters, opens, `/// 📏 Checks conservative straight and bulged path bounds against a crop rectangle.
pub(crate) fn path_touches_crop(vertices: &[PlanVertex], closed: bool, rect: &Rect) -> bool {
    spans(vertices, closed).is_some_and(|(x0, y0, x1, y1)| rect.meets(x0, y0, x1, y1))
}

` + opens);
filters = exact(filters, "let touches = |vertices: &[PlanVertex], closed| spans(vertices, closed).is_some_and(|(x0, y0, x1, y1)| rect.meets(x0, y0, x1, y1));", "let touches = |vertices: &[PlanVertex], closed| path_touches_crop(vertices, closed, rect);");
const outputs = [plan, filters];
const patch = paths.map((path, index) => {
    const source = inputs[index]!, after = outputs[index]!;
    const diff = createTwoFilesPatch("a/" + path, "b/" + path, source, after, "", "", { context: 3 });
    assert.equal(applyPatch(source, diff, { fuzzFactor: 0 }), after);
    return diff;
}).join("");
const files = paths.map((path, index) => ({ path, pre: hash(inputs[index]!), post: hash(outputs[index]!) }));
const metadata = JSON.stringify({ schema: "semio.bim.source-patch-stage/v1", baseReviewSha256, patchSha256: hash(patch), files }, null, 2) + "\n";
const root = join(generated, "bim-sheet-crop-allocation-patch");
await mkdir(root, { recursive: true });
for (const [name, text] of [["input.patch", patch], ["patch-stage.json", metadata]] as const) {
    const path = join(root, name);
    try { await writeFile(path, text, { flag: "wx" }); }
    catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
        assert.equal(await readFile(path, "utf8"), text, path);
    }
}
console.log(JSON.stringify({ review: hash(metadata), patch: hash(patch), files }));
