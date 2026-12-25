//! 🧱️ Hosted openings through the whole editor: a wall built by engagement events, doors and windows placed in it by
//! events, and what the document holds afterwards, after undo and redo, after a reload and after a STEP round trip.
//! @see `construct.hosted`

use super::*;
use semio_framework_3d_brep_engine::{Brep, BrepKernel};
use semio_s_artifact_cad_cad_interaction::scene::{openings_from_text, Opening, OPENINGS_ATTRIBUTE};
use semio_s_artifact_cad_cad_interaction::{Copied, CreatedObject, Replacement};
use semio_s_artifact_cad_cad_kit::{cad_commit_scene, replacement_entries};
use semio_s_artifact_stdio_semio_brep::schema::snapshot::body::body_from_snapshot;
use semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot;
use semio_s_artifact_stdio_semio_model::schema::snapshot::{ElementClass, ModelRelation, Property, PropertySet, PsetValue, RelationKind, SemioModelSnapshot};
use store::snapshot::ArtifactPack;

const WINDOW: &str = "cad-window-building";
/// 🚪️ The door tool's own definition: its preset size and its standard opening widths.
const PLACE_DOOR: &str = include_str!("../../../../📚️examples/🖼️assets/🏗️modelDefinitions/🏢️aec.building/🕹️interactions/🚪️placeDoor.json");
const WINDOW_OPENING: f64 = 1.2 * 1.25 * 0.2;

/// 🔎️ Every value of `key` and its object anywhere in `value`.
fn visit(value: &serde_json::Value, each: &mut dyn FnMut(&serde_json::Map<String, serde_json::Value>)) {
    match value {
        serde_json::Value::Object(fields) => {
            each(fields);
            fields.values().for_each(|inner| visit(inner, each));
        }
        serde_json::Value::Array(items) => items.iter().for_each(|inner| visit(inner, each)),
        _ => {}
    }
}

/// 🎚️ The constant the door tool assigns to the context field `field` when it starts.
fn preset(field: &str) -> f64 {
    let mut found = None;
    visit(&serde_json::from_str(PLACE_DOOR).expect("placeDoor is JSON"), &mut |fields| {
        if fields.get("mutation").and_then(serde_json::Value::as_str) == Some("assign") && fields.get("target").and_then(|target| target["segments"][0]["name"].as_str()) == Some(field) && fields.get("value").is_some_and(|value| value["kind"] == "const") {
            found = found.or(fields["value"]["value"].as_f64());
        }
    });
    found.unwrap_or_else(|| panic!("placeDoor presets {field}"))
}

/// 📏️ The standard opening widths the door tool steps through.
fn listed_widths() -> Vec<f64> {
    let mut widths: Vec<f64> = Vec::new();
    visit(&serde_json::from_str(PLACE_DOOR).expect("placeDoor is JSON"), &mut |fields| {
        if fields.get("function").and_then(serde_json::Value::as_str) != Some("item") {
            return;
        }
        if let Some(listed) = fields.get("args").and_then(|args| args[0]["value"].as_array()) {
            let listed: Vec<f64> = listed.iter().filter_map(serde_json::Value::as_f64).collect();
            if widths.is_empty() && listed.contains(&preset("width")) {
                widths = listed;
            }
        }
    });
    widths.sort_by(f64::total_cmp);
    widths.dedup();
    assert!(widths.len() > 1, "placeDoor lists its standard widths");
    widths
}

/// 🧱️ The volume the preset door takes out of a 0.2 m wall.
fn door_opening() -> f64 {
    preset("width") * preset("height") * 0.2
}

