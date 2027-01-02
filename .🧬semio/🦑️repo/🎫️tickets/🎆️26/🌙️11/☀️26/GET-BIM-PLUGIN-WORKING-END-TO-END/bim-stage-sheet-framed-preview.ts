import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { applyPatch, createTwoFilesPatch } from "diff";

const generated = join(import.meta.dirname, "🗑️generated");
const baseReviewSha256 = "7d9cbf037cdf63f94fdb3565643780afb44dfb88dcbdc7778854d11736973f1c";
const hash = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");
const review = await readFile(join(generated, "bim-release-review-r09-ifc-" + baseReviewSha256.slice(0, 20) + ".json"));
assert.equal(hash(review), baseReviewSha256);
const changes = JSON.parse(review.toString("utf8")).changes;
const receipt = await readFile(join(generated, "bim-candidate-source-1625.json"));
assert.equal(hash(receipt), "94fd55203bb1c7acbb3e9765b14ca96e283ca29e80ecb6a8e376003f504ecf01");
const { root: frozen } = JSON.parse(receipt.toString("utf8"));
const model = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const paths = [
    "🧬️schema/💡️inferences/🕸️model-graph/🧮️compute/🦀️.rs",
    "🧬️schema/💡️inferences/🖼️view-linework/🦀️.rs",
    "🧬️schema/💡️inferences/🖼️view-linework/🔎️filters/🦀️.rs",
    "🧬️schema/💡️inferences/📄️sheet-layout/🖼️windows/🦀️.rs",
    "✏️editor/🧵️gestures/🖼️viewports/🦀️.rs",
    "🧬️schema/💡️inferences/🖼️view-linework/🧪️tests/🔬️unit/🦀️.rs",
].map(path => model + path);
const inputs = await Promise.all(paths.map(async path => {
    const row = changes.find((change: { path: string }) => change.path === path);
    if (row) assert.equal(row.source, "object");
    const text = await readFile(row ? join(generated, "sheet-objects", row.after) : join(frozen, path), "utf8");
    if (row) assert.equal(hash(text), row.after, path);
    return text;
}));
function exact(source: string, from: string, to: string) {
    assert.equal(source.split(from).length, 2, from.slice(0, 80));
    return source.replace(from, to);
}
let [inference, drawing, filter, layout, gesture, fixture] = inputs as [string, string, string, string, string, string];
inference = exact(inference, `        .filter(|(_, viewport)| legends::shows(&drawn) && viewport.draws(id))
        .filter_map(|(key, viewport)| {
            let crop = viewport.crop.as_ref()?;
            let mut lines = drawing.at(viewport.scale).clone();
            legends::apply(snapshot, id, &drawn, viewport.scale, inputs.plan.rooms, &mut lines, Some(crop));
            Some(ScaledLines { scale: viewport.scale, viewport: Some(key.clone()), lines })
        })`, `        .filter(|(_, viewport)| viewport.draws(id))
        .filter_map(|(key, viewport)| {
            let crop = viewport.crop.as_ref()?;
            let source = drawing.at(viewport.scale);
            let lines = if legends::shows(&drawn) {
                let mut lines = source.clone();
                legends::apply(snapshot, id, &drawn, viewport.scale, inputs.plan.rooms, &mut lines, Some(crop));
                lines
            } else {
                semio_s_artifact_bim_model_plan_linework::standards::v1::subsets::any::schema::inferences::view_linework::filters::prepare_crop(source, crop)
            };
            Some(ScaledLines { scale: viewport.scale, viewport: Some(key.clone()), crop: Some(*crop), lines })
        })`);
drawing = exact(drawing, "ViewCategory, AnnotationHost, DetailLevel, ViewKind", "ViewCategory, AnnotationHost, DetailLevel, ViewCrop, ViewKind");
drawing = exact(drawing, "    pub viewport: Option<String>,\n    pub lines: PlanLinework,", `    pub viewport: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub crop: Option<ViewCrop>,
    pub lines: PlanLinework,`);
drawing = exact(drawing, `    pub fn framed(&self, viewport: &str) -> Option<&PlanLinework> {
        self.rescaled.iter().find(|row| row.viewport.as_deref() == Some(viewport)).map(|row| &row.lines)
    }`, `    pub fn framed(&self, viewport: &str, crop: &ViewCrop) -> Option<&PlanLinework> {
        self.rescaled.iter().find(|row| row.viewport.as_deref() == Some(viewport) && row.crop.as_ref() == Some(crop)).map(|row| &row.lines)
    }

    /// 🧭 Reuses the current model crop during a transient scale change while preferring its exact prepared scale.
    pub fn preview_for_crop(&self, viewport: &str, scale: u32, crop: &ViewCrop) -> Option<&PlanLinework> {
        let mut fallback = None;
        for row in self.rescaled.iter().filter(|row| row.viewport.as_deref() == Some(viewport) && row.crop.as_ref() == Some(crop)) {
            if row.scale == scale {
                return Some(&row.lines);
            }
            fallback.get_or_insert(&row.lines);
        }
        fallback
    }`);
