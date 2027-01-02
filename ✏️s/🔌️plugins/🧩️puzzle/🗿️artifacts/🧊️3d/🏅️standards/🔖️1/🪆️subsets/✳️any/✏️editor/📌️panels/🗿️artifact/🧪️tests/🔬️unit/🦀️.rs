use super::*;
use semio_s_artifact_puzzle_3d_mutations::apply_puzzle3d_mutation;
use semio_s_artifact_puzzle_3d_editor_terminology::puzzle3d_labels;
use {semio_s_artifact_puzzle_3d_editor_snapshot::empty_scene_snapshot, semio_s_artifact_puzzle_3d_editor_snapshot::nakagin_scene_snapshot};
use semio_plugin::TreeWindowRequest;
use semio_plugin::ViewModel;

const RETIREMENT_DRAIN_STEPS: usize = 4096;

fn native() -> &'static Puzzle3dLabels {
    puzzle3d_labels(&ViewModel { terminology: semio_ui_locale::Terminology::Native, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }).expect("admitted host axis")
}

/// ♻️ Stands in for the reactor's own one-page-per-turn retirement pump, which no unit test has: a
/// released tree hands its child backings and its `UiValue` pages to the retirement authorities, and
/// only closing them returns the process-wide admission credit the next build needs.
fn drain_retired_ui_owners() {
    for _ in 0..RETIREMENT_DRAIN_STEPS {
        if ui::close_built_node_page_one() {
            break;
        }
    }
    for _ in 0..RETIREMENT_DRAIN_STEPS {
        if ui::close_ui_value_page_one() {
            break;
        }
    }
}

/// 🪟️ One host window request for this body — exactly what a scroll, an expand or a collapse in the
/// React shell sends the guest on the next refresh.
fn request(node_key: &str, open: Option<bool>, offset: u32, rows: u32) -> TreeWindowRequest {
    TreeWindowRequest { body_key: BODY_KEY.to_string(), node_key: node_key.to_string(), open, offset, rows }
}

fn hosted(requests: Vec<TreeWindowRequest>) -> ViewModel {
    ViewModel { tree_windows: requests, ..ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native) }
}

fn section_key(suffix: &str) -> String {
    format!("{ROOT}.{suffix}")
}

/// 🔑️ The window PATH of a container nested inside `{ROOT}.{section}` — enclosing container keys,
/// outermost first, then its own key, joined by `TREE_WINDOW_PATH_SEPARATOR`. A nested container is
/// addressed by this, never by its bare node key, so one object id under two sections stays distinct.
fn nested_key(section: &str, node_key: &str) -> String {
    format!("{}{}{node_key}", section_key(section), ui::TREE_WINDOW_PATH_SEPARATOR)
}

/// ♻️ Every built row is projected AND RETIRED: an argument map dropped without retirement never
/// returns its credit, which would starve the panels assembled by the tests running beside this one.
fn panel(scene_snapshot: &Puzzle3dSceneSnapshot, view: &ViewModel) -> String {
    drain_retired_ui_owners();
    let built = render(scene_snapshot, native(), &TreeWindows::for_body(view, BODY_KEY)).expect("puzzle3d artifact tree assembly");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(built)).expect("puzzle3d artifact tree projection");
    drain_retired_ui_owners();
    json
}

/// 🏠️ The first paint: no host state at all, so every container opens at its author default and the
/// shared first-paint budget decides how much of each is materialised.
fn first_paint(scene_snapshot: &Puzzle3dSceneSnapshot) -> String {
    drain_retired_ui_owners();
    let built = render(scene_snapshot, native(), &TreeWindows::unhosted()).expect("puzzle3d artifact tree assembly");
    let json = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::ComponentTree::new(built)).expect("puzzle3d artifact tree projection");
    drain_retired_ui_owners();
    json
}

fn tree_of(json: &str) -> serde_json::Value {
    serde_json::from_str(json).expect("the artifact projection is JSON")
}

/// 🔎️ The projected node carrying `key`, anywhere under the tree root.
fn node_at<'a>(node: &'a serde_json::Value, key: &str) -> Option<&'a serde_json::Value> {
    if node["key"].as_str() == Some(key) {
        return Some(node);
    }
    node["children"].as_array()?.iter().find_map(|child| node_at(child, key))
}

