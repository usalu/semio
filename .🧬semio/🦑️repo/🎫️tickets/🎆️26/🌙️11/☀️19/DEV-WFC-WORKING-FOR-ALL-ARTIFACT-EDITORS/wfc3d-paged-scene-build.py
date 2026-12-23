import glob, json, os, re
P = '/private/tmp/claude-501/s/853863778890/scratchpad/p4'
exec(open('/private/tmp/claude-501/s/853863778890/scratchpad/p3/g.py').read().split("M = one(")[0].split("P = ")[0])
S = glob.glob(P + '/b/*s/*/*wfc/*/*3d/*/*1/*/*any')[0]
def one(pattern):
    found = glob.glob(S + '/' + pattern)
    assert len(found) == 1, (pattern, found)
    return found[0]
def read(path):
    return open(path, encoding='utf-8').read()
def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, 'w', encoding='utf-8').write(text)
def sub(path, old, new, count=1):
    text = read(path)
    found = text.count(old)
    assert found == count if count else found > 0, (path[-80:], old[:120], found)
    write(path, text.replace(old, new))

W = one('✏️editor/*modes/*edit/*windows/*preview')
p = W + '/🦀️.rs'
body = read(p)
start = body.index('fn full_lane<')
start = body.rindex('\n\n', 0, start) + 2
end = body.index('/// 🚚️ The AUTHORITATIVE instance set')
middle = body[start:end]
i = middle.index('pub fn delta_lane(')
i = middle.rindex('\n\n', 0, i) + 2
middle = middle[i:]
middle = middle.replace('pub fn delta_lane(document: &Wfc3dSnapshot, records: &[&Value], lane: &fill::Wfc3dFillLane) -> String {\n    if lane.base == 0 {\n        return full_lane(records, lane.revision);\n    }\n', 'pub fn delta_lane(document: &Wfc3dSnapshot, records: &[&Value], lane: &fill::Wfc3dFillLane) -> Option<String> {\n    if lane.base == 0 {\n        return None;\n    }\n')
middle = middle.replace('serde_json::to_string(&json!({ "base": lane.base, "revision": lane.revision, "count": records.len(), "changed": changed, "removed": removed })).unwrap_or_else(|_| "{}".into())', 'serde_json::to_string(&json!({ "base": lane.base, "revision": lane.revision, "count": records.len(), "changed": changed, "removed": removed })).ok()')
assert 'Option<String>' in middle and '.ok()' in middle
head = body[start:start + i] if False else ''
write(p, body[:start] + middle + body[end:])
body = read(p)
start = body.index('/// 🚚️ The solved set as one full generation')
end = body.index('//#endregion 🔖️Instances')
write(p, body[:start] + body[end:])
sub(p, 'use semio_plugin::scene_surface;\n', 'use semio_plugin::{scene_surface, scene_surface_with_resources, WindowResourceRequests};\n')
sub(p, "    pub window: &'a str,\n}", "    pub window: &'a str,\n    pub view_state: Option<&'a semio_plugin::ViewModel>,\n}")
sub(p, '(instances, lane.map(|lane| delta_lane(document, &records, lane)))', '(instances, lane.and_then(|lane| delta_lane(document, &records, lane)))')
sub(p, '    scene_surface(WFC_3D_PREVIEW_SURFACE, ContractSurfaceKind::World3d, &world, semio_plugin::surface_name(locale, "Preview", "Vorschau"), None)\n}', '    let requests = pane.view_state.and_then(|view| WindowResourceRequests::scene(view, WFC_3D_PREVIEW_BODY));\n    preview_surface(WFC_3D_PREVIEW_SURFACE, world, locale, requests)\n}\n\n/// 🚚️ The 3d surface of a preview body: its lanes as window resource pages for a renderer that receives them, else inline.\npub fn preview_surface(id: &str, world: World3dScene, locale: semio_ui_locale::Locale, requests: Option<WindowResourceRequests<\'_>>) -> UiAssemblyResult<BuiltNode> {\n    let name = semio_plugin::surface_name(locale, "Preview", "Vorschau");\n    match requests {\n        Some(requests) => scene_surface_with_resources(id, ContractSurfaceKind::World3d, world, name, None, &requests),\n        None => scene_surface(id, ContractSurfaceKind::World3d, &world, name, None),\n    }\n}')

gv = one('✏️editor/*graph-view-and-editor/🦀️.rs')
sub(gv, 'window: view.window_id.as_deref().or(view.focused_window_id.as_deref()).unwrap_or_default(),\n', 'window: view.window_id.as_deref().or(view.focused_window_id.as_deref()).unwrap_or_default(),\n                view_state: Some(view),\n')

