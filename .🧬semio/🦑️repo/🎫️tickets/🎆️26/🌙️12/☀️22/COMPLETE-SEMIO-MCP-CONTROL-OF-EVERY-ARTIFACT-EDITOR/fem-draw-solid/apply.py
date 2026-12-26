#!/usr/bin/env python3
"""✏️ Finishes the Draw Solid feature of the FEM 3D editor in one source root: python3 apply.py <root> [--check|--revert]
Own replacements only, each found exactly once; a second run changes nothing. A conflict in any file writes nothing."""
import os, sys

E = "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor/"
D = E + "🕹️interaction/✏️draw-solid/"
TRANSIENT = D + "🫧️transient/🦀️.rs"

INLINE = '''#[derive(Clone, Debug, PartialEq, DslRecord, ToValue, FromValue, dsl::MutationLeaf, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[dsl(keyword = "set-footprint-draft")]
#[mutation_leaf(contract = ::protocol)]
pub(crate) struct SetDraft {
    #[dsl(block)]
    pub(crate) window: DraftWindow,
}

#[derive(Clone, Debug, PartialEq, DslEnum, ToValue, FromValue, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[mutations(snapshot = DraftWindow, diff = DraftDiff, schema = "fem.solidfootprintdraft", reference = DraftWindow, reference_diff = DraftDiff)]
pub(crate) enum DraftMutation {
    #[dsl(key = "set-footprint-draft")]
    SetDraft(SetDraft),
}

impl protocol::MutationKind<DraftWindow, DraftMutation> for SetDraft {
    const SEMANTICS: protocol::SemanticDescriptor = protocol::SemanticDescriptor {
        verb: "set", entity: "solid-footprint-draft", kind: "set-footprint-draft", record: "SetDraft",
    };
    fn label(&self) -> semio_ui_locale::LocalizedLabel {
        semio_ui_locale::LocalizedLabel::native("Update Solid Footprint Draft", "Entwurf des Volumenkörperumrisses bearbeiten")
    }
    fn target(&self) -> Vec<String> { vec!["footprint".into()] }
}

impl protocol::ColdMutationKind<DraftWindow, DraftMutation> for SetDraft {
    fn diff(&self, base: &DraftWindow) -> protocol::MutationOutcome<DraftDiff> {
        if base == &self.window { return protocol::MutationOutcome::empty(); }
        protocol::MutationOutcome::new(DraftDiff { replacement: Some(self.window.clone()) })
    }
    fn inverse(&self, base: &DraftWindow) -> Result<Vec<DraftMutation>, semio_framework_value::ValueError> {
        Ok(vec![Self { window: base.clone() }.into()])
    }
}
'''
MOUNTED = '''#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
mod mutations;
pub(crate) use mutations::{DraftMutation, SetFootprintDraft};
#[path = "🚪️io/💾️binary/🧬️mutations/🦀️.rs"]
mod binary;
#[path = "🚪️io/📝️text/🧬️mutations/🦀️.rs"]
mod text;
'''