fn child_keys(node: &serde_json::Value) -> Vec<String> {
    node["children"].as_array().map(|children| children.iter().filter_map(|child| child["key"].as_str().map(str::to_owned)).collect()).unwrap_or_default()
}

/// 🪟️ The `{total, offset}` a container stamps — the full extent of its logical child list and where
/// the materialised slice starts.
fn window_of(node: &serde_json::Value) -> (usize, usize) {
    let window = &node["component"]["window"];
    let total = window["total"].as_u64().unwrap_or_else(|| panic!("a container stamps its window: {node}"));
    (total as usize, window["offset"].as_u64().unwrap_or(0) as usize)
}

/// 🏗️ A synthetic document of `objects` objects carrying `vortices` vortices each — the shape the flagship
/// Nakagin scene_snapshot has (180 objects, ≈2 vortices per object) and the shape a `DOCUMENT_OBJECT_SLOTS`-scale
/// document has, without depending on either asset's contents.
fn scaled_fixture(objects: usize, vortices: usize) -> Puzzle3dSceneSnapshot {
    let mut scene_snapshot = empty_scene_snapshot();
    scene_snapshot.objects = (0..objects)
        .map(|index| Puzzle3dObject { representation_id: None, anchor: Default::default(),
            id: format!("object-{index}"),
            label: None,
            object_kind: Some("capsule".into()),
            origin: [f64::from(index as u32), 0.0, 0.0],
            orientation: None,
            scale: None,
            mesh_url: None,
            vortices: (0..vortices).map(|slot| Puzzle3dVortex { id: format!("vortex-{slot}"), vortex_kind: Some("edge".into()), ..Default::default() }).collect(),
            hidden: false,
            locked: false,
        })
        .collect();
    scene_snapshot
}

#[test]
fn the_panel_tab_declares_the_framework_artifact_slot_and_this_body_key() {
    let tab = definition();
    assert_eq!(tab.body_key.as_deref(), Some(BODY_KEY));
    assert_eq!(tab.group, PanelGroup::Workbench);
    assert_eq!(tab.kind, PanelTabKind::App(FRAMEWORK_PANEL_TAB_ARTIFACT_ID.into()));
}

/// 🌳️ The four document sections are always assembled, whatever the host asked for.
#[test]
fn the_outliner_assembles_its_four_document_sections() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let tree = tree_of(&first_paint(&nakagin_scene_snapshot()));
    assert_eq!(tree["children"].as_array().map(Vec::len), Some(4), "the outliner keeps its four document sections: {tree}");
    for suffix in ["objects", "references", "target-volumes", "attractions"] {
        assert!(node_at(&tree, &section_key(suffix)).is_some(), "section {suffix} missing from {tree}");
    }
}

//#region 🪟️WindowLaws
/// 🪟️ THE law this panel was rebuilt for: the flagship document (180 objects, 358 vortices) stamps
/// every container's FULL extent and materialises only the slice the host asked for. Nothing is
/// truncated, no `+N` row is invented, and the scrollbar the host paints spans the whole document.
#[test]
fn an_oversized_document_stamps_every_containers_total_and_materialises_only_its_window() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let scene_snapshot = nakagin_scene_snapshot();
    assert!(scene_snapshot.objects.len() >= 100, "the Nakagin scene_snapshot must be the large document: {} objects", scene_snapshot.objects.len());
    let nested = scene_snapshot.objects.iter().find(|object| !object.vortices.is_empty()).expect("Nakagin objects carry vortices").clone();
    let view = hosted(vec![request(&section_key("objects"), Some(true), 0, 10), request(&nested_key("objects", &nested.id), Some(true), 0, 8)]);
    let json = panel(&scene_snapshot, &view);
    let tree = tree_of(&json);

    let section = node_at(&tree, &section_key("objects")).expect("the objects section");
    assert_eq!(window_of(section), (scene_snapshot.objects.len(), 0), "the section reports the WHOLE document, however little of it is built: {section}");
    let built = child_keys(section);
    assert_eq!(built.len(), 10, "exactly the ten rows the host asked for: {built:?}");
    let expected: Vec<String> = scene_snapshot.objects.iter().take(10).map(|object| object.id.clone()).collect();
    assert_eq!(built, expected, "keyed by the raw object id, in document order");

    let group = node_at(&tree, &nested.id).expect("the opened object row");
    assert_eq!(window_of(group).0, nested.vortices.len(), "the nested vortex container stamps its own total too: {group}");
    assert!(child_keys(group).len() <= nested.vortices.len().min(8), "and materialises no more than its slice: {group}");

    for suffix in ["references", "target-volumes", "attractions"] {
        let closed = node_at(&tree, &section_key(suffix)).expect("every section is assembled");
        assert!(closed["component"]["window"]["total"].as_u64().is_some() || fixture_section_len(&scene_snapshot, suffix) == 0, "section {suffix} publishes its extent: {closed}");
    }

    assert!(!json.contains(".more"), "no continuation row survives anywhere: {json}");
    assert!(!json.contains("\"+"), "and no `+N` label either: {json}");
}

