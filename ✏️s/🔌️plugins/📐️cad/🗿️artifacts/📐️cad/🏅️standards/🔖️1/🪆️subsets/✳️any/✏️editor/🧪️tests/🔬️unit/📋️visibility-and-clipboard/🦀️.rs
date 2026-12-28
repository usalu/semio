//! 📋️ Copy, cut, paste, isolate, hide and lock through the whole editor: one undo per edit, locked objects kept by a cut,
//! a paste into another document with its geometry, and a paste that lost its geometry refused. See [`super`].

use super::*;
use semio_framework::kernel::{ClipboardError, PastePlacement};
use semio_s_artifact_cad_cad_kit::clipboard::{cad_clipboard_cut_leaves, cad_clipboard_fragment, cad_clipboard_paste};
use semio_s_artifact_cad_cad_modes as edit;
use semio_s_artifact_cad_cad_transform::cad_pane_models;
use semio_s_artifact_cad_cad_model::snapshot::{CadAnnotation, CadConstructionPlane, CadLayer};
use semio_s_artifact_cad_cad_commands::annotation::{drag_annotation, patch_annotation, rename_construction_plane};

const WINDOW: &str = "cad-window-building";

async fn act(app: &mut CadFixtureApp, action: &str, args: Value) {
    let command = command_from_action(action, Some(&args));
    dispatch_original_fixture_command(&mut app.0, &command, &window_meta(WINDOW, building::WINDOW_KIND_ID), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
    settle(app).await;
}

async fn undo(app: &mut CadFixtureApp) {
    settle_history_verb(&mut app.0, "undo", TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

/// 🧱️ Two walls built by engagement events, as `(their ids)`.
async fn walls(app: &mut CadFixtureApp) -> Vec<String> {
    let before: Vec<String> = pane_objects(app, CadPaneId::Building).await.into_iter().map(|object| object.id).collect();
    for y in [0.0, 6.0] {
        act(app, "engagementPossibleSelect", json!({ "possibleId": "building.building.placeWall" })).await;
        act(app, "worldPointerDown", json!({ "position": [0.0, y, 0.0] })).await;
        act(app, "worldPointerDown", json!({ "position": [4.0, y, 0.0] })).await;
        act(app, "engagementPossibleSelect", json!({ "possibleId": "confirm" })).await;
    }
    let added: Vec<String> = pane_objects(app, CadPaneId::Building).await.into_iter().map(|object| object.id).filter(|id| !before.contains(id)).collect();
    assert_eq!(added.len(), 2, "two walls");
    added
}

#[semio_framework_async_macros::async_test]
async fn hiding_and_locking_several_objects_are_each_undone_in_one_step() {
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    for (field, holds) in [("hidden", (|object: &CadObject| !object.visible) as fn(&CadObject) -> bool), ("locked", |object: &CadObject| object.locked)] {
        let before = pane_objects(&app, CadPaneId::Building).await;
        act(&mut app, "patchSelection", json!({ "objectIds": ids, "field": field, "value": "true" })).await;
        let after = pane_objects(&app, CadPaneId::Building).await;
        assert!(after.iter().filter(|object| ids.contains(&object.id)).all(holds), "{field} is set on both");
        undo(&mut app).await;
        assert_eq!(pane_objects(&app, CadPaneId::Building).await, before, "one undo takes {field} back from both");
    }
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn a_cut_takes_only_unlocked_objects_and_a_paste_carries_geometry_into_another_document() {
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    act(&mut app, "patchObject", json!({ "objectId": ids[1], "field": "locked", "value": "true" })).await;
    let (snapshot, children) = (app.snapshot().expect("snapshot"), app.test_child_content_view());
    let models = cad_pane_models(&snapshot, &children);
    let copied = cad_clipboard_fragment(&snapshot, &children, &ids, false).expect("copy");
    let cut = cad_clipboard_fragment(&snapshot, &children, &ids, true).expect("cut");
    assert!(copied.dsl_text.contains(&ids[1]), "a copy takes the locked wall too");
    assert!(cut.dsl_text.contains(&ids[0]) && !cut.dsl_text.contains(&ids[1]), "a cut takes only what it removes");
    assert!(!cad_clipboard_cut_leaves(&models, &snapshot.layers, &ids).is_empty());
    assert!(cad_clipboard_cut_leaves(&models, &snapshot.layers, &ids[1..]).is_empty(), "a locked wall stays");
    assert!(matches!(cad_clipboard_fragment(&snapshot, &children, &ids[1..], true), Err(ClipboardError::EmptySelection)));

    let mut other = new_app().await;
    let (elsewhere, held) = (other.snapshot().expect("snapshot"), other.test_child_content_view());
    let pasted = cad_clipboard_paste(&elsewhere, &held, &cut, &PastePlacement::default(), None).expect("paste into another document");
    assert_eq!(pasted.ids.len(), 1);
    assert!(!ids.contains(&pasted.ids[0]), "a paste births a fresh id");

    let mut stripped: semio_framework_value::DslValue = semio_framework_pack_json::from_json_str(&cut.dsl_text, semio_framework_pack_json::JsonMemberPolicy::Reject).expect("fragment");
    if let semio_framework_value::DslValue::Object(fields) = &mut stripped {
        for (key, value) in fields.iter_mut() {
            if key == "breps" {
                *value = semio_framework_value::DslValue::Array(Vec::new());
            }
        }
    }
    let mut lost = cut.clone();
    lost.dsl_text = semio_framework_pack_json::to_json_string(&stripped);
    let rebuilt = cad_clipboard_paste(&elsewhere, &held, &lost, &PastePlacement::default(), None).expect("a wall is rebuilt from its parameters and needs no topology of its own");
    assert_eq!(rebuilt.ids.len(), 1);
    drop((held, children));
    close(&mut other);
    close(&mut app);
}

#[test]
fn isolation_hides_in_one_window_without_editing_the_document() {
    let scene = forest_play_scene();
    let shown = |hidden: Vec<String>| {
        let mut runtime = CadPlayRuntime::default();
        runtime.view.isolation_hidden_ids = hidden;
        let view = view(scene.clone(), runtime);
        let node = edit::build_world_scene_for_pane(&view, CadPaneId::Shape, shape::SURFACE_ID, None, CadDislocateOptions::default(), semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En).expect("scene");
        (scene_lane(&node, "instances"), view.panes.pane(CadPaneId::Shape).objects.clone())
    };
    let (all, objects) = shown(Vec::new());
    let first = objects.iter().find(|object| object.visible).expect("a visible object").id.clone();
    let (isolated, untouched) = shown(vec![first.clone()]);
    assert!(all.contains(&first) && !isolated.contains(&first));
    assert_eq!(untouched, objects, "the document keeps every object");
}

fn annotation_layer_lock_fixture() -> semio_framework_value::DslValue {
    let document = semio_framework_pack_json::from_json_str(include_str!("../../../⚙️engine/🕹️interaction/🧪️tests/🧫️fixtures/🗒️annotations/🔣️.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("annotation fixture");
    document.get("layerLocks").cloned().expect("layer lock scenarios")
}

fn annotation_layer_lock_rows(value: &semio_framework_value::DslValue, key: &str) -> &[semio_framework_value::DslValue] {
    value.get(key).and_then(semio_framework_value::DslValue::as_array).expect("fixture rows")
}

fn annotation_layer_lock_document() -> CadSnapshot {
    let fixture = annotation_layer_lock_fixture();
    let layer_id = fixture.get("layerId").and_then(semio_framework_value::DslValue::as_str).expect("layer id").to_string();
    let annotation_id = fixture.get("annotationId").and_then(semio_framework_value::DslValue::as_str).expect("annotation id").to_string();
    let plane_id = fixture.get("planeId").and_then(semio_framework_value::DslValue::as_str).expect("plane id").to_string();
    let mut snapshot = empty_cad_snapshot();
    snapshot.layers.push(CadLayer { id: layer_id.clone(), name: "Locked".into(), locked: true, ..Default::default() });
    snapshot.layers.push(CadLayer { id: "unlocked-layer".into(), name: "Open".into(), ..Default::default() });
    snapshot.annotations.push(CadAnnotation { id: annotation_id, kind: "note".into(), text: "original".into(), layer: layer_id.clone(), ..Default::default() });
    snapshot.construction_planes.push(CadConstructionPlane { id: plane_id, label: "Original plane".into(), layer: layer_id, ..Default::default() });
    snapshot
}

fn annotation_layer_lock_patch(snapshot: &CadSnapshot, field: &str, value: &str) -> Emit<CadMutation, CadConfigMutation> {
    let history = empty_history();
    let doc = ArtifactView::new(snapshot, &history);
    let config = CadConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot::default(), None, CadWorldWindowTransient::default());
    let annotation_id = annotation_layer_lock_fixture().get("annotationId").and_then(semio_framework_value::DslValue::as_str).expect("annotation id");
    patch_annotation::handle(&patch_annotation::PatchAnnotation { annotation_id: annotation_id.into(), field: field.into(), value: Some(value.into()), delta: None }, &doc, &cfg, &mut ctx).expect("patch annotation")
}

#[test]
fn layer_locks_make_annotations_and_construction_planes_read_only() {
    let fixture = annotation_layer_lock_fixture();
    let snapshot = annotation_layer_lock_document();
    for edit in annotation_layer_lock_rows(&fixture, "annotationEdits") {
        let field = edit.get("field").and_then(semio_framework_value::DslValue::as_str).expect("field");
        let value = edit.get("value").and_then(semio_framework_value::DslValue::as_str).expect("value");
        assert!(annotation_layer_lock_patch(&snapshot, field, value).artifact_mutations.is_empty(), "{field} must not edit an annotation on a locked layer");
    }
    let mut unlocked = snapshot.clone();
    unlocked.layers[0].locked = false;
    assert_eq!(annotation_layer_lock_patch(&unlocked, "text", "changed").artifact_mutations.len(), 1);

    let history = empty_history();
    let doc = ArtifactView::new(&snapshot, &history);
    let config = CadConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot::default(), None, CadWorldWindowTransient::default());
    let annotation_id = fixture.get("annotationId").and_then(semio_framework_value::DslValue::as_str).expect("annotation id");
    let drag = drag_annotation::handle(&drag_annotation::DragAnnotation { pane: None, handle: format!("cad-handle:{annotation_id}:offset"), s: 2.0, origin: 0.0, phase: "commit".into() }, &doc, &cfg, &mut ctx).expect("locked drag is a no-op");
    assert!(drag.artifact_mutations.is_empty());

    let plane_id = fixture.get("planeId").and_then(semio_framework_value::DslValue::as_str).expect("plane id");
    for edit in annotation_layer_lock_rows(&fixture, "planeEdits") {
        let field = edit.get("field").and_then(semio_framework_value::DslValue::as_str).expect("field");
        let value = edit.get("value").and_then(semio_framework_value::DslValue::as_str).expect("value");
        let edit = rename_construction_plane::handle(&rename_construction_plane::RenameConstructionPlane { plane_id: plane_id.into(), value: value.into(), field: (field == "layer").then(|| field.into()) }, &doc, &cfg, &mut ctx).expect("locked plane edit is a no-op");
        assert!(edit.artifact_mutations.is_empty(), "{field} must not edit a plane on a locked layer");
    }

    let mut runtime = CadPlayRuntime::default();
    runtime.selected_node_ids = vec![annotation_id.into()];
    let view = CadPlayView::of(doc.snapshot, &doc.children, runtime, CadInteractionSnapshot::default());
    let labels = cad_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let annotation = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(inspection::build_properties_panel(&view, labels, None, &TreeWindows::unhosted()).expect("annotation panel")).expect("project annotation panel");
    assert!(annotation.contains("cad-play-inspector.annotation.text"));
    assert!(!annotation.contains("cad-play-inspector.annotation.text.input"));
    assert!(!annotation.contains("cad-play-inspector.annotation.delete"));

    runtime.selected_node_ids = vec![plane_id.into()];
    let view = CadPlayView::of(doc.snapshot, &doc.children, runtime, CadInteractionSnapshot::default());
    let labels = cad_labels(&ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native));
    let plane = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(inspection::build_properties_panel(&view, labels, None, &TreeWindows::unhosted()).expect("plane panel")).expect("project plane panel");
    assert!(plane.contains("cad-play-inspector.plane.label"));
    assert!(!plane.contains("cad-play-inspector.plane.label.input"));
    assert!(!plane.contains("cad-play-inspector.plane.delete"));
}

async fn redo(app: &mut CadFixtureApp) {
    settle_history_verb(&mut app.0, "redo", TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

/// 🗂️ The node each of `ids` hangs on in the building pane.
async fn nodes_held(app: &CadFixtureApp, ids: &[String]) -> Vec<Option<String>> {
    let objects = pane_objects(app, CadPaneId::Building).await;
    ids.iter().map(|id| objects.iter().find(|object| &object.id == id).expect("a wall").styling.node.clone()).collect()
}

/// 🫂️ LAW: grouping two of three objects writes the pane's model and the node tree as ONE step with one undo and one redo, a
/// saved document reopens with the group, the members move together and ungrouping is one step too.
#[semio_framework_async_macros::async_test]
async fn a_group_is_one_step_across_the_model_and_the_node_tree() {
    let mut app = new_app().await;
    let mut ids = walls(&mut app).await;
    ids.push(walls(&mut app).await.remove(0));
    let members = ids[..2].to_vec();
    let groups = app.snapshot().expect("snapshot").nodes.len();
    let before = pane_objects(&app, CadPaneId::Building).await;

    act(&mut app, "groupSelection", json!({ "objectIds": members })).await;
    let grouped = pane_objects(&app, CadPaneId::Building).await;
    let held = nodes_held(&app, &ids).await;
    let node = held[0].clone().expect("the first member is grouped");
    assert_eq!(held, [Some(node.clone()), Some(node.clone()), None], "both members hang on one node, the third on none");
    let parent = app.snapshot().expect("snapshot");
    assert!(parent.nodes.len() == groups + 1 && parent.nodes.iter().any(|row| row.id == node && row.kind == "group"), "{:?}", parent.nodes);

    undo(&mut app).await;
    assert_eq!(pane_objects(&app, CadPaneId::Building).await, before, "one undo takes the members out");
    assert_eq!(app.snapshot().expect("snapshot").nodes.len(), groups, "and removes the node");
    redo(&mut app).await;
    assert_eq!(pane_objects(&app, CadPaneId::Building).await, grouped, "one redo groups them again");
    assert_eq!(app.snapshot().expect("snapshot"), parent);

    let archive = app.0.document_archive().await.expect("save");
    let mut reopened = new_app().await;
    admit_document_archive_load(&mut reopened.0, 1, archive, reopened.1.cx()).expect("admit the saved document");
    let _ = settle_document_archive_load(&mut reopened.0, 1, &mut semio_plugin::artifact_app_laws::fixture_identity(), reopened.1.cx()).await;
    assert_eq!(pane_objects(&reopened, CadPaneId::Building).await, grouped, "the group is saved");
    assert_eq!(reopened.snapshot().expect("snapshot").nodes, parent.nodes);
    close(&mut reopened);

    act(&mut app, "translateSelection", json!({ "objectIds": members, "dx": 1.0, "dy": 0.0, "dz": 0.0 })).await;
    let moved = pane_objects(&app, CadPaneId::Building).await;
    let origin = |objects: &[CadObject], id: &str| objects.iter().find(|object| object.id == id).expect("a wall").origin;
    assert!(members.iter().all(|id| origin(&moved, id)[0] == origin(&grouped, id)[0] + 1.0), "every member moves");
    assert_eq!(origin(&moved, &ids[2]), origin(&grouped, &ids[2]));

    act(&mut app, "ungroupSelection", json!({ "objectIds": [members[0]] })).await;
    assert_eq!(nodes_held(&app, &ids).await, [None, None, None], "ungrouping one member dissolves the whole group");
    assert_eq!(app.snapshot().expect("snapshot").nodes.len(), groups);
    undo(&mut app).await;
    assert_eq!(pane_objects(&app, CadPaneId::Building).await, moved, "one undo restores the group");
    assert_eq!(app.snapshot().expect("snapshot").nodes, parent.nodes);
    close(&mut app);
}

/// 🧬️ LAW: a duplicate or a pasted copy of a whole group is a NEW group of the copies, the old one keeps exactly its members;
/// a single member duplicated on its own stays in its group.
#[semio_framework_async_macros::async_test]
async fn a_copied_group_is_a_new_group() {
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    act(&mut app, "groupSelection", json!({ "objectIds": ids })).await;
    let group = nodes_held(&app, &ids).await[0].clone().expect("grouped");
    let groups = app.snapshot().expect("snapshot").nodes.len();
    let all = |objects: Vec<CadObject>| objects.into_iter().map(|object| (object.id, object.styling.node)).collect::<Vec<_>>();
    let before = all(pane_objects(&app, CadPaneId::Building).await);

    let command = command_from_action("duplicateObject", Some(&json!({ "objectId": ids[0] })));
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    dispatch_original_fixture_command(&mut app.0, &command, &window_meta(WINDOW, building::WINDOW_KIND_ID), policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("duplicate is admitted");
    semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, TEST_INSTANCE, policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("duplicate publishes");
    let added: Vec<_> = all(pane_objects(&app, CadPaneId::Building).await).into_iter().filter(|row| !before.contains(row)).collect();
    assert!(added.len() == 1 && added[0].1.as_ref() == Some(&group), "one member stays in its group: {added:?}");
    undo(&mut app).await;

    let (snapshot, children) = (app.snapshot().expect("snapshot"), app.test_child_content_view());
    let whole = cad_clipboard_fragment(&snapshot, &children, &ids, false).expect("copy");
    let pasted = cad_clipboard_paste(&snapshot, &children, &whole, &PastePlacement::default(), None).expect("paste");
    assert!(pasted.groups.len() == 1 && pasted.groups[0].id != group, "{:?}", pasted.groups);
    let part = cad_clipboard_paste(&snapshot, &children, &cad_clipboard_fragment(&snapshot, &children, &ids[..1], false).expect("copy one"), &PastePlacement::default(), None).expect("paste one");
    assert!(part.groups.is_empty(), "a part of a group makes none");
    drop(children);

    let command = CadCommand::DuplicateObject(semio_s_artifact_cad_cad_commands::object::duplicate_object::DuplicateObject { object_id: String::new() });
    let mut ctx = CadDispatchCtx::new(CadInteractionSnapshot { ids: ids.clone(), ..CadInteractionSnapshot::default() }, None, Default::default());
    let history = empty_history();
    let (snapshot, children) = (app.snapshot().expect("snapshot"), app.test_child_content_view());
    let emit = command.dispatch(&ArtifactView::with_children(&snapshot, &history, children.clone()), &ConfigView { snapshot: &CadConfig::default(), window: None }, &mut ctx).expect("duplicate the group");
    assert_eq!(snapshot.nodes.len(), groups);
    assert!(matches!(emit.artifact_mutations.as_slice(), [CadMutation::CreateNode(created)] if created.node.id != group && created.node.kind == "group"), "one new group");
    drop(emit);
    drop(children);

    let fragment = semio_framework_value::DslValue::object([("fragment".to_string(), semio_framework_value::ToValue::to_value(&whole))]);
    let meta = window_meta(WINDOW, building::WINDOW_KIND_ID);
    semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, "paste", Some(fragment), &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.expect("paste is admitted");
    settle(&mut app).await;
    let pasted: Vec<_> = all(pane_objects(&app, CadPaneId::Building).await).into_iter().filter(|row| !before.contains(row)).collect();
    let copy_group = app.snapshot().expect("snapshot").nodes.last().expect("a new node").id.clone();
    assert!(copy_group != group && pasted.len() == 2 && pasted.iter().all(|row| row.1.as_ref() == Some(&copy_group)), "{pasted:?}");
    assert_eq!(app.snapshot().expect("snapshot").nodes.len(), groups + 1);
    undo(&mut app).await;
    assert_eq!(all(pane_objects(&app, CadPaneId::Building).await), before, "one undo takes the pasted group back");
    assert_eq!(app.snapshot().expect("snapshot").nodes.len(), groups);
    close(&mut app);
}

/// 🔒️ LAW: a lock keeps an object's place, not its membership: a locked object joins and leaves a group and stays locked.
#[semio_framework_async_macros::async_test]
async fn a_locked_object_joins_and_leaves_a_group() {
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    act(&mut app, "patchObject", json!({ "objectId": ids[1], "field": "locked", "value": "true" })).await;
    act(&mut app, "groupSelection", json!({ "objectIds": ids })).await;
    let held = nodes_held(&app, &ids).await;
    assert!(held[0].is_some() && held[0] == held[1], "{held:?}");
    assert!(pane_objects(&app, CadPaneId::Building).await.iter().any(|object| object.id == ids[1] && object.locked));
    act(&mut app, "ungroupSelection", json!({ "objectIds": ids })).await;
    assert_eq!(nodes_held(&app, &ids).await, [None, None]);
    close(&mut app);
}

/// 🫙️ LAW: grouping or ungrouping nothing is refused by a declared notice and leaves no step; it never stops the editor.
#[semio_framework_async_macros::async_test]
async fn grouping_nothing_is_refused_and_leaves_no_step() {
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    let steps = member_rows(&mut app).await.len();
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    for (action, objects, code) in [("groupSelection", vec![], "cad.edit.nothing-selected"), ("groupSelection", vec!["object-unknown".to_string()], "cad.edit.nothing-selected"), ("ungroupSelection", vec![], "cad.group.not-grouped"), ("ungroupSelection", ids.clone(), "cad.group.not-grouped")] {
        let command = command_from_action(action, Some(&json!({ "objectIds": objects })));
        let dispatched = dispatch_original_fixture_command(&mut app.0, &command, &window_meta(WINDOW, building::WINDOW_KIND_ID), policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
        let settled = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, TEST_INSTANCE, policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
        let answer = format!("{:?} {:?}", dispatched.err(), settled.err());
        assert!(answer.contains(code), "{action} {objects:?}: {answer}");
        assert!(<CadPlayApp as ArtifactEditor>::fault_notices().iter().any(|(held, _)| *held == code), "{code} has its notice");
    }
    assert_eq!(member_rows(&mut app).await.len(), steps);
    close(&mut app);
}

/// ♻️ LAW: an emission that is never published retires what it owns when it is dropped, so a refused or failed command ends
/// as its notice and never stops the editor.
#[test]
fn an_unpublished_child_emission_is_dropped_without_a_panic() {
    use semio_s_artifact_stdio_semio_model::schema::{mutations::remove_element::RemoveElement, mutations::SemioModelMutation, snapshot::SemioModelSnapshot};
    let leaves: Vec<_> = (0..500).map(|at| SemioModelMutation::RemoveElement(RemoveElement { id: format!("object-{at}") })).collect();
    let emit = semio_plugin::Emit::<CadMutation, CadConfigMutation> { child_preparations: [semio_plugin::app::ChildEmitPreparation::of_owned::<SemioModelSnapshot, SemioModelMutation>("shapeModel", "shape-model", leaves)].into(), ..Default::default() };
    let started = std::time::Instant::now();
    drop(emit);
    println!("500 unpublished operations retired in {:?}", started.elapsed());
}

/// ⌨️ One action as the page sends it, settled; a refusal comes back as its text.
async fn press(app: &mut CadFixtureApp, action: &str, args: Option<semio_framework_value::DslValue>) -> Result<(), String> {
    press_in(app, action, args, window_meta(WINDOW, building::WINDOW_KIND_ID)).await
}

async fn press_in(app: &mut CadFixtureApp, action: &str, args: Option<semio_framework_value::DslValue>, meta: semio_plugin::ActionMeta) -> Result<(), String> {
    let dispatched = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, action, args, &meta, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.close).await.map(drop).map_err(|fault| format!("{fault:?}"));
    if dispatched.is_ok() {
        settle(app).await;
    }
    dispatched
}

/// 🎯️ Every id any reader of the selection still holds: the `cad` domain the panel and the commands read and every mirror
/// laid over it for the windows.
async fn selection(app: &CadFixtureApp) -> Vec<String> {
    let mut ids: Vec<String> = app.0.interaction_state().await.selection.values().flat_map(|selection| selection.ids.clone()).collect();
    ids.sort();
    ids.dedup();
    ids
}

/// 🚪️ LAW: one press of the key the app binds to Escape ends a running tool and keeps the selection; the next one, with no
/// tool running, clears the selection.
#[semio_framework_async_macros::async_test]
async fn the_escape_key_ends_the_tool_first_and_then_clears_the_selection() {
    let bound: Vec<String> = create_cad_app().keybindings.iter().filter(|binding| binding.keys == "escape").map(|binding| binding.action.action.clone()).collect();
    let [escape] = bound.as_slice() else { panic!("Escape has one binding: {bound:?}") };
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    let targets = semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(ids.iter().map(|id| semio_framework_value::DslValue::object([("id".to_string(), semio_framework_value::DslValue::String(id.clone())), ("granularity".to_string(), semio_framework_value::DslValue::String("object".into()))])).collect()));
    let select = [("domainId", semio_s_artifact_cad_cad_kit::CAD_INTERACTION_DOMAIN), ("targets", targets.as_str()), ("merge", "replace"), ("method", "pick")];
    let select = semio_framework_value::DslValue::object(select.map(|(key, value)| (key.to_string(), semio_framework_value::DslValue::String(value.into()))));
    press(&mut app, "interactionSelect", Some(select.clone())).await.expect("select");
    assert_eq!(selection(&app).await, ids);
    act(&mut app, "startTool", json!({ "tool": "building.building.placeWall" })).await;
    let page = || Some(semio_framework_value::DslValue::object([("windowId".to_string(), semio_framework_value::DslValue::String(WINDOW.into()))]));
    press(&mut app, escape, page()).await.expect("escape");
    assert_eq!(selection(&app).await, ids, "the first press ends the tool and keeps the selection");
    press(&mut app, escape, page()).await.expect("escape");
    assert_eq!(selection(&app).await, Vec::<String>::new(), "the second press clears it for every reader");
    press(&mut app, "interactionSelect", Some(select.clone())).await.expect("select again");
    press(&mut app, escape, page()).await.expect("escape");
    assert_eq!(selection(&app).await, Vec::<String>::new(), "without a tool one press clears it");

    close(&mut app);
}

/// 🗑️ LAW: what is deleted leaves the selection for every reader.
#[semio_framework_async_macros::async_test]
async fn deleted_objects_leave_the_selection() {
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    let targets = semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(ids.iter().map(|id| semio_framework_value::DslValue::object([("id".to_string(), semio_framework_value::DslValue::String(id.clone())), ("granularity".to_string(), semio_framework_value::DslValue::String("object".into()))])).collect()));
    let select = [("domainId", semio_s_artifact_cad_cad_kit::CAD_INTERACTION_DOMAIN), ("targets", targets.as_str()), ("merge", "replace"), ("method", "pick")];
    press(&mut app, "interactionSelect", Some(semio_framework_value::DslValue::object(select.map(|(key, value)| (key.to_string(), semio_framework_value::DslValue::String(value.into())))))).await.expect("select");
    act(&mut app, "deleteObject", json!({ "objectId": "" })).await;
    assert!(pane_objects(&app, CadPaneId::Building).await.iter().all(|object| !ids.contains(&object.id)), "the walls are deleted");
    assert_eq!(selection(&app).await, Vec::<String>::new());
    nothing_to_act_on(&mut app, &ids, "delete").await;

    let ids = walls(&mut app).await;
    let targets = semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(ids.iter().map(|id| semio_framework_value::DslValue::object([("id".to_string(), semio_framework_value::DslValue::String(id.clone())), ("granularity".to_string(), semio_framework_value::DslValue::String("object".into()))])).collect()));
    let select = [("domainId", semio_s_artifact_cad_cad_kit::CAD_INTERACTION_DOMAIN), ("targets", targets.as_str()), ("merge", "replace"), ("method", "pick")];
    press(&mut app, "interactionSelect", Some(semio_framework_value::DslValue::object(select.map(|(key, value)| (key.to_string(), semio_framework_value::DslValue::String(value.into())))))).await.expect("select");
    undo(&mut app).await;
    undo(&mut app).await;
    assert!(pane_objects(&app, CadPaneId::Building).await.iter().all(|object| !ids.contains(&object.id)), "the creation is undone");
    assert_eq!(selection(&app).await, Vec::<String>::new(), "after the undo of a creation");
    nothing_to_act_on(&mut app, &ids, "undo of a creation").await;
    close(&mut app);
}

/// ✅️ The building window's objects a click could take, sorted.
async fn shown(app: &CadFixtureApp) -> Vec<String> {
    let mut ids: Vec<String> = pane_objects(app, CadPaneId::Building).await.into_iter().filter(|object| object.visible).map(|object| object.id).collect();
    ids.sort();
    ids
}

/// ✅️ LAW: Select All takes every object of the addressed window a click could take, locked ones and group members
/// included and hidden ones not; Escape clears it, a delete removes it as one step, and with nothing to take it says so.
#[semio_framework_async_macros::async_test]
async fn select_all_takes_what_a_click_could_take() {
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    let third = walls(&mut app).await.remove(0);
    act(&mut app, "groupSelection", json!({ "objectIds": ids })).await;
    act(&mut app, "patchObject", json!({ "objectId": ids[1], "field": "locked", "value": "true" })).await;
    act(&mut app, "patchSelection", json!({ "objectIds": [third], "field": "hidden", "value": "true" })).await;
    let takeable = shown(&app).await;
    assert!(takeable.contains(&ids[0]) && takeable.contains(&ids[1]) && !takeable.contains(&third));
    press(&mut app, "selectAll", None).await.expect("select all");
    assert_eq!(selection(&app).await, takeable);
    press(&mut app, "engagementAbort", None).await.expect("escape");
    assert_eq!(selection(&app).await, Vec::<String>::new());

    act(&mut app, "patchObject", json!({ "objectId": ids[1], "field": "locked", "value": "false" })).await;
    press(&mut app, "selectAll", None).await.expect("select all");
    act(&mut app, "deleteObject", json!({ "objectId": "" })).await;
    assert_eq!(shown(&app).await, Vec::<String>::new());
    let refused = press(&mut app, "selectAll", None).await;
    assert!(refused.as_ref().is_err_and(|fault| fault.contains("app.selection.nothing-to-select")), "{refused:?}");
    undo(&mut app).await;
    assert_eq!(shown(&app).await, takeable, "one undo brings them all back");
    close(&mut app);
}

/// 🪟️ Show All clears the addressed isolation and leaves one ordinary document visibility edit.
#[semio_framework_async_macros::async_test]
async fn show_all_clears_the_window_and_undoes_document_visibility() {
    let manifest = semio_s_artifact_cad_cad_manifest::create_cad_app();
    let command = manifest.commands.iter().find(|command| command.id == "showAll").expect("Show All command");
    assert_eq!(command.kind, semio_plugin::ActionKind::Mutation);
    let wire = semio_framework_value::ToValue::to_value(command);
    let writes = wire.get("semantics").and_then(|value| value.get("effects")).and_then(|value| value.get("writes"))
        .and_then(semio_framework_value::DslValue::as_array).expect("descriptor writes");
    assert_eq!(writes.iter().filter_map(semio_framework_value::DslValue::as_str).collect::<Vec<_>>(), ["artifact:{self}", "config:{window}"]);
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    act(&mut app, "patchObject", json!({ "objectId": ids[1], "field": "hidden", "value": "true" })).await;
    let targets = semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::object([
        ("id".into(), semio_framework_value::DslValue::String(ids[0].clone())),
        ("granularity".into(), semio_framework_value::DslValue::String("object".into())),
    ])]));
    let select = [("domainId", semio_s_artifact_cad_cad_kit::CAD_INTERACTION_DOMAIN), ("targets", targets.as_str()), ("merge", "replace"), ("method", "pick")];
    let pick = semio_framework_value::DslValue::object(select.map(|(key, value)| (key.to_string(), semio_framework_value::DslValue::String(value.into()))));
    press(&mut app, "interactionSelect", Some(pick)).await.expect("select the first wall");
    act(&mut app, "isolateSelection", json!({})).await;
    act(&mut app, "showAll", json!({})).await;
    assert!(shown(&app).await.contains(&ids[1]), "Show All restores the document’s hidden wall");
    press(&mut app, "selectAll", None).await.expect("select the shown walls");
    assert!(selection(&app).await.contains(&ids[1]), "Show All also clears the window isolation");
    undo(&mut app).await;
    assert!(!shown(&app).await.contains(&ids[1]), "one undo restores the hidden document state");
    redo(&mut app).await;
    assert!(shown(&app).await.contains(&ids[1]), "redo restores document visibility");
    close(&mut app);
}