vw = one('👁️viewer/*modes/*/*windows/*preview/🦀️.rs')
sub(vw, 'use semio_plugin::scene_surface;\n', 'use semio_plugin::WindowResourceRequests;\n')
sub(vw, 'terminology: semio_ui_locale::Terminology) -> UiAssemblyResult<BuiltNode> {', "terminology: semio_ui_locale::Terminology, requests: Option<WindowResourceRequests<'_>>) -> UiAssemblyResult<BuiltNode> {")
sub(vw, '        instances_delta_json: Some(editor_preview::instances_delta_json(document, transient)),\n', '')
sub(vw, 'let scene = scene_surface(WFC_3D_VIEW_SURFACE, ContractSurfaceKind::World3d, &scene, semio_plugin::surface_name(locale, "Preview", "Vorschau"), None)?;', 'let scene = editor_preview::preview_surface(WFC_3D_VIEW_SURFACE, scene, locale, requests)?;')
sub(vw, 'use semio_ui_contract::SurfaceKind as ContractSurfaceKind;\n', '')
assert 'ContractSurfaceKind' not in read(vw)

v = one('👁️viewer/🦀️.rs')
sub(v, 'render_with_transient(body_key, doc, &Self::Transient::default(), view_state.locale, view_state.terminology)\n', 'render_with_transient(body_key, doc, &Self::Transient::default(), view_state.locale, view_state.terminology, semio_plugin::WindowResourceRequests::scene(view_state, body_key))\n')
sub(v, 'render_with_transient(body_key, doc, transient.snapshot, view_state.locale, view_state.terminology).map(Some)', 'render_with_transient(body_key, doc, transient.snapshot, view_state.locale, view_state.terminology, semio_plugin::WindowResourceRequests::scene(view_state, body_key)).map(Some)')
sub(v, 'terminology: semio_ui_locale::Terminology) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> { render_body(body_key, doc.snapshot, transient, doc.render_operation_ref().map(|operation| &operation.canonical_base_revision), locale, terminology) }', "terminology: semio_ui_locale::Terminology, requests: Option<semio_plugin::WindowResourceRequests<'_>>) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> { render_body(body_key, doc.snapshot, transient, doc.render_operation_ref().map(|operation| &operation.canonical_base_revision), locale, terminology, requests) }")
sub(v, "revision: Option<&[u8;32]>, locale: semio_ui_locale::Locale, terminology: semio_ui_locale::Terminology) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {\n    match body_key {", "revision: Option<&[u8;32]>, locale: semio_ui_locale::Locale, terminology: semio_ui_locale::Terminology, requests: Option<semio_plugin::WindowResourceRequests<'_>>) -> semio_plugin::UiAssemblyResult<semio_plugin::ComponentTree> {\n    match body_key {")
sub(v, 'preview::render(document, transient, revision, locale, terminology)', 'preview::render(document, transient, revision, locale, terminology, requests)')

vt = one('👁️viewer/🧪️tests/*unit/🦀️.rs')
sub(vt, 'doc, cache, locale, Terminology::Native).unwrap()', 'doc, cache, locale, Terminology::Native, None).unwrap()')
sub(vt, 'semio_ui_locale::Terminology::Native).is_ok()', 'semio_ui_locale::Terminology::Native, None).is_ok()')
sub(vt, 'semio_ui_locale::Terminology::Native).expect("the viewer body renders")', 'semio_ui_locale::Terminology::Native, None).expect("the viewer body renders")')
vpt = one('👁️viewer/*modes/*/*windows/*preview/🧪️tests/*unit/🦀️.rs')
sub(vpt, 'semio_ui_locale::Terminology::Native).expect("the viewer surface assembles")', 'semio_ui_locale::Terminology::Native, None).expect("the viewer surface assembles")')