fn fixture_section_len(scene_snapshot: &Puzzle3dSceneSnapshot, suffix: &str) -> usize {
    match suffix {
        "references" => scene_snapshot.references.len(),
        "target-volumes" => scene_snapshot.target_volumes.len(),
        _ => scene_snapshot.attractions.len(),
    }
}

/// 🪟️ A closed container costs one stamped `total` and nothing else — that is what makes a document
/// with thousands of entities cheap to paint, and what the host's expand arrow reads.
#[test]
fn a_closed_container_stamps_its_total_and_materialises_no_child() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let scene_snapshot = scaled_fixture(40, 3);
    let view = hosted(vec![request(&section_key("objects"), Some(false), 0, 64)]);
    let tree = tree_of(&panel(&scene_snapshot, &view));
    let section = node_at(&tree, &section_key("objects")).expect("the objects section");
    assert_eq!(window_of(section), (40, 0), "a closed section still reports everything it owns: {section}");
    assert!(child_keys(section).is_empty(), "and materialises none of it: {section}");

    let open = hosted(vec![request(&section_key("objects"), Some(true), 0, 4)]);
    let tree = tree_of(&panel(&scene_snapshot, &open));
    let row = node_at(&tree, "object-0").expect("the first object row");
    assert_eq!(window_of(row), (3, 0), "a folded object row still reports its vortices: {row}");
    assert!(child_keys(row).is_empty(), "and builds none of them: {row}");
}

/// 🪟️ Scrolling: the host names the container and the slice, and exactly that slice is materialised —
/// keyed by the raw entity id, never renumbered by the offset.
#[test]
fn a_tree_window_request_materialises_exactly_its_slice() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let scene_snapshot = scaled_fixture(200, 4);
    let view = hosted(vec![request(&section_key("objects"), Some(true), 120, 6)]);
    let tree = tree_of(&panel(&scene_snapshot, &view));
    let section = node_at(&tree, &section_key("objects")).expect("the objects section");
    assert_eq!(window_of(section), (200, 120), "the section reports all 200 objects and that the slice starts at 120: {section}");
    let expected: Vec<String> = (120..126).map(|index| format!("object-{index}")).collect();
    assert_eq!(child_keys(section), expected, "exactly entries [120, 126) are built: {section}");

    let nested = hosted(vec![request(&section_key("objects"), Some(true), 0, 2), request(&nested_key("objects", "object-1"), Some(true), 2, 2)]);
    let tree = tree_of(&panel(&scene_snapshot, &nested));
    let row = node_at(&tree, "object-1").expect("the second object row");
    assert_eq!(window_of(row), (4, 2), "the object reports all four vortices and the slice start: {row}");
    assert_eq!(child_keys(row), vec!["object-1:vortex-2".to_string(), "object-1:vortex-3".to_string()], "exactly entries [2, 4) are built: {row}");
}