EDITS = {
    TRANSIENT: [
        (INLINE, MOUNTED, 1),
        ("let DraftMutation::SetDraft(next) = mutation;", "let DraftMutation::SetFootprintDraft(next) = mutation;", 1),
        ("|DraftMutation::SetDraft(next)| next.window,", "|DraftMutation::SetFootprintDraft(next)| next.window,", 1),
        ("let mutation = DraftMutation::SetDraft(SetDraft { window: example() });", "let mutation = DraftMutation::SetFootprintDraft(SetFootprintDraft { window: example() });", 1),
        ("let DraftMutation::SetDraft(mut change) = mutation;", "let DraftMutation::SetFootprintDraft(mut change) = mutation;", 1),
        ("assert!(draft_footprint(&DraftMutation::SetDraft(change)).is_err());", "assert!(draft_footprint(&DraftMutation::SetFootprintDraft(change)).is_err());", 1),
        ("assert!(draft_footprint(&DraftMutation::SetDraft(SetDraft { window: incomplete })).is_err());", "assert!(draft_footprint(&DraftMutation::SetFootprintDraft(SetFootprintDraft { window: incomplete })).is_err());", 1),
        ("let operation: DraftMutation = SetDraft { window: expected.clone() }.into();", "let operation: DraftMutation = SetFootprintDraft { window: expected.clone() }.into();", 1),
    ],
    D + "🎮️commands/🦀️.rs": [
        ("transient::{DraftMutation, DraftOwner, DraftWindow, SetDraft}};", "transient::{DraftMutation, DraftOwner, DraftWindow, SetFootprintDraft}};", 1),
        ("use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation, UiDirtyScope, ViewModel,", "use semio_framework::kernel::UiDirtyScope;\nuse semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation, ViewModel,", 1),
        ("DraftMutation::SetDraft(SetDraft { window: next })", "DraftMutation::SetFootprintDraft(SetFootprintDraft { window: next })", 1),
    ],
    D + "🖼️render/🦀️.rs": [
        ("(!items.is_empty()).then(|| to_string(&items))", "(!items.is_empty()).then(|| to_string(&Value::Array(items)))", 1),
        ("use semio_framework_pack_json::{json, to_string};", "use semio_framework_pack_json::{Value, json, to_string};", 1),
        ("use semio_ui_contract as ui;\n", "use semio_ui_contract as ui;\nuse semio_ui_contract::HasStackLayout;\n", 1),
    ],
    E + "🎭️modes/✏️edit/🪟️windows/🧱️model/🦀️.rs": [
        ('''    let mut scene = model_scene(doc, window, interaction, transform_armed, locale)?;
    scene.snapshot = visual.map(semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dPageVisualLease::snapshot);
    semio_s_fem_app_surface::world_3d_surface(FEM3D_BODY_MODEL, scene,''', '''    let scene = scene_with_progress(doc, window, interaction, transform_armed, visual, locale)?;
    semio_s_fem_app_surface::world_3d_surface(FEM3D_BODY_MODEL, scene,''', 1),
        ('''/// 👁️ Renders the undeformed structure (the same''', '''/// 🎞️ [`model_scene`] carrying the generation-qualified `live_visual` page lease, for a caller that adds its own overlay
/// before binding the surface.
pub fn scene_with_progress(doc: &Fem3dSnapshot, window: &Fem3dModelWindowConfig, interaction: &Fem3dInteractionSnapshot, transform_armed: bool, visual: Option<&semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dPageVisualLease>, locale: semio_plugin::Locale) -> semio_plugin::UiAssemblyResult<semio_plugin::World3dScene> {
    let mut scene = model_scene(doc, window, interaction, transform_armed, locale)?;
    scene.snapshot = visual.map(semio_s_artifact_fem_3d_editor_visual_job::editor::fem3d::session::visual_job::Fem3dPageVisualLease::snapshot);
    Ok(scene)
}

/// 👁️ Renders the undeformed structure (the same''', 1),
    ],
    E + "🖥️play-app/🦀️.rs": [
        ('''                let resources = semio_plugin::WindowResourceRequests::scene(view_state, body_key);
                if active_utility == draw_solid::UTILITY {''', '''                let resources = semio_plugin::WindowResourceRequests::scene(view_state, body_key);
                let transform_armed = semio_s_artifact_fem_3d_editor_interaction::editor::fem3d::interaction::fem3d_transform_armed(view_state);
                if active_utility == draw_solid::UTILITY {''', 1),
        ("window_model::scene_with_progress(preview, &window, &interaction, active_utility,", "window_model::scene_with_progress(preview, &window, &interaction, transform_armed,", 1),
        ("window_model::scene_with_progress(doc.snapshot, &window, &interaction, active_utility,", "window_model::scene_with_progress(doc.snapshot, &window, &interaction, transform_armed,", 1),
        ("window_model::render_with_progress(preview, &window, &interaction, active_utility,", "window_model::render_with_progress(preview, &window, &interaction, transform_armed,", 1),
        ("window_model::render_with_progress(doc.snapshot, &window, &interaction, active_utility,", "window_model::render_with_progress(doc.snapshot, &window, &interaction, transform_armed,", 1),
    ],
}