async fn act(app: &mut CadFixtureApp, action: &str, args: Value) {
    let command = command_from_action(action, Some(&args));
    dispatch_original_fixture_command(&mut app.0, &command, &window_meta(WINDOW, building::WINDOW_KIND_ID), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.unwrap_or_else(|fault| panic!("{action}: {fault:?}"));
    settle(app).await;
}

async fn choose(app: &mut CadFixtureApp, possible: &str) {
    act(app, "engagementPossibleSelect", json!({ "possibleId": possible })).await;
}

async fn click_at(app: &mut CadFixtureApp, x: f64, y: f64) {
    act(app, "worldPointerDown", json!({ "position": [x, y, 0.0] })).await;
}

async fn history(app: &mut CadFixtureApp, verb: &str) {
    settle_history_verb(&mut app.0, verb, TEST_INSTANCE, semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await;
}

async fn model(app: &CadFixtureApp) -> SemioModelSnapshot {
    pane_model(app, CadPaneId::Building).await
}

/// 📒️ The openings the element `id` records among its domain attributes.
fn record(model: &SemioModelSnapshot, id: &str) -> Vec<Opening> {
    let element = model.elements.iter().find(|element| element.id == id).expect("host");
    let set = element.psets.iter().find(|set| set.name == "cad.attributes");
    set.and_then(|set| set.properties.iter().find(|property| property.key == OPENINGS_ATTRIBUTE)).map_or_else(Vec::new, |property| match &property.value {
        PsetValue::Text { value } => openings_from_text(value),
        other => panic!("openings are recorded as text, got {other:?}"),
    })
}

async fn wall(app: &mut CadFixtureApp, from: [f64; 2], to: [f64; 2]) -> String {
    let before: Vec<String> = model(app).await.elements.into_iter().map(|element| element.id).collect();
    choose(app, "building.building.placeWall").await;
    click_at(app, from[0], from[1]).await;
    click_at(app, to[0], to[1]).await;
    choose(app, "confirm").await;
    let added: Vec<String> = model(app).await.elements.into_iter().map(|element| element.id).filter(|id| !before.contains(id)).collect();
    assert_eq!(added.len(), 1, "one straight segment is one wall");
    added[0].clone()
}

async fn door(app: &mut CadFixtureApp, x: f64, y: f64) {
    choose(app, "building.building.placeDoor").await;
    click_at(app, x, y).await;
    click_at(app, x, y).await;
}

async fn window(app: &mut CadFixtureApp, x: f64, y: f64) {
    choose(app, "building.building.placeWindow").await;
    click_at(app, x, y).await;
    choose(app, "confirm").await;
}

fn solid_volume(app: &CadFixtureApp, id: &str) -> f64 {
    let scene = cad_commit_scene(&app.snapshot().expect("snapshot"), &app.test_child_content_view(), CadPaneId::Building);
    let mut kernel = Brep::new();
    let solids = scene.solids(&mut kernel, id);
    assert_eq!(solids.len(), 1, "{id} is one body");
    kernel.volume(&solids[0]).expect("volume")
}

fn topology_volume(topology: &SemioBrepSnapshot) -> f64 {
    let mut kernel = Brep::new();
    let solids = kernel.merge_representation(body_from_snapshot(topology).expect("topology decodes"));
    solids.iter().map(|solid| kernel.volume(solid).expect("volume")).sum()
}

fn close_to(got: f64, want: f64) {
    assert!((got - want).abs() < 1e-3, "got {got}, want {want}");
}

#[semio_framework_async_macros::async_test]
async fn a_door_cuts_its_wall_in_place_as_one_undoable_edit() {
    let mut app = new_app().await;
    let wall_id = wall(&mut app, [100.0, 0.0], [104.0, 0.0]).await;
    let uncut_volume = solid_volume(&app, &wall_id);
    let (uncut, parent_uncut) = (model(&app).await, app.snapshot().expect("snapshot"));
    door(&mut app, 101.0, 0.0).await;
    let (cut, parent_cut) = (model(&app).await, app.snapshot().expect("snapshot"));
    let index = uncut.elements.iter().position(|element| element.id == wall_id).expect("wall");
    assert_eq!(cut.elements.iter().filter(|element| element.id == wall_id).count(), 1);
    assert_eq!(cut.elements[index].id, wall_id, "the wall keeps its place in the model");
    assert_eq!(cut.elements[index].class, uncut.elements[index].class);
    assert_ne!(cut.elements[index].geometry, uncut.elements[index].geometry);
    assert!(cut.elements.len() > uncut.elements.len(), "the door parts arrive with the cut");
    close_to(solid_volume(&app, &wall_id), uncut_volume - door_opening());

    history(&mut app, "undo").await;
    assert_eq!(model(&app).await, uncut, "one undo restores the uncut wall and removes the parts");
    assert_eq!(app.snapshot().expect("snapshot"), parent_uncut);
    close_to(solid_volume(&app, &wall_id), uncut_volume);
    history(&mut app, "redo").await;
    assert_eq!(model(&app).await, cut);
    assert_eq!(app.snapshot().expect("snapshot"), parent_cut);
    close_to(solid_volume(&app, &wall_id), uncut_volume - door_opening());
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn a_cut_wall_keeps_its_opening_through_a_reload_and_a_step_round_trip() {
    let mut app = new_app().await;
    let wall_id = wall(&mut app, [100.0, 0.0], [104.0, 0.0]).await;
    let uncut_volume = solid_volume(&app, &wall_id);
    door(&mut app, 101.0, 0.0).await;
    let parent = app.snapshot().expect("snapshot");
    assert_eq!(CadSnapshot::decode_pack(&parent.encode_pack()).expect("parent reloads"), parent);
    let cut = model(&app).await;
    assert_eq!(SemioModelSnapshot::decode_pack(&cut.encode_pack()).expect("model reloads"), cut);
    let element = cut.elements.iter().find(|element| element.id == wall_id).expect("wall");
    let child_id = cad_object_from_model_element(element).solid_handle.expect("a cut wall holds its own topology");
    let topology = {
        use store::{ReferenceSpaceMember, SpaceMember};
        let member = app.child_store("breps", &child_id).await.expect("topology member");
        SemioBrepSnapshot::decode_pack(&member.document_pack_bytes().await.expect("topology pack")).expect("topology reloads")
    };
    close_to(topology_volume(&topology), uncut_volume - door_opening());

    let scene = cad_commit_scene(&parent, &app.test_child_content_view(), CadPaneId::Building);
    let mut kernel = Brep::new();
    let solids = scene.solids(&mut kernel, &wall_id);
    let export = export_solids_as(&mut kernel, &solids, "step", "wall").expect("step export");
    let imported = semio_s_artifact_cad_cad_io::import::deserializers::artifacts::step::v_ap214::any::deserialize_objects(export.data.as_str().expect("step text")).expect("step import").remove(0);
    close_to(topology_volume(&imported.geometry), uncut_volume - door_opening());
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn the_opening_record_survives_reload_undo_redo_and_a_scaling_and_leaves_with_the_undone_door() {
    let mut app = new_app().await;
    let wall_id = wall(&mut app, [100.0, 0.0], [104.0, 0.0]).await;
    assert!(record(&model(&app).await, &wall_id).is_empty());
    door(&mut app, 101.0, 0.0).await;
    let cut = model(&app).await;
    let recorded = record(&cut, &wall_id);
    assert_eq!(recorded.len(), 1);
    assert_eq!(record(&SemioModelSnapshot::decode_pack(&cut.encode_pack()).expect("model reloads"), &wall_id), recorded);
    let scene = cad_commit_scene(&app.snapshot().expect("snapshot"), &app.test_child_content_view(), CadPaneId::Building);
    assert_eq!(scene.openings.get(&wall_id), Some(&recorded));

    history(&mut app, "undo").await;
    assert!(record(&model(&app).await, &wall_id).is_empty(), "undo of the door removes its record");
    history(&mut app, "redo").await;
    assert_eq!(record(&model(&app).await, &wall_id), recorded);

    let command = CadCommand::ScaleSelection(scale_selection::ScaleSelection { object_ids: vec![wall_id.clone()], sx: 1.5, sy: 1.0, sz: 1.0 });
    dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("scale");
    settle(&mut app).await;
    assert_eq!(record(&model(&app).await, &wall_id), recorded, "fractions follow the scaled wall");
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn a_window_cuts_an_already_cut_wall() {
    let mut app = new_app().await;
    let wall_id = wall(&mut app, [100.0, 0.0], [104.0, 0.0]).await;
    let uncut_volume = solid_volume(&app, &wall_id);
    door(&mut app, 101.0, 0.0).await;
    window(&mut app, 103.0, 0.0).await;
    assert_eq!(model(&app).await.elements.iter().filter(|element| element.id == wall_id).count(), 1);
    close_to(solid_volume(&app, &wall_id), uncut_volume - door_opening() - WINDOW_OPENING);
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn a_rotated_wall_and_a_scaled_wall_are_cut_by_the_same_opening() {
    let mut app = new_app().await;
    let rotated = wall(&mut app, [100.0, 10.0], [104.0, 14.0]).await;
    let before = solid_volume(&app, &rotated);
    door(&mut app, 102.0, 12.0).await;
    close_to(solid_volume(&app, &rotated), before - door_opening());

    let scaled = wall(&mut app, [100.0, 20.0], [104.0, 20.0]).await;
    let command = CadCommand::ScaleSelection(scale_selection::ScaleSelection { object_ids: vec![scaled.clone()], sx: 1.5, sy: 1.0, sz: 1.0 });
    dispatch_original_fixture_command(&mut app.0, &command, &meta("local"), semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT, &mut semio_plugin::artifact_app_laws::fixture_identity(), app.1.cx()).await.expect("scale");
    settle(&mut app).await;
    let before = solid_volume(&app, &scaled);
    door(&mut app, 103.0, 20.0).await;
    close_to(solid_volume(&app, &scaled), before - door_opening());
    close(&mut app);
}

#[semio_framework_async_macros::async_test]
async fn reshaping_an_element_keeps_its_containment_relations_and_foreign_property_sets() {
    let text = |key: &str, value: &str| Property { key: key.into(), value: PsetValue::Text { value: value.into() } };
    let element = |id: &str| SemioModelElement { id: id.into(), class: ElementClass::Wall, placement: Default::default(), geometry: Default::default(), spatial_id: Some("storey-1".into()), psets: vec![PropertySet { name: "Pset_WallCommon".into(), properties: vec![text("FireRating", "REI90")] }, PropertySet { name: "cad.attributes".into(), properties: vec![text("note", "kept")] }] };
    let before = SemioModelSnapshot { elements: vec![element("wall-1"), element("wall-2")], relations: vec![ModelRelation { id: "rel-1".into(), kind: RelationKind::ContainedIn, from: "wall-1".into(), to: "storey-1".into() }], ..Default::default() };
    let models = CadPaneModels(vec![(CadPaneId::Building, "model".into(), before.clone())]);
    let object = cad_object_from_model_element(&before.elements[0]);
    let replacement = Replacement::new(vec![CreatedObject { object, geometry: Some(SemioBrepSnapshot::default()), attributes: Vec::new() }], vec!["wall-1".into()]);
    let entries = replacement_entries(&models, CadPaneId::Building, &replacement);
    assert!(matches!(entries.as_slice(), [CadToolEntry::Reshape { geometry: Some(_), .. }]), "{entries:?}");
    let mut after = before.clone();
    for (_, leaf) in semio_s_artifact_cad_cad_transform::cad_tool_yields(&models, &entries) {
        assert!(matches!(leaf.leaf, SemioModelMutation::SetElement(_)), "{:?}", leaf.leaf);
        let outcome = <SemioModelMutation as protocol::ColdMutation<SemioModelSnapshot>>::diff(&leaf.leaf, &after);
        after = protocol::apply_diff_cold(outcome.diff(), &after).expect("set-element applies");
    }
    assert_eq!(after.relations, before.relations);
    assert_eq!(after.elements[1], before.elements[1]);
    assert_eq!((after.elements[0].id.as_str(), &after.elements[0].class, &after.elements[0].spatial_id), ("wall-1", &ElementClass::Wall, &before.elements[0].spatial_id));
    for set in &before.elements[0].psets {
        assert!(after.elements[0].psets.contains(set), "{} survives", set.name);
    }

    let object = cad_object_from_model_element(&before.elements[0]);
    let openings = (OPENINGS_ATTRIBUTE.to_string(), semio_framework_value::DslValue::String("[]".into()));
    let replacement = Replacement::new(vec![CreatedObject { object, geometry: Some(SemioBrepSnapshot::default()), attributes: vec![openings] }], vec!["wall-1".into()]);
    let entries = replacement_entries(&models, CadPaneId::Building, &replacement);
    let [CadToolEntry::Reshape { element, .. }] = entries.as_slice() else { panic!("one reshape, got {entries:?}") };
    let kept = element.psets.iter().find(|set| set.name == "cad.attributes").expect("attributes");
    let keys: Vec<&str> = kept.properties.iter().map(|property| property.key.as_str()).collect();
    assert_eq!(keys, [OPENINGS_ATTRIBUTE, "note"], "a rewritten attribute set keeps what it does not name");

    let mut parametric = before.clone();
    parametric.elements[0].psets[1].properties.push(text("shape", "{}"));
    let models = CadPaneModels(vec![(CadPaneId::Building, "model".into(), parametric)]);
    let object = cad_object_from_model_element(&before.elements[0]);
    let replacement = Replacement::new(vec![CreatedObject { object, geometry: Some(SemioBrepSnapshot::default()), attributes: Vec::new() }], vec!["wall-1".into()]);
    let entries = replacement_entries(&models, CadPaneId::Building, &replacement);
    let [CadToolEntry::Reshape { element, .. }] = entries.as_slice() else { panic!("one reshape, got {entries:?}") };
    let kept = element.psets.iter().find(|set| set.name == "cad.attributes").expect("attributes");
    let keys: Vec<&str> = kept.properties.iter().map(|property| property.key.as_str()).collect();
    assert_eq!(keys, ["note"], "a reshaped body is no longer the parametric primitive its parameters describe");

    let mut parametric = before.clone();
    parametric.elements[0].psets[1].properties.push(text("shape", "{}"));
    let models = CadPaneModels(vec![(CadPaneId::Building, "model".into(), parametric)]);
    for (reflected, expected) in [(false, vec!["note", "shape"]), (true, vec!["note"])] {
        let mut object = cad_object_from_model_element(&before.elements[0]);
        object.id = "wall-copy".into();
        let copies = vec![Copied { id: "wall-copy".into(), source: "wall-1".into(), reflected }];
        let replacement = Replacement { copies, ..Replacement::new(vec![CreatedObject { object, geometry: None, attributes: Vec::new() }], Vec::new()) };
        let entries = replacement_entries(&models, CadPaneId::Building, &replacement);
        let [CadToolEntry::Create { element, .. }] = entries.as_slice() else { panic!("one create, got {entries:?}") };
        let kept = element.psets.iter().find(|set| set.name == "cad.attributes").expect("attributes");
        assert_eq!(kept.properties.iter().map(|property| property.key.as_str()).collect::<Vec<_>>(), expected, "a copy takes its source's attributes along");
    }
}

#[semio_framework_async_macros::async_test]
async fn a_refused_opening_leaves_the_document_unchanged_and_the_tool_keeps_its_picks() {
    let mut app = new_app().await;
    let wall_id = wall(&mut app, [100.0, 0.0], [104.0, 0.0]).await;
    let (uncut, parent) = (model(&app).await, app.snapshot().expect("snapshot"));
    choose(&mut app, "building.building.placeDoor").await;
    act(&mut app, "engagementInput", json!({ "value": "SetHeight2.7" })).await;
    act(&mut app, "engagementSubmit", json!({})).await;
    click_at(&mut app, 102.0, 0.0).await;
    click_at(&mut app, 102.0, 0.0).await;
    assert_eq!(model(&app).await, uncut);
    assert_eq!(app.snapshot().expect("snapshot"), parent);
    close_to(solid_volume(&app, &wall_id), 4.0 * 0.2 * 2.7);
    choose(&mut app, "undo.pick").await;
    act(&mut app, "engagementInput", json!({ "value": "SetHeight2.135" })).await;
    act(&mut app, "engagementSubmit", json!({})).await;
    click_at(&mut app, 102.0, 0.0).await;
    click_at(&mut app, 102.0, 0.0).await;
    close_to(solid_volume(&app, &wall_id), 4.0 * 0.2 * 2.7 - door_opening());
    close(&mut app);
}

/// 🖼️ LAW: a view draws what a tool reads from the scene. Window state carries a session without its scene, so the view gives it
/// back: the new edges of a fillet on a picked wall edge appear, and are gone without the scene.
#[semio_framework_async_macros::async_test]
async fn a_view_draws_the_new_edges_of_a_picked_wall_edge() {
    use semio_s_artifact_cad_cad_interaction::{apply_event, attach_scene, pick_for_tool, preview_viewport, start_session, CadEngagementScratch, SceneIndex};
    let mut app = new_app().await;
    let wall = wall(&mut app, [0.0, 0.0], [5.0, 0.0]).await;
    let (snapshot, children) = (app.snapshot().expect("snapshot"), app.test_child_content_view());
    let scene = cad_commit_scene(&snapshot, &children, CadPaneId::Building);
    let mut session = start_session("edit.fillet", CadPaneId::Building).expect("session");
    attach_scene(&mut session, std::sync::Arc::new(SceneIndex::build(&scene)));
    assert!(apply_event(&mut session, "start", None));
    pick_for_tool(&mut session, &scene, &format!("{wall}.edge.0"), None);
    session.scene = Default::default();
    let drawn = |session: &CadEngagementScratch| preview_viewport(session, semio_ui_locale::Terminology::Native).items.iter().filter(|item| item.get("kind").and_then(semio_framework_value::DslValue::as_str) == Some("segment")).count();
    assert_eq!(drawn(&session), 0, "without the scene nothing can be drawn");
    let runtime = CadPlayRuntime { engagement_session: Some(session), ..Default::default() };
    let view = CadPlayView::of(&snapshot, &children, runtime, CadInteractionSnapshot::default());
    assert!(drawn(view.runtime.engagement_session.as_ref().expect("session")) >= 4, "both borders and both ends of the fillet are drawn");
    drop((view, children));
    close(&mut app);
}

/// ⚖️ LAW: a door of each standard width takes exactly its own opening out of the wall.
#[semio_framework_async_macros::async_test]
async fn a_door_of_each_listed_width_cuts_its_own_opening() {
    for width in listed_widths() {
        let mut app = new_app().await;
        let wall_id = wall(&mut app, [100.0, 0.0], [104.0, 0.0]).await;
        let uncut = solid_volume(&app, &wall_id);
        choose(&mut app, "building.building.placeDoor").await;
        act(&mut app, "engagementInput", json!({ "value": format!("SetWidth{width}") })).await;
        act(&mut app, "engagementSubmit", json!({})).await;
        click_at(&mut app, 102.0, 0.0).await;
        click_at(&mut app, 102.0, 0.0).await;
        close_to(solid_volume(&app, &wall_id), uncut - width * preset("height") * 0.2);
        close(&mut app);
    }
}