/// 🕹️ A pick row carries NO argument map: it declares its `granularity`, and the ONE
/// `interactionSelect` the tree root binds turns a click on the row's raw id into a pick. That is the
/// whole argument-arena law — a document of any size costs the arena one binding, where 180 per-row
/// argument maps refused at the eleventh object (wave B44 §6.2, `outliner entityRows=0`).
#[test]
fn every_row_is_a_domain_pick_target_and_only_the_tree_binds_the_pick() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut scene_snapshot = scaled_fixture(2, 2);
    scene_snapshot.references.push(Puzzle3dReference {
        id: "reference-1".into(),
        source: semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dReferenceSource { url: "/reference/plan.png".into(), media_kind: Some("image".into()) },
        ..Default::default()
    });
    scene_snapshot.target_volumes.push(Puzzle3dTargetVolume { id: "volume-1".into(), origin: [0.0, 0.0, 0.0], orientation: None, scale: None, hidden: false, locked: false });
    scene_snapshot.attractions.push(Puzzle3dAttraction { id: "attraction-1".into(), attracting: "object-0".into(), attracted: "object-1".into(), ..Default::default() });
    let view = hosted(vec![
        request(&section_key("objects"), Some(true), 0, 8),
        request(&nested_key("objects", "object-0"), Some(true), 0, 8),
        request(&section_key("references"), Some(true), 0, 8),
        request(&section_key("target-volumes"), Some(true), 0, 8),
        request(&section_key("attractions"), Some(true), 0, 8),
    ]);
    let json = panel(&scene_snapshot, &view);
    let tree = tree_of(&json);

    let root_bindings = tree["bindings"].to_string();
    assert!(root_bindings.contains(semio_plugin::INTERACTION_SELECT_ACTION_ID), "the tree itself binds the pick: {root_bindings}");
    assert_eq!(root_bindings.matches(semio_plugin::INTERACTION_SELECT_ACTION_ID).count(), 1, "exactly ONE tree-level pick binding: {root_bindings}");
    assert!(json.contains(PUZZLE3D_INTERACTION_DOMAIN), "and it names this app's interaction domain: {json}");

    for (key, granularity) in [
        ("object-0", PUZZLE3D_GRANULARITY_OBJECT),
        ("object-0:vortex-0", PUZZLE3D_GRANULARITY_VORTEX),
        ("reference-1", PUZZLE3D_GRANULARITY_REFERENCE),
        ("volume-1", PUZZLE3D_GRANULARITY_TARGET_VOLUME),
        ("attraction-1", PUZZLE3D_GRANULARITY_ATTRACTION),
    ] {
        let row = node_at(&tree, key).unwrap_or_else(|| panic!("row {key} exists: {tree}"));
        assert_eq!(row["component"]["granularity"].as_str(), Some(granularity), "row {key} declares the granularity it picks at: {row}");
        assert!(row["bindings"].as_array().is_none_or(|bindings| bindings.is_empty()), "a pick row authors no activation binding of its own: {row}");
    }

    for key in ["object-0", "reference-1", "volume-1"] {
        let row = node_at(&tree, key).expect("the flagged row");
        assert_eq!(row["component"]["rowActions"].as_array().map(Vec::len), Some(2), "row {key} keeps its hide/lock row actions: {row}");
    }
}

/// 🏠️ The first paint has no host state at all: the author defaults decide what is open and the shared
/// viewport budget decides how much of it is built, so a flagship document still paints about one
/// viewport of rows and stops — without ever truncating what the sections REPORT.
#[test]
fn the_first_paint_draws_one_viewport_and_still_reports_the_whole_document() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let scene_snapshot = nakagin_scene_snapshot();
    let json = first_paint(&scene_snapshot);
    let tree = tree_of(&json);
    let section = node_at(&tree, &section_key("objects")).expect("the objects section");
    assert_eq!(window_of(section).0, scene_snapshot.objects.len(), "the cold section still reports every object: {section}");
    let built = child_keys(section).len();
    assert!(built > 0, "the objects section opens by author default and must build rows: {section}");
    assert!(built <= semio_plugin::TREE_WINDOW_DEFAULT_ROWS as usize, "the cold paint stays inside one viewport budget, built {built}");
    for suffix in ["references", "target-volumes", "attractions"] {
        let folded = node_at(&tree, &section_key(suffix)).expect("every section is assembled");
        assert!(child_keys(folded).is_empty(), "section {suffix} is folded by author default and builds nothing: {folded}");
    }
    assert!(!json.contains(".more"), "the cold paint invents no continuation row: {json}");
    assert!(!json.contains("\"+"), "and no `+N` label: {json}");
}