# The footprint draft aggregate is now expanded by `dsl::Mutations`, whose output names these crates (and its payload law test the one-item store).
UP = "../../../../../../../../../../../../🧰️framework/"
COMMAND = f'semio-os-command = {{ path = "{UP}🛍️products/💻️os/🔨️modules/📡️spr/🎮️command/📦️packages/🦀️rust" }}\n'
ONE_ITEM = f'semio-os-store-one-item = {{ path = "{UP}🛍️products/💻️os/🔨️modules/🏪️store/🎮️one-item/📦️packages/🦀️rust" }}\n'
REGISTRY = "semio-framework-schema-registry = { workspace = true }\n"
EDITS[E + "📦️packages/🦀️rust/Cargo.toml"] = [
    (REGISTRY, REGISTRY + "semio-framework-schema-state = { workspace = true }\n" + COMMAND + ONE_ITEM, 1),
    (COMMAND + "semio-s-artifact-fem-3d-diff", "semio-s-artifact-fem-3d-diff", 1),
]
LOCKS = {
    "✏️s/Cargo.lock": ["semio-framework-schema-state", "semio-os-command", "semio-os-store-one-item"],
    "✏️s/🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/Cargo.lock": ["semio-framework-schema-state", "semio-os-store-one-item", "semio-framework-value-control-contract", "semio-s-fem-mesh"],
    "🌎️hub/Cargo.lock": ["semio-framework-schema-state", "semio-os-command", "semio-os-store-one-item"],
}
# Declared by the manifest before this change and only missing in some locks: added where absent, never removed.
KEPT = {"semio-framework-value-control-contract", "semio-s-fem-mesh"}
ENTRY = '\n[[package]]\nname = "semio-s-artifact-fem-3d-editor"\n'

# The language-neutral law of the draft mutation: one case per step of a drawing (raise the plane, draw, commit, cancel).
EDITS[D + "🧪️tests/🦀️.rs"] = [
    ('''    assert_eq!(transient::DraftWindow::default().axis, FemAxis::Z);
}
''', '''    assert_eq!(transient::DraftWindow::default().axis, FemAxis::Z);
}

macro_rules! draft_case {
    ($name:literal) => {
        [
            include_str!(concat!("../🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/", $name, "/📸️snapshot/⬅️before/🔣️.json")),
            include_str!(concat!("../🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/", $name, "/🦠️mutation/🔣️.json")),
            include_str!(concat!("../🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/", $name, "/📸️snapshot/➡️after/🔣️.json")),
        ]
    };
}

fn draft_value(text: &str) -> semio_framework_value::DslValue {
    let json = semio_framework_pack_json::parse(text, semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    semio_framework_pack_json::to_dsl_value(&json)
}

/// ⚖️ Numbers compare by value, so `3.0` and `3` are one offset.
fn independent(text: &str) -> serde_json::Value {
    fn widen(value: serde_json::Value) -> serde_json::Value {
        match value {
            serde_json::Value::Number(number) => serde_json::json!(number.as_f64()),
            serde_json::Value::Array(items) => items.into_iter().map(widen).collect(),
            serde_json::Value::Object(members) => serde_json::Value::Object(members.into_iter().map(|(key, member)| (key, widen(member))).collect()),
            other => other,
        }
    }
    widen(serde_json::from_str(text).unwrap())
}

#[test]
fn draft_mutation_fixtures_apply_invert_and_round_trip() {
    use protocol::{ColdMutation, OpBinary, OpText};
    let cases = [draft_case!("📐️raise"), draft_case!("🖊️draw"), draft_case!("🧱️commit"), draft_case!("❌️cancel")];
    for [before_text, mutation_text, after_text] in cases {
        let before = transient::DraftWindow::from_value(draft_value(before_text)).unwrap();
        let after = transient::DraftWindow::from_value(draft_value(after_text)).unwrap();
        let operation = transient::DraftMutation::from_value(draft_value(mutation_text)).unwrap();
        assert_eq!(independent(&semio_framework_pack_json::to_json_string(&operation)), independent(mutation_text));
        let applied = protocol::apply_diff_cold(operation.diff(&before).diff(), &before).unwrap();
        assert_eq!(applied, after);
        assert_eq!(independent(&semio_framework_pack_json::to_json_string(&applied)), independent(after_text));
        let inverse = operation.inverse(&before).unwrap();
        assert_eq!(inverse.len(), 1);
        assert_eq!(protocol::apply_diff_cold(inverse[0].diff(&applied).diff(), &applied).unwrap(), before);
        assert_eq!(transient::DraftMutation::parse_op(&operation.print_op()).unwrap(), operation);
        assert_eq!(transient::DraftMutation::decode_op(&operation.encode_op().unwrap()).unwrap(), operation);
    }
}

#[test]
fn drawing_gestures_reach_the_fixture_windows() {
    let window = |text| transient::DraftWindow::from_value(draft_value(text)).unwrap();
    let [start, _, raised] = draft_case!("📐️raise");
    let [_, _, drawn] = draft_case!("🖊️draw");
    let [_, _, committed] = draft_case!("🧱️commit");
    let mut draft = window(start);
    draft.set_plane_field("coordinate", "3").unwrap();
    assert_eq!(draft, window(raised));
    for [u, v] in window(drawn).draft.rings().next().unwrap().0 {
        draft.draft.click(draft.axis, draft.coordinate, draft.axis.to_world(*u, *v, draft.coordinate)).unwrap();
    }
    draft.draft.finish_ring().unwrap();
    assert_eq!(draft, window(drawn));
    std::mem::take(&mut draft.draft).finish(draft.axis, draft.coordinate).unwrap();
    assert_eq!(draft, window(committed));
}
''', 1),
]

