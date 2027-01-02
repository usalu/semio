import assert from "node:assert/strict";
import { mkdir, readFile, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { applyPatch, createTwoFilesPatch } from "diff";

const generated = join(import.meta.dirname, "🗑️generated");
const baseReviewSha256 = "c872240f5205b245eb30470bbdff8ad0d0fd01b49640ca29f931fdc9dcb463ec";
const hash = (bytes: Uint8Array | string) => Bun.SHA256.hash(bytes, "hex");
const review = await readFile(join(generated, "bim-release-review-r09-ifc-" + baseReviewSha256.slice(0, 20) + ".json"));
assert.equal(hash(review), baseReviewSha256);
const changes = JSON.parse(review.toString("utf8")).changes;
const model = "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model/🏅️standards/🔖️1/🪆️subsets/✳️any/";
const paths = ["✏️editor/🖥️play-app/🦀️.rs", "✏️editor/🎮️commands/🖇️underlays/🪟️windows/🦀️.rs"].map(path => model + path);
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
let [app, underlays] = inputs as [string, string];
app = exact(app, `            let artwork = || sheet::static_artwork_under(layout, inference, labels, &underlaid);
            let artwork = match doc.committed_render_operation().filter(|_| open.is_none() && !semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::faulted(inference)) {
                Some(operation) => {
                    let since = drawn_since(instance, window, active.clone(), operation.canonical_base_revision, || sheet::drawn(snapshot, inference, &config));
                    kept(instance, window, (since, active.clone(), view_state.locale, view_state.terminology, underlaid.clone()), artwork)
                }
                None => artwork(),
            };
            let layers = sheet::compose_artwork(&artwork, layout, elements, utility, &overlay);
            under::sheet_window(instance, view_state, snapshot, inference, &config, semio_s_artifact_bim_model_plan_linework::render::plan::framing_revision(&active.unwrap_or_default()), layers, &underlaid).or_else(|_| undrawn(labels))`, `            use semio_s_artifact_bim_model_interaction::editor::bim::interaction::outline::{outline_anchor, OutlineIndex};
            let operation = doc.committed_render_operation().filter(|_| open.is_none() && !semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::model_graph::instance::faulted(inference));
            let committed = operation.as_ref().map(|value| value.canonical_base_revision);
            let artwork = || {
                let artwork = sheet::static_artwork_under(layout, inference, labels, &underlaid);
                let index = committed.and_then(|_| layout).map(|layout| {
                    OutlineIndex::of(snapshot, layout.viewports.iter().map(|placed| placed.viewport.as_str()))
                });
                (artwork, index)
            };
            let (artwork, index) = match operation {
                Some(operation) => {
                    let since = drawn_since(instance, window, active.clone(), operation.canonical_base_revision, || sheet::drawn(snapshot, inference, &config));
                    kept(instance, window, (since, active.clone(), view_state.locale, view_state.terminology, underlaid.clone()), artwork)
                }
                None => artwork(),
            };
            let layers = sheet::compose_artwork(&artwork, layout, elements, utility, &overlay);
            let active = active.unwrap_or_default();
            let outline = index.and_then(|index| {
                let anchor = outline_anchor(sheet::SURFACE_ID, &active, committed);
                index.page(snapshot, labels, sheet::surface_name(view_state.locale), view_state.locale, &anchor, cursor.outline_offset(&anchor), outline_selected)
                    .map(|page| semio_framework_pack_json::to_json_string(&page))
            });
            under::sheet_window(instance, view_state, snapshot, inference, &config, semio_s_artifact_bim_model_plan_linework::render::plan::framing_revision(&active), layers, &underlaid, outline).or_else(|_| undrawn(labels))`);
underlays = exact(underlays, `pub fn sheet_window(instance: Instance<'_>, view_state: &ViewModel, snapshot: &ModelSnapshot, inference: &ModelInference, config: &sheet::config::BimSheetWindowConfig, revision: u32, layers: String, underlaid: &UnderlayScene) -> UiAssemblyResult<BuiltNode> {
    publish(instance, view_state, sheet::BODY_KEY, sheet::SURFACE_ID, sheet::underlaid_scene(snapshot, inference, config, revision, layers, underlaid), sheet::surface_name(view_state.locale), underlaid)
}`, `pub fn sheet_window(instance: Instance<'_>, view_state: &ViewModel, snapshot: &ModelSnapshot, inference: &ModelInference, config: &sheet::config::BimSheetWindowConfig, revision: u32, layers: String, underlaid: &UnderlayScene, outline: Option<String>) -> UiAssemblyResult<BuiltNode> {
    let mut scene = sheet::underlaid_scene(snapshot, inference, config, revision, layers, underlaid);
    scene.selection_outline_json = outline;
    publish(instance, view_state, sheet::BODY_KEY, sheet::SURFACE_ID, scene, sheet::surface_name(view_state.locale), underlaid)
}`);
const outputs = [app, underlays];
const patch = paths.map((path, index) => {
    const source = inputs[index]!, after = outputs[index]!;
    const diff = createTwoFilesPatch("a/" + path, "b/" + path, source, after, "", "", { context: 3 });
    assert.equal(applyPatch(source, diff, { fuzzFactor: 0 }), after);
    return diff;
}).join("");
const files = paths.map((path, index) => ({ path, pre: hash(inputs[index]!), post: hash(outputs[index]!) }));
const metadata = JSON.stringify({ schema: "semio.bim.source-patch-stage/v1", baseReviewSha256, patchSha256: hash(patch), files }, null, 2) + "\n";
const root = join(generated, "bim-sheet-selection-outline-patch");
await mkdir(root, { recursive: true });
for (const [name,text] of [["input.patch",patch],["patch-stage.json",metadata]] as const) {
    const path = join(root, name);
    try { await writeFile(path,text,{flag:"wx"}); }
    catch (error) {
        if ((error as NodeJS.ErrnoException).code !== "EEXIST") throw error;
        assert.equal(await readFile(path,"utf8"),text,path);
    }
}
console.log(JSON.stringify({ review: hash(metadata), patch: hash(patch), files }));