/// 🧾️ Every node record one projected body spends — the tree root, every section, every group row and
/// every leaf row counts once, exactly as `SurfaceReconcileLimits::max_nodes` counts them.
fn node_records(node: &serde_json::Value) -> usize {
    1 + node["children"].as_array().map_or(0, |children| children.iter().map(node_records).sum::<usize>())
}

/// 🔑️ Every node key in one body. A windowed container is addressed by its authored key, so two
/// containers (or two rows) sharing one key inside a body make the host's `TreeWindowRequest`
/// ambiguous — the SDK refuses it.
fn node_keys(node: &serde_json::Value, keys: &mut Vec<String>) {
    if let Some(key) = node["key"].as_str() {
        keys.push(key.to_string());
    }
    for child in node["children"].as_array().into_iter().flatten() {
        node_keys(child, keys);
    }
}

/// 🧾️ THE whole-document law: one container holds more than a whole `UI_DOCUMENT_NODES` arena of
/// entries AND every other container is open at once, each asking for more rows than the arena could
/// ever hold. Per-container clamps alone do not save this body — only the body-wide node ledger does
/// (`TreeWindows::nodes_remaining`, SDK `🔖️PanelWindowing`). Every container must still stamp its FULL
/// total, the whole projected body must fit inside `UI_DOCUMENT_NODES` records, and nothing may be
/// closed off with a `+N`.
#[test]
fn a_whole_open_document_stamps_every_total_and_stays_inside_the_body_node_ceiling() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let mut scene_snapshot = scaled_fixture(ui::UI_DOCUMENT_NODES + 72, 6);
    for index in 0..40 {
        scene_snapshot.references.push(Puzzle3dReference {
            id: format!("reference-{index}"),
            source: semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dReferenceSource { url: format!("/reference/plan-{index}.png"), media_kind: Some("image".into()) },
            ..Default::default()
        });
        scene_snapshot.target_volumes.push(Puzzle3dTargetVolume { id: format!("volume-{index}"), origin: [0.0, 0.0, 0.0], orientation: None, scale: None, hidden: false, locked: false });
        scene_snapshot.attractions.push(Puzzle3dAttraction { id: format!("attraction-{index}"), attracting: "object-0".into(), attracted: "object-1".into(), ..Default::default() });
    }
    assert!(scene_snapshot.objects.len() > ui::UI_DOCUMENT_NODES, "one container must hold more than the whole node arena: {}", scene_snapshot.objects.len());

    let mut requests = vec![
        request(&section_key("objects"), Some(true), 0, 512),
        request(&section_key("references"), Some(true), 0, 512),
        request(&section_key("target-volumes"), Some(true), 0, 512),
        request(&section_key("attractions"), Some(true), 0, 512),
    ];
    requests.extend((0..24).map(|index| request(&nested_key("objects", &format!("object-{index}")), Some(true), 0, 512)));
    let json = panel(&scene_snapshot, &hosted(requests));
    let tree = tree_of(&json);

    for (suffix, total) in [
        ("objects", scene_snapshot.objects.len()),
        ("references", scene_snapshot.references.len()),
        ("target-volumes", scene_snapshot.target_volumes.len()),
        ("attractions", scene_snapshot.attractions.len()),
    ] {
        let section = node_at(&tree, &section_key(suffix)).unwrap_or_else(|| panic!("section {suffix} is assembled: {tree}"));
        assert_eq!(window_of(section).0, total, "section {suffix} stamps its FULL total however few rows it could afford: {section}");
    }

    let records = node_records(&tree);
    assert!(records <= ui::UI_DOCUMENT_NODES, "the whole open document must reconcile inside one surface arena, spent {records} of {}", ui::UI_DOCUMENT_NODES);

    let mut keys = Vec::new();
    node_keys(&tree, &mut keys);
    let mut unique = keys.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), keys.len(), "every node key in this body is unique ({} of {} distinct)", unique.len(), keys.len());

    assert!(!json.contains(".more"), "no continuation row closes an exhausted container: {json}");
    assert!(!json.contains("\"+"), "and no `+N` label either: {json}");
}
//#endregion 🪟️WindowLaws