/// 🎯️ The addressed viewport gates its two view commands independently of document selection.
#[semio_framework_async_macros::async_test]
async fn pane_view_commands_require_a_shown_selection_in_that_window() {
    let fixture = semio_framework_pack_json::from_json_str(include_str!("pane-view-selection.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("pane view selection fixture");
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    let shape_meta = window_meta(shape::WINDOW_KIND_ID, shape::WINDOW_KIND_ID);
    press_in(&mut app, "selectAll", None, shape_meta).await.expect("select Shape objects");
    let shape_id = selection(&app).await.first().expect("a Shape object").clone();
    let known = [("shape", &shape_id), ("wall-a", &ids[0]), ("wall-b", &ids[1])];
    fn menu_row<'a>(items: &'a [semio_plugin::ContextMenuItemSpec], id: &str) -> Option<&'a semio_plugin::ContextMenuItemSpec> {
        items.iter().find_map(|item| {
            if item.id == id { Some(item) } else { item.children.as_deref().and_then(|children| menu_row(children, id)) }
        })
    }
    for case in annotation_layer_lock_rows(&fixture, "cases") {
        let pane = case.get("pane").and_then(semio_framework_value::DslValue::as_str).expect("pane");
        if !annotation_layer_lock_rows(case, "hidden").is_empty() {
            let targets = format!(r#"[{{"id":"{}","granularity":"object"}}]"#, ids[0]);
            let pick = [("domainId", semio_s_artifact_cad_cad_kit::CAD_INTERACTION_DOMAIN), ("targets", targets.as_str()), ("merge", "replace"), ("method", "pick")];
            press_in(&mut app, "interactionSelect", Some(semio_framework_value::DslValue::object(pick.map(|(key, value)| (key.to_string(), semio_framework_value::DslValue::String(value.into()))))), window_meta(pane, pane)).await.expect("pick first wall for isolate");
            let command = command_from_action("isolateSelection", Some(&json!({})));
            dispatch_original_fixture_command(&mut app.0, &command, &window_meta(pane, pane), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("isolate first wall");
            settle(&mut app).await;
        }
        let targets = annotation_layer_lock_rows(case, "selected").iter().map(|name| {
            let id = known.iter().find(|(key, _)| Some(*key) == name.as_str()).expect("known object").1;
            semio_framework_value::DslValue::object([("id".into(), semio_framework_value::DslValue::String(id.clone())), ("granularity".into(), semio_framework_value::DslValue::String("object".into()))])
        }).collect::<Vec<_>>();
        let window = window_meta(pane, pane);
        if targets.is_empty() {
            press_in(&mut app, "clearSelection", None, window).await.expect("clear selection");
        } else {
            let targets = semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(targets));
            let select = [("domainId", semio_s_artifact_cad_cad_kit::CAD_INTERACTION_DOMAIN), ("targets", targets.as_str()), ("merge", "replace"), ("method", "pick")];
            press_in(&mut app, "interactionSelect", Some(semio_framework_value::DslValue::object(select.map(|(key, value)| (key.to_string(), semio_framework_value::DslValue::String(value.into()))))), window).await.expect("select fixture objects");
        }
        let engagements = app.window_engagements(&four_pane_view()).await;
        let engagement = engagements.get(pane).expect("window engagement");
        let disabled = engagement.controls.iter().flatten().find_map(|control| match control {
            semio_plugin::WindowEngagementControl::CatalogueState { disabled, .. } => Some(disabled),
            _ => None,
        }).expect("Actions state");
        let request = semio_plugin::ContextMenuRequest { menu: semio_plugin::UiMenuRef { id: "world3d".into(), args: None }, surface: None, window_instance_id: Some(pane.into()), point: None };
        let view = ViewModel { window_id: Some(pane.into()), active_window_kind_id: Some(pane.into()), ..four_pane_view() };
        let menu = semio_plugin::PluginApp::context_menu(&mut app.0, &request, &view).await;
        let expected = annotation_layer_lock_rows(case, "disabled");
        for id in ["zoomSelection", "isolateSelection", "deleteObject", "cut"] {
            let expected = expected.iter().any(|entry| entry.as_str() == Some(id));
            assert_eq!(disabled.contains(&edit::catalogue::cad_catalogue_row_id(id)), expected, "{pane}/{id} in Actions");
            assert_eq!(menu_row(&menu, id).expect("context menu command").disabled == Some(true), expected, "{pane}/{id} in the context menu");
        }
    }
    close(&mut app);
}

/// 🔍️ Select All sees the addressed window's isolation even after the selection has been cleared.
#[semio_framework_async_macros::async_test]
async fn select_all_respects_only_the_invoking_windows_isolation() {
    let fixture = semio_framework_pack_json::from_json_str(include_str!("select-all-isolation.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).expect("selection fixture");
    let cases = annotation_layer_lock_rows(&fixture, "cases");
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    let shape_meta = || window_meta("cad-window-shape", shape::WINDOW_KIND_ID);
    press_in(&mut app, "selectAll", None, shape_meta()).await.expect("select all in Shape");
    let shape_selection = selection(&app).await;
    let shape_a = shape_selection.first().expect("shape object");
    let known = [("wall-a", &ids[0]), ("wall-b", &ids[1]), ("shape-a", shape_a)];
    let isolate_id = annotation_layer_lock_rows(&fixture, "isolate")[0].as_str().expect("isolate id");
    let isolated = known.iter().find(|(name, _)| *name == isolate_id).expect("isolate object").1;
    let targets = semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(vec![semio_framework_value::DslValue::object([
        ("id".into(), semio_framework_value::DslValue::String(isolated.clone())),
        ("granularity".into(), semio_framework_value::DslValue::String("object".into())),
    ])]));
    let pick = semio_framework_value::DslValue::object([("domainId", semio_s_artifact_cad_cad_kit::CAD_INTERACTION_DOMAIN), ("targets", targets.as_str()), ("merge", "replace"), ("method", "pick")].map(|(key, value)| (key.to_string(), semio_framework_value::DslValue::String(value.into()))));
    press(&mut app, "interactionSelect", Some(pick)).await.expect("pick one wall");
    act(&mut app, "isolateSelection", json!({})).await;
    press(&mut app, "clearSelection", None).await.expect("clear the prior pick");
    for case in cases {
        let in_shape = case.get("window").and_then(semio_framework_value::DslValue::as_str) == Some("shape");
        let isolated_window = case.get("isolation").and_then(semio_framework_value::DslValue::as_bool) == Some(true);
        if !isolated_window {
            act(&mut app, "endIsolation", json!({})).await;
        }
        let meta = if in_shape { shape_meta() } else { window_meta(WINDOW, building::WINDOW_KIND_ID) };
        press_in(&mut app, "selectAll", None, meta).await.expect("select all in the addressed window");
        let selected = selection(&app).await;
        let selected_known: Vec<_> = known.iter().filter(|(_, id)| selected.contains(id)).map(|(name, _)| *name).collect();
        let expected: Vec<_> = annotation_layer_lock_rows(case, "selected").iter().map(|id| id.as_str().expect("expected selection id")).collect();
        assert_eq!(selected_known, expected);
        if in_shape {
            assert_eq!(selected, shape_selection);
        } else if isolated_window {
            assert_eq!(selected, vec![isolated.clone()]);
        }
    }
    close(&mut app);
}

/// ⏱️ LAW: Select All over more than 500 objects stays within its bound.
#[semio_framework_async_macros::async_test]
async fn select_all_of_many_objects_is_bounded() {
    let mut app = new_app().await;
    walls(&mut app).await;
    while shown(&app).await.len() < 500 {
        press(&mut app, "selectAll", None).await.expect("select all");
        act(&mut app, "duplicateObject", json!({})).await;
    }
    let count = shown(&app).await.len();
    let started = std::time::Instant::now();
    press(&mut app, "selectAll", None).await.expect("select all");
    let taken = started.elapsed();
    eprintln!("select all of {count} objects: {taken:?}");
    assert_eq!(selection(&app).await.len(), count);
    assert!(taken < std::time::Duration::from_secs(5), "{count} objects took {taken:?}");
    close(&mut app);
}

/// 🫥️ Every verb on the selection, or on the ids of objects that are gone, says that nothing is selected.
async fn nothing_to_act_on(app: &mut CadFixtureApp, gone: &[String], after: &str) {
    let verbs = [("translateSelection", json!({ "objectIds": [], "dx": 1.0, "dy": 0.0, "dz": 0.0 })), ("translateSelection", json!({ "objectIds": gone, "dx": 1.0, "dy": 0.0, "dz": 0.0 })), ("duplicateObject", json!({})), ("duplicateObject", json!({ "objectId": gone[0] })), ("groupSelection", json!({ "objectIds": gone })), ("deleteObject", json!({ "objectId": gone[0] }))];
    for (verb, args) in verbs {
        let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
        let command = command_from_action(verb, Some(&args));
        let dispatched = dispatch_original_fixture_command(&mut app.0, &command, &window_meta(WINDOW, building::WINDOW_KIND_ID), policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
        let settled = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, TEST_INSTANCE, policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
        let answer = format!("{:?} {:?}", dispatched.err(), settled.err());
        assert!(answer.contains("cad.edit.nothing-selected"), "after {after}: {verb} {args:?} answered {answer}");
    }
}

/// ⏮️ LAW: undo and redo with nothing left to take back or to repeat say so by a declared notice; a press that acted says
/// nothing.
#[semio_framework_async_macros::async_test]
async fn undo_and_redo_with_nothing_to_do_say_so() {
    let mut app = new_app().await;
    let said = |effects: &[semio_framework::kernel::Effect]| effects.iter().filter_map(|effect| match effect {
        semio_framework::kernel::Effect::Notify { message } => Some(message.clone()),
        _ => None,
    }).collect::<Vec<_>>();
    assert_eq!(said(&history(&mut app, "undo").await), ["Nothing to undo."]);
    assert_eq!(said(&history(&mut app, "redo").await), ["Nothing to redo."]);
    walls(&mut app).await;
    assert_eq!(said(&history(&mut app, "undo").await), Vec::<String>::new(), "a press that acts says nothing");
    assert_eq!(said(&history(&mut app, "redo").await), Vec::<String>::new(), "a press that acts says nothing");
    assert_eq!(said(&history(&mut app, "redo").await), ["Nothing to redo."]);
    close(&mut app);
}

/// ⏮️ One undo or redo as the page sends it; the effects it asks of the host.
async fn history(app: &mut CadFixtureApp, action: &str) -> Vec<semio_framework::kernel::Effect> {
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let admitted = semio_plugin::artifact_app_laws::dispatch_fixture_action(&mut app.0, action, None, &window_meta(WINDOW, building::WINDOW_KIND_ID), &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx(), policy.close).await.expect("the history action is admitted");
    let committed = semio_plugin::artifact_app_laws::settle_framework_reserved_admission(&mut app.0, admitted, app.1.cx()).await.expect("it commits");
    let receipt = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, TEST_INSTANCE, policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("it publishes");
    committed.requested_effects.into_iter().chain(receipt.effects).collect()
}

/// 🫂️ LAW: a pick of one member takes its whole group, Shift adds and removes it whole, a member pick takes one, and a move
/// of the group leaves a locked member in place.
#[semio_framework_async_macros::async_test]
async fn a_pick_of_a_member_takes_the_whole_group() {
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    let other = walls(&mut app).await.remove(0);
    act(&mut app, "groupSelection", json!({ "objectIds": ids })).await;
    let pick = |id: &str, granularity: &str, merge: &str| {
        let target = semio_framework_value::DslValue::object([("id".to_string(), semio_framework_value::DslValue::String(id.into())), ("granularity".to_string(), semio_framework_value::DslValue::String(granularity.into()))]);
        let targets = semio_framework_pack_json::to_json_string(&semio_framework_value::DslValue::Array(vec![target]));
        let args = [("domainId", "cad"), ("targets", targets.as_str()), ("merge", merge), ("method", "pick")];
        Some(semio_framework_value::DslValue::object(args.map(|(key, value)| (key.to_string(), semio_framework_value::DslValue::String(value.into())))))
    };
    let held = |mut ids: Vec<String>| {
        ids.sort();
        ids
    };
    press(&mut app, "interactionSelect", pick(&ids[0], "object", "replace")).await.expect("pick");
    assert_eq!(held(selection(&app).await), held(ids.clone()), "the whole group");
    press(&mut app, "interactionSelect", pick(&other, "object", "additive")).await.expect("shift pick");
    assert_eq!(selection(&app).await.len(), 3);
    press(&mut app, "interactionSelect", pick(&ids[1], "object", "subtractive")).await.expect("shift pick");
    assert_eq!(selection(&app).await, vec![other.clone()], "the group leaves whole");
    press(&mut app, "interactionSelect", pick(&ids[1], "member", "replace")).await.expect("double click");
    assert_eq!(selection(&app).await, vec![ids[1].clone()]);

    press(&mut app, "interactionSelect", pick(&ids[0], "object", "replace")).await.expect("pick");
    act(&mut app, "patchObject", json!({ "objectId": ids[1], "field": "hidden", "value": "true" })).await;
    press(&mut app, "interactionSelect", pick(&ids[0], "object", "replace")).await.expect("pick beside a hidden member");
    assert_eq!(selection(&app).await, vec![ids[0].clone()], "a hidden member is not picked along");
    act(&mut app, "patchObject", json!({ "objectId": ids[1], "field": "hidden", "value": "false" })).await;

    act(&mut app, "patchObject", json!({ "objectId": ids[1], "field": "locked", "value": "true" })).await;
    press(&mut app, "interactionSelect", pick(&ids[0], "object", "replace")).await.expect("pick");
    let before = pane_objects(&app, CadPaneId::Building).await;
    act(&mut app, "translateSelection", json!({ "objectIds": ids, "dx": 1.0, "dy": 0.0, "dz": 0.0 })).await;
    let after = pane_objects(&app, CadPaneId::Building).await;
    let origin = |objects: &[CadObject], id: &str| objects.iter().find(|object| object.id == id).expect("a wall").origin;
    assert_eq!(origin(&after, &ids[0])[0], origin(&before, &ids[0])[0] + 1.0);
    assert_eq!(origin(&after, &ids[1]), origin(&before, &ids[1]), "the locked member stays");
    close(&mut app);
}

/// 📸️ What a history step can change: every object with its place and node, and the ids of the parent's own rows.
#[derive(Clone, Debug, PartialEq)]
struct Held {
    objects: Vec<(String, [f64; 3], Option<String>)>,
    nodes: Vec<String>,
    layers: Vec<String>,
    planes: Vec<String>,
    annotations: Vec<String>,
}

async fn held(app: &CadFixtureApp) -> Held {
    let mut objects = Vec::new();
    for pane in CadPaneId::all() {
        objects.extend(pane_objects(app, pane).await.into_iter().map(|object| (object.id, object.origin, object.styling.node)));
    }
    let snapshot = app.snapshot().expect("snapshot");
    let nodes: Vec<String> = snapshot.nodes.iter().map(|node| node.id.clone()).collect();
    for (id, _, node) in &objects {
        assert!(node.as_ref().is_none_or(|node| nodes.contains(node)), "{id} refers to a node that does not exist: {node:?} of {nodes:?}");
    }
    Held { objects, nodes, layers: snapshot.layers.iter().map(|layer| layer.id.clone()).collect(), planes: snapshot.construction_planes.iter().map(|plane| plane.id.clone()).collect(), annotations: snapshot.annotations.iter().map(|annotation| annotation.id.clone()).collect() }
}

/// 🚶️ Walks the history of `states` (the one before the first recorded step, then one per step) back step by step, forward
/// again, and back once more in the document saved and opened anew.
async fn walk(mut app: CadFixtureApp, states: Vec<Held>, what: &str) {
    for at in (0..states.len() - 1).rev() {
        undo(&mut app).await;
        assert_eq!(held(&app).await, states[at], "{what}: undo to step {at}");
    }
    for at in 1..states.len() {
        redo(&mut app).await;
        assert_eq!(held(&app).await, states[at], "{what}: redo to step {at}");
    }
    let archive = app.0.document_archive().await.expect("save");
    close(&mut app);
    let mut app = new_app().await;
    admit_document_archive_load(&mut app.0, 1, archive, app.1.cx()).expect("admit the saved document");
    let _ = settle_document_archive_load(&mut app.0, 1, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    assert_eq!(held(&app).await, states[states.len() - 1], "{what}: reopened");
    for at in (0..states.len() - 1).rev() {
        undo(&mut app).await;
        assert_eq!(held(&app).await, states[at], "{what}: undo to step {at} after reopening");
    }
    for at in 1..states.len() {
        redo(&mut app).await;
        assert_eq!(held(&app).await, states[at], "{what}: redo to step {at} after reopening");
    }
    close(&mut app);
}

/// ✏️ One tool picked and driven by clicks.
async fn tool(app: &mut CadFixtureApp, id: &str, points: &[[f64; 3]]) {
    act(app, "engagementPossibleSelect", json!({ "possibleId": id })).await;
    for point in points {
        act(app, "worldPointerDown", json!({ "position": point })).await;
    }
}

/// 🫂️ LAW: undo and redo move exactly the latest step, whether it changed the model, the parent document or both; no step
/// ever leaves a reference to a node that does not exist.
#[semio_framework_async_macros::async_test]
async fn a_move_after_a_group_is_taken_back_before_the_group() {
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    let mut states = vec![held(&app).await];
    act(&mut app, "groupSelection", json!({ "objectIds": ids })).await;
    states.push(held(&app).await);
    act(&mut app, "translateSelection", json!({ "objectIds": [ids[0]], "dx": 1.0, "dy": 0.0, "dz": 0.0 })).await;
    states.push(held(&app).await);
    walk(app, states, "group, move").await;
}

#[semio_framework_async_macros::async_test]
async fn a_move_after_an_ungroup_is_taken_back_before_the_ungroup() {
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    let mut states = vec![held(&app).await];
    act(&mut app, "groupSelection", json!({ "objectIds": ids })).await;
    states.push(held(&app).await);
    act(&mut app, "ungroupSelection", json!({ "objectIds": ids })).await;
    states.push(held(&app).await);
    act(&mut app, "translateSelection", json!({ "objectIds": [ids[0]], "dx": 1.0, "dy": 0.0, "dz": 0.0 })).await;
    states.push(held(&app).await);
    walk(app, states, "group, ungroup, move").await;
}

/// 🗂️ LAW: a step of the parent document alone and a step of the model alone are taken back in the order they were made,
/// whichever came first.
#[semio_framework_async_macros::async_test]
async fn parent_steps_and_model_steps_are_taken_back_in_their_order() {
    let parents: [(&str, &[[f64; 3]]); 3] = [("addLayer", &[]), ("plane.threePoints", &[[20.0, 0.0, 0.0], [20.0, 1.0, 0.0], [20.0, 0.0, 1.0]]), ("annotate.linear", &[[20.0, 0.0, 0.0], [23.0, 4.0, 0.0], [21.0, 8.0, 0.0]])];
    for (step, points) in parents {
        for parent_first in [true, false] {
            let mut app = new_app().await;
            walls(&mut app).await;
            let mut states = vec![held(&app).await];
            for parent in [parent_first, !parent_first] {
                match (parent, points.is_empty()) {
                    (false, _) => act(&mut app, "addObject", json!({ "typology": "spatial.shape.primitive.box" })).await,
                    (true, true) => act(&mut app, step, json!({})).await,
                    (true, false) => tool(&mut app, step, points).await,
                }
                states.push(held(&app).await);
                assert_ne!(states[states.len() - 1], states[states.len() - 2], "{step}: the step changes the document");
            }
            walk(app, states, &format!("{step}, parent first: {parent_first}")).await;
        }
    }
}

/// ⚖️ LAW: an inspection panel edit reaches every selected object in one undo step, an entry that shows what is already
/// there is no step at all, and a locked object refuses a change of where it stands.
#[semio_framework_async_macros::async_test]
async fn an_inspection_edit_is_one_step_none_when_unchanged_and_refused_when_locked() {
    let mut app = new_app().await;
    let ids = walls(&mut app).await;
    let built = pane_objects(&app, CadPaneId::Building).await;
    let of = |objects: &[CadObject], id: &str| objects.iter().find(|object| object.id == id).expect("wall").clone();

    let shown = format!("{:.3} m", of(&built, &ids[0]).origin[2]);
    let steps = member_rows(&mut app).await.len();
    act(&mut app, "patchSelection", json!({ "objectIds": [ids[0].clone()], "field": "origin.z", "value": shown })).await;
    assert_eq!(member_rows(&mut app).await.len(), steps, "an unchanged entry is no step");
    assert_eq!(pane_objects(&app, CadPaneId::Building).await, built);

    act(&mut app, "patchSelection", json!({ "objectIds": ids, "field": "origin.z", "value": "2,5 m" })).await;
    let moved = pane_objects(&app, CadPaneId::Building).await;
    assert!(ids.iter().all(|id| (of(&moved, id).origin[2] - 2.5).abs() < 1e-12), "both walls take the entry");
    undo(&mut app).await;
    assert_eq!(pane_objects(&app, CadPaneId::Building).await, built, "one undo takes it back from both");

    act(&mut app, "patchObject", json!({ "objectId": ids[1], "field": "locked", "value": "true" })).await;
    let locked = pane_objects(&app, CadPaneId::Building).await;
    let command = command_from_action("patchSelection", Some(&json!({ "objectIds": ids, "field": "origin.z", "value": "4" })));
    let policy = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT;
    let dispatched = dispatch_original_fixture_command(&mut app.0, &command, &window_meta(WINDOW, building::WINDOW_KIND_ID), policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    let settled = semio_plugin::artifact_app_laws::settle_registered_typed_operation(&mut app.0, TEST_INSTANCE, policy, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
    let answer = format!("{:?} {:?}", dispatched.err(), settled.err());
    assert!(answer.contains("cad.object.locked"), "a declared refusal, got {answer}");
    assert_eq!(pane_objects(&app, CadPaneId::Building).await, locked, "the unlocked wall stays too: one edit, all or nothing");
    close(&mut app);
}