drawing = exact(drawing, 'ScaledLines { scale, viewport: None, lines:', 'ScaledLines { scale, viewport: None, crop: None, lines:');
const printScales = drawing.split("\n").find(line => line.includes('("print_scales",'));
assert.ok(printScales);
drawing = exact(drawing, printScales, printScales + `
        ("print_frames", DslValue::object(snapshot.viewports.iter().filter(|(_, viewport)| viewport.draws(id)).filter_map(|(key, viewport)| {
            let crop = viewport.crop.as_ref()?;
            Some((key.clone(), dep_object([("scale", dep_value(&viewport.scale)), ("crop", dep_value(crop))])))
        }))),`);
filter = exact(filter, "DetailLevel, Phase, ViewCategory", "DetailLevel, Phase, ViewCategory, ViewCrop");
const cropAnchor = "/// ✂️ The plan primitives that touch the crop rectangle";
filter = exact(filter, cropAnchor, `/// 🧺 Retains only geometry that can be visible in the viewport before interactive drawing.
pub fn prepare_crop(lines: &PlanLinework, crop: &ViewCrop) -> PlanLinework {
    let rect = Rect { x0: crop.min.x, y0: crop.min.y, x1: crop.max.x, y1: crop.max.y };
    PlanLinework {
        regions: lines.regions.iter().filter(|region| path_touches_crop(&region.outer, true, &rect)).cloned().collect(),
        polylines: lines.polylines.iter().filter(|path| path_touches_crop(&path.vertices, path.closed, &rect)).cloned().collect(),
        texts: lines.texts.iter().filter(|text| rect.contains([text.x, text.y])).cloned().collect(),
        bounds: plan_linework::PlanBounds { min_x: rect.x0, min_y: rect.y0, max_x: rect.x1, max_y: rect.y1 },
        storey: lines.storey.clone(), cut_height: lines.cut_height, cut_elevation: lines.cut_elevation, pens: lines.pens.clone(),
    }
}

` + cropAnchor);
layout = exact(layout, "let framed = drawing.and_then(|drawing| drawing.framed(id)).map(|lines| lines.bounds);", "let framed = viewport.crop.as_ref().and_then(|crop| drawing.and_then(|drawing| drawing.framed(id, crop))).map(|lines| lines.bounds);");
gesture = exact(gesture, "::values::{TableFrame, ViewKind};", "::values::{TableFrame, ViewCrop, ViewKind};");
gesture = exact(gesture, "fn drawing_ghost(placed: &PlacedViewport, drawing: Option<&ViewLinework>, label: String)", "fn drawing_ghost(placed: &PlacedViewport, drawing: Option<&ViewLinework>, crop: Option<&ViewCrop>, label: String)");
gesture = exact(gesture, `    let lines: &PlanLinework = if placed.cropped {
        drawing.printed(&placed.viewport, placed.scale)
    } else {
        drawing.at(placed.scale)
    };`, `    let lines: &PlanLinework = if let Some(crop) = crop {
        let Some(prepared) = drawing.preview_for_crop(&placed.viewport, placed.scale, crop) else { return preview };
        prepared
    } else {
        drawing.at(placed.scale)
    };`);
gesture = exact(gesture, "drawing_ghost(&place(id, &edited, view, drawing), drawing, label)", "drawing_ghost(&place(id, &edited, view, drawing), drawing, edited.crop.as_ref(), label)");
gesture = exact(gesture, "drawing_ghost(&placed, drawing, label)", "drawing_ghost(&placed, drawing, viewport.crop.as_ref(), label)");
fixture = exact(fixture, "ScaledLines { scale, viewport, lines }", "ScaledLines { scale, viewport, crop: None, lines }");
const outputs = [inference, drawing, filter, layout, gesture, fixture];

const patch = paths.map((path, index) => {
    const source = inputs[index]!, after = outputs[index]!;
    const diff = createTwoFilesPatch("a/" + path, "b/" + path, source, after, "", "", { context: 3 });
    assert.equal(applyPatch(source, diff, { fuzzFactor: 0 }), after);
    return diff;
}).join("");
const files = paths.map((path, index) => ({ path, pre: hash(inputs[index]!), post: hash(outputs[index]!) }));
const metadata = JSON.stringify({ schema: "semio.bim.source-patch-stage/v1", baseReviewSha256, patchSha256: hash(patch), files }, null, 2) + "\n";
const root = join(generated, "bim-sheet-framed-preview-patch");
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