/// 🔁️ One row action flattened to `(flag, value)`: the action names only its set-verb (`setSelectionHidden` →
/// `hidden`), and the row's ONE target carries the value that verb sets (`🎮️commands/🔖️set-selection-flag/🦀️.rs`).
fn flag_binding(row_action: &ui::RowAction, target: Option<&ui::RowTarget>) -> (String, bool) {
    let flag = match row_action.verb.as_str() {
        "setSelectionHidden" => "hidden",
        "setSelectionLocked" => "locked",
        verb => panic!("a hide/lock row action must name a set-verb, not {verb}"),
    };
    let Some(args) = target.and_then(|target| target.args.as_ref()) else {
        panic!("a hide/lock row must carry a target with its set-verb's value");
    };
    let mut value = None;
    let mut cursor = args.iter();
    while let Some((key, entry)) = cursor.advance() {
        if let (true, UiValue::Bool(bit)) = (key.as_str() == flag, entry) {
            value = Some(*bit);
        }
    }
    (flag.to_string(), value.expect("a hide/lock row target must carry an explicit value"))
}

/// 🔁️ Every hide/lock row action of one built tree, keyed by its row.
fn flag_bindings(node: &BuiltNode, rows: &mut Vec<(String, String, bool)>) {
    if let ui::Component::TreeItem(props) = &node.component {
        for row_action in props.row_actions.iter() {
            let (flag, value) = flag_binding(row_action, props.target.as_ref());
            rows.push((node.key.as_str().to_string(), flag, value));
        }
    }
    for child in node.children.iter() {
        flag_bindings(child, rows);
    }
}

fn opened_everywhere() -> ViewModel {
    hosted(vec![
        request(&section_key("objects"), Some(true), 0, 8),
        request(&section_key("references"), Some(true), 0, 8),
        request(&section_key("target-volumes"), Some(true), 0, 8),
    ])
}

/// 🙈️ The outliner's inline hide/lock toggles must ASK FOR THE INVERSE of the row's current flag —
/// `📓️2026-09-09-user-feature-checklist.md` §17/summary #8: `flag_args` hardcoded `value: true`, so
/// "Show"/"Unlock" re-sent the state the row was already in and an outliner-hidden object could never
/// be un-hidden from the row that hid it. Asserted for all three row kinds that carry the toggles
/// (object / reference / target volume) in both states, so a regression in any one of them fails.
#[test]
fn outliner_hide_and_lock_rows_dispatch_the_inverse_of_the_current_flag() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let view = opened_everywhere();
    for flagged in [false, true] {
        drain_retired_ui_owners();
        let mut scene_snapshot = empty_scene_snapshot();
        scene_snapshot.objects.push(Puzzle3dObject { representation_id: None, anchor: Default::default(),
            id: "object-1".into(),
            label: None,
            object_kind: Some("Object".into()),
            origin: [0.0, 0.0, 0.0],
            orientation: None,
            scale: None,
            mesh_url: None,
            vortices: Vec::new(),
            hidden: flagged,
            locked: flagged,
        });
        scene_snapshot.references.push(Puzzle3dReference {
            id: "reference-1".into(),
            source: semio_s_artifact_puzzle_3d_editor_snapshot::Puzzle3dReferenceSource { url: "/reference/plan.png".into(), media_kind: Some("image".into()) },
            hidden: flagged,
            locked: flagged,
            ..Default::default()
        });
        scene_snapshot.target_volumes.push(Puzzle3dTargetVolume { id: "volume-1".into(), origin: [0.0, 0.0, 0.0], orientation: None, scale: None, hidden: flagged, locked: flagged });
        let page = render(&scene_snapshot, native(), &TreeWindows::for_body(&view, BODY_KEY)).expect("a three-row outliner tree must be admitted");
        let mut rows = Vec::new();
        flag_bindings(&page, &mut rows);
        assert_eq!(rows.len(), 6, "one hide plus one lock row action per object/reference/target-volume row: {rows:?}");
        for (key, flag, value) in &rows {
            assert_eq!(*value, !flagged, "row {key}'s {flag} toggle must ask for {} while the row is {flagged}", !flagged);
        }
        for expected in ["object-1", "reference-1", "volume-1"] {
            assert_eq!(rows.iter().filter(|(key, _, _)| key == expected).count(), 2, "row {expected} lost a hide/lock action: {rows:?}");
        }
        drop(page);
    }
    drain_retired_ui_owners();
}