# The lib tests of the crate compile as one unit: the fixture reader that never existed and a command field added since.
EDITS[D + "🧪️tests/🦀️.rs"].append((
    'semio_framework_pack_json::from_str(include_str!("🔣️.json")).unwrap();',
    'semio_framework_pack_json::parse(include_str!("🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();',
    1,
))
EDITS[E + "🧪️tests/🪟️window-config-ownership/🦀️.rs"] = [("mode_index: 2, field: None,", "mode_index: 2, contour_scalar: None, field: None,", 1)]

# `mutation_fixture_ops` of the derived payload law only exists with this feature.
EDITS[E + "📦️packages/🦀️rust/Cargo.toml"].append((
    'semio-s-fem-material = { workspace = true }',
    'semio-s-fem-material = { workspace = true }\n' + COMMAND.replace(' }\n', ', features = ["mutation-testing"] }'),
    1,
))


def window(coordinate, closed=(), open_ring=()):
    ring = lambda points: "[" + ", ".join(f"[{u:.1f}, {v:.1f}]" for u, v in points) + "]"
    rings = "[" + ", ".join(ring(points) for points in closed) + "]"
    return f'{{ "axis": "z", "coordinate": {coordinate:.1f}, "draft": {{ "closed": {rings}, "open": {ring(open_ring)} }} }}'


OUTLINE = [(0, 0), (5, 0), (5, 4), (0, 4)]
CASES = {
    "📐️raise": (window(0), window(3)),
    "🖊️draw": (window(3), window(3, [OUTLINE])),
    "🧱️commit": (window(3, [OUTLINE]), window(3)),
    "❌️cancel": (window(3, open_ring=[(1, 1), (2, 1)]), window(3)),
}
FIXTURES = D + "🫧️transient/🧪️tests/🧫️fixtures/✏️set-footprint-draft/"
FILES = {}
for case, (before, after) in CASES.items():
    FILES[f"{FIXTURES}{case}/📸️snapshot/⬅️before/🔣️.json"] = before + "\n"
    FILES[f"{FIXTURES}{case}/📸️snapshot/➡️after/🔣️.json"] = after + "\n"
    FILES[f"{FIXTURES}{case}/🦠️mutation/🔣️.json"] = f'{{ "SetFootprintDraft": {{ "window": {after} }} }}\n'