t = W + '/🧪️tests/🔬️unit/🦀️.rs'
sub(t, '    let delta: Value = serde_json::from_str(&instances_delta_json(&document, &transient)).expect("delta json");\n    assert_eq!(delta["count"].as_u64(), Some(0));\n', '')
body = read(t)
start = body.index('/// 🚚️ The delta lane rides ALONGSIDE')
end = body.index('#[test]\nfn the_camera_frames')
write(t, body[:start] + '''/// 🚚️ A chained lane is the only delta: without an earlier generation the instance lane alone carries the records.
#[test]
fn a_lane_without_an_earlier_generation_sends_no_second_copy() {
    use crate::editor::wfc3d::modes::edit::tools::fill::Wfc3dFillLane;
    let law: Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚚️lanes.json")).expect("lane law");
    let document = document();
    for case in law["cases"].as_array().expect("cases") {
        let lane = Wfc3dFillLane { base: case["base"].as_u64().expect("base"), revision: case["revision"].as_u64().expect("revision"), slots: vec![document.slots[0].id.clone()] };
        assert_eq!(delta_lane(&document, &[], &lane).is_some(), case["delta"].as_bool().expect("delta"), "{case}");
    }
}

/// 📚️ A renderer that receives resource pages gets a surface whose lanes are beyond what one inline body carries.
#[test]
fn a_large_document_assembles_a_paged_surface() {
    let _arena = semio_plugin::artifact_app_laws::FixtureUiArena::admit();
    let mut document = document();
    let slot = document.slots[0].clone();
    document.slots = (0..10_000).map(|index| crate::schema::snapshot::Slot3d { id: format!("slot-{index:05}"), x: index as f64, ..slot.clone() }).collect();
    document.edges.clear();
    let world = semio_plugin::World3dScene::base(camera_json(&document, 1.0), meshes_json(&document), scene::with_cache("paged", |cache| cache.update(&document, &scene::PreviewMarks::from_transient(&document, &Default::default()), &[], scene::PreviewView::default()).1), world3d_selection_json("replace", &[], None));
    let requests = semio_plugin::WindowResourceRequests { window_id: "paged", body_key: WFC_3D_PREVIEW_BODY, requests: &[] };
    preview_surface(WFC_3D_PREVIEW_BODY, world, semio_ui_locale::Locale::En, Some(requests)).expect("the paged surface assembles");
}

''' + body[end:])
sub(t, 'let delta: Value = serde_json::from_str(&delta_lane(&document, &records, &lane)).expect("delta json");', 'let delta: Value = serde_json::from_str(&delta_lane(&document, &records, &lane).expect("a chained lane")).expect("delta json");')
sub(t, '    let full: Value = serde_json::from_str(&delta_lane(&document, &records, &Wfc3dFillLane { base: 0, ..lane })).expect("delta json");\n    assert_eq!(full["changed"].as_array().map(Vec::len), Some(records.len()));\n', '    assert_eq!(delta_lane(&document, &records, &Wfc3dFillLane { base: 0, ..lane }), None);\n')

write(W + '/🧪️tests/🧫️fixtures/🚚️lanes.json', json.dumps({
    "records": [{"id": "a", "meshId": "tile:x", "position": [0, 0, 0]}, {"id": "b", "meshId": "tile:x", "position": [1, 0, 0]}],
    "cases": [{"base": 0, "revision": 7, "delta": False}, {"base": 7, "revision": 8, "delta": True}],
}, indent=2) + '\n')
up = os.path.relpath(glob.glob(P + '/b')[0], W + '/🧪️tests/🚚️lanes')
write(W + '/🧪️tests/🚚️lanes/🟦️.ts', '''/** 🔮️ Oracle on the React host's own residency rule: a generation without a delta leaves the instance lane authoritative. */
import { describe, expect, test } from "bun:test";
import { readFileSync } from "node:fs";
import { advanceWorldInstanceResidency } from "''' + up + '''/🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🔗️instance-selection/🟦️.ts";

const law = JSON.parse(readFileSync(new URL("../🧫️fixtures/🚚️lanes.json", import.meta.url), "utf8"));
const lane = (records: readonly unknown[]): string => JSON.stringify(records);

describe("wfc3d preview lanes", () => {
  test("takes every record from the instance lane when no delta is sent, then applies the chained delta", () => {
    const [first, chained] = law.cases;
    expect([first.delta, chained.delta]).toEqual([false, true]);
    const moved = { ...law.records[0], position: [0, 1, 0] };
    const full = advanceWorldInstanceResidency(null, lane(law.records), null);
    expect(full.records.map((record) => record.id)).toEqual(["a", "b"]);
    const seeded = { revision: chained.base, records: full.records };
    const delta = JSON.stringify({ base: chained.base, revision: chained.revision, count: 2, changed: [moved], removed: [] });
    const next = advanceWorldInstanceResidency(seeded, lane([moved, law.records[1]]), delta);
    expect(next.revision).toBe(chained.revision);
    expect(next.records[0].position).toEqual([0, 1, 0]);
    const unchained = advanceWorldInstanceResidency(full, lane([moved, law.records[1]]), delta);
    expect(unchained.records[0].position).toEqual([0, 1, 0]);
  });
});
''')