/// 🔁️ The checklist's own QA, closed as a loop: hide an object through the outliner's inline row
/// action, re-render, then UN-hide it through the SAME row — for `hidden` and for `locked`. The
/// sibling law above pins one render's args; this one pins that feeding those args to the reducer the
/// row names (`setSelectionHidden`/`setSelectionLocked`'s explicit `{entity, ids}` path, i.e.
/// [`selection_flag_mutations`]) and re-rendering yields the OPPOSITE request, so the second
/// click undoes the first. With the old hardcoded `value: true` the row asked for `true` on both
/// passes and the object could never come back.
///
/// [`selection_flag_mutations`]: crate::editor::puzzle3d::commands::set_selection_flag::selection_flag_mutations
#[test]
fn an_outliner_flag_row_undoes_itself_on_the_second_click() {
    let _arena = semio_ui_contract_values::testkit::UiArenaFixture::new();
    let view = opened_everywhere();
    let mut scene_snapshot = empty_scene_snapshot();
    scene_snapshot.objects.push(Puzzle3dObject { representation_id: None, anchor: Default::default(),
        id: "object-1".into(),
        label: None,
        object_kind: Some("Object".into()),
        origin: [0.0, 0.0, 0.0],
        orientation: None,
        scale: None,
        mesh_url: None,
        vortices: Vec::new(),
        hidden: false,
        locked: false,
    });
    let requested = |scene_snapshot: &Puzzle3dSceneSnapshot, flag: &str| {
        drain_retired_ui_owners();
        let page = render(scene_snapshot, native(), &TreeWindows::for_body(&view, BODY_KEY)).expect("a one-row outliner tree must be admitted");
        let mut rows = Vec::new();
        flag_bindings(&page, &mut rows);
        let value = rows.iter().find(|(key, rendered, _)| key == "object-1" && rendered == flag).map(|(_, _, value)| *value).unwrap_or_else(|| panic!("the outliner row must offer a {flag} toggle: {rows:?}"));
        drop(page);
        value
    };
    let state = |scene_snapshot: &Puzzle3dSceneSnapshot, flag: &str| {
        let object = scene_snapshot.objects.first().expect("the one object survives every flag write");
        if flag == "locked" {
            object.locked
        } else {
            object.hidden
        }
    };
    for flag in ["hidden", "locked"] {
        for expected in [true, false] {
            let asked = requested(&scene_snapshot, flag);
            assert_eq!(asked, expected, "the outliner's {flag} row must ask for {expected} while the object is {}", !expected);
            let mut document = semio_s_artifact_puzzle_3d_editor_snapshot::puzzle3d_snapshot_from_host_snapshot(&scene_snapshot).expect("the one-object fixture admits");
            for mutation in semio_s_artifact_puzzle_3d_commands_document::set_selection_flag::selection_flag_mutations(&document.clone(), "object", &["object-1".to_string()], flag, asked) {
                semio_s_artifact_puzzle_3d_mutations::apply_puzzle3d_mutation(&mut document, &mutation).expect("the flag kind applies");
            }
            scene_snapshot = semio_s_artifact_puzzle_3d_editor_snapshot::puzzle3d_scene_snapshot_from_document(&document);
            assert_eq!(state(&scene_snapshot, flag), expected, "clicking the outliner's own {flag} row must reach {expected}");
        }
    }
    drain_retired_ui_owners();
}