# Lines the feature needs in files this script does not write: the editor root mounts the folder and registers its commands.
# A replica that brings an older root back leaves every file above in place and the crate red, so `--check` looks here too.
MOUNTS = {E + "🦀️.rs": ['#[path = "🕹️interaction/✏️draw-solid/🦀️.rs"]', "mod draw_solid;", "use draw_solid::commands as draw_solid_command;",
                    "draw_solid_command::DrawSolidPoint", "draw_solid_command::CancelSolidDraft", "draw_solid_command::FinishSolidRing",
                    "draw_solid_command::FinishDrawnSolid", "draw_solid_command::SetSolidDraftPlane"]}


def lock_edges(text, names, revert):
    """🔩️ Adds or removes dependency edges of the editor's lock entry, keeping Cargo's order."""
    assert text.count(ENTRY) == 1, "editor lock entry"
    start = text.index("dependencies = [\n", text.index(ENTRY)) + len("dependencies = [\n")
    end = text.index("]\n", start)
    rows = text[start:end].splitlines()
    have = [row.strip().strip(',').strip('"') for row in rows]
    changed = [name for name in names if (name in have) == revert and not (revert and name in KEPT)]
    for name in changed:
        have.remove(name) if revert else have.append(name)
    have.sort(key=lambda row: row.split(" "))
    return text[:start] + "".join(f' "{row}",\n' for row in have) + text[end:], len(changed)


def main():
    root = next(a for a in sys.argv[1:] if not a.startswith("--"))
    check, revert = "--check" in sys.argv, "--revert" in sys.argv
    writes, conflicts = {}, []
    for path, edits in EDITS.items():
        full = os.path.join(root, path)
        with open(full, encoding="utf8", newline="") as handle:
            text = handle.read()
        before, states = text, []
        for index, (old, new, count) in enumerate(reversed(edits) if revert else edits):
            if revert:
                old, new = new, old
            done = new in text and (old not in text or old in new)
            if done:
                states.append("done")
            elif text.count(old) == count:
                text = text.replace(old, new)
                states.append("pending")
            else:
                conflicts.append(f"{path} edit {index}: found {text.count(old)} of {count}")
        print(f"{states.count('pending')} pending, {states.count('done')} done  {path}")
        if text != before:
            writes[full] = text
    for path, names in LOCKS.items():
        full = os.path.join(root, path)
        with open(full, encoding="utf8", newline="") as handle:
            text, changed = lock_edges(handle.read(), names, revert)
        print(f"{changed} pending, {len(names) - changed} done  {path}")
        if changed:
            writes[full] = text
    creates, removes = {}, []
    for path, content in FILES.items():
        full = os.path.join(root, path)
        have = None
        if os.path.exists(full):
            with open(full, encoding="utf8", newline="") as handle:
                have = handle.read()
        if have not in (None, content):
            conflicts.append(f"{path}: another file is there")
        elif revert and have is not None:
            removes.append(full)
        elif not revert and have is None:
            creates[full] = content
    print(f"{len(creates) + len(removes)} fixture files pending of {len(FILES)}")
    for path, lines in {} if revert else MOUNTS.items():
        with open(os.path.join(root, path), encoding="utf8") as handle:
            text = handle.read()
        missing = [line for line in lines if line not in text]
        print(f"{len(missing)} missing, {len(lines) - len(missing)} mounted  {path}")
        conflicts += [f"{path}: lost mount `{line}`" for line in missing]
    if conflicts:
        sys.exit("CONFLICT, nothing written:\n" + "\n".join(conflicts))
    if check:
        sys.exit(0)
    for full, text in writes.items():
        with open(full, "w", encoding="utf8", newline="") as handle:
            handle.write(text)
    for full, content in creates.items():
        os.makedirs(os.path.dirname(full), exist_ok=True)
        with open(full, "w", encoding="utf8", newline="") as handle:
            handle.write(content)
    for full in removes:
        os.remove(full)
    print(f"{len(writes) + len(creates)} files written, {len(removes)} removed")


main()
