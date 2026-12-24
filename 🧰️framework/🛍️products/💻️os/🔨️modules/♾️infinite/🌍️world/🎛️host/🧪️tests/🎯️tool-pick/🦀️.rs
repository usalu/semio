//! 🎯️ Tool picking on the production pointer path, read from the fixture the React host reads (`🌐️World3dHost/🧪️tests/🧫️fixtures/🎯️tool-pick.json`).
//!
//! The fixture's screen has y pointing down with +y in the world, so a top view meets it mirrored: pointer `[x, y]` lies at `centre + [x, -y]`.

use semio_framework_test_fixtures::fixture_text;
use semio_os_infinite_world_bridge::{append_tool_pick_lines, sync_world3d_scene_selection};
use semio_os_infinite_world_components::{world3d_tool_pick_message, WorldToolPickElement, WorldToolPickMark};
use semio_os_infinite_world_cursors::{WorldInteractionAuthorityStep, TOOL_PICK_EDGE_SCREEN_PX, TOOL_PICK_VERTEX_SCREEN_PX};
use semio_os_infinite_world_host::{publish_oracle_mesh, step_world3d_interaction, with_world_step_context, world_test_gate, World3dState};
use semio_os_infinite_world_interaction::{enqueue_world3d_event, store_mesh, world3d_hover_clear_is_owed, world3d_interaction_front_generation};
use semio_os_infinite_world_model::{WorldInteractionIntent, WorldPointerContact};
use semio_os_infinite_world_scene::TerrainMeshOracleData;
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_theme::geometry::Rect;
use semio_ui_viewport::{Viewport3dOrthographicView, Viewport3dProjectionMode, Viewport3dProjectionOrientation, Viewport3dProjectionSpec};
use semio_ui_wgpu_input::PointerModifiers;
use serde_json::{json, Value};
use ui_scene::math::{CameraProjection3d, Instance3d, OrbitController, SceneDraw3d, Vec3};

const CENTRE: f32 = 1000.0;

fn corpus() -> Value {
    serde_json::from_str(fixture_text!("../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🎯️tool-pick.json")).expect("tool pick fixture parses")
}

fn numbers<T: serde::de::DeserializeOwned>(data: &Value, name: &str) -> Vec<T> {
    data.get(name).map(|values| serde_json::from_value(values.clone()).expect("fixture numbers")).unwrap_or_default()
}

fn placement<T: serde::de::DeserializeOwned>(row: &Value, name: &str) -> T {
    serde_json::from_value(row[name].clone()).expect("fixture placement")
}

fn world(corpus: &Value, instances: &[Value]) -> World3dState {
    let mut state = World3dState::new("cad/shape".into(), "cad".into());
    state.session.window_instance_id = Some("window-1".into());
    state.session.bounds = Rect::new(0.0, 0.0, CENTRE * 2.0, CENTRE * 2.0);
    state.session.pick_bounds = state.session.bounds;
    state.session.set_window_utility(Some("select"));
    state.session.declared_action_ids = ["worldToolPick", "worldPointerDown", "worldPointerMove", "worldPointerUp"].map(String::from).into();
    let mut camera = state.camera.orbit.to_camera();
    camera.position = Vec3::new(0.0, 0.0, 10.0);
    camera.target = Vec3::new(0.0, 0.0, 0.0);
    camera.up = Vec3::new(0.0, 1.0, 0.0);
    camera.projection = CameraProjection3d::Orthographic;
    camera.zoom = corpus["projection"]["scale"].as_f64().expect("fixture scale") as f32;
    state.camera.orbit = OrbitController::from_camera(&camera);
    state.camera.projection_spec = Viewport3dProjectionSpec { mode: Viewport3dProjectionMode::Orthographic {}, orientation: Viewport3dProjectionOrientation::Cardinal { view: Viewport3dOrthographicView::Top } };
    for mesh in corpus["meshes"].as_array().expect("fixture meshes") {
        let id = mesh["id"].as_str().expect("mesh id");
        if !instances.iter().any(|instance| instance["meshId"] == id) {
            continue;
        }
        let data = &mesh["data"];
        let lease = publish_oracle_mesh(TerrainMeshOracleData {
            positions: numbers(data, "positions"),
            normals: numbers(data, "normals"),
            indices: numbers(data, "indices"),
            face_ids: numbers(data, "faceIds"),
            vertex_ids: numbers(data, "vertexIds"),
            edge_positions: numbers(data, "edgePositions"),
            edge_ids: numbers(data, "edgeIds"),
            uvs: Vec::new(),
            colors: Vec::new(),
        });
        store_mesh(&mut state.session, &mut state.interaction, &mut state.authority, &mut state.scene, id.into(), lease);
    }
    for instance in instances {
        let id = instance["id"].as_str().expect("instance id").to_string();
        let mesh_key = instance["meshId"].as_str().expect("instance mesh").to_string();
        let mesh_version = *state.scene.mesh_versions.get(&mesh_key).expect("published mesh version");
        let model = Instance3d::model_from_trs(placement(instance, "position"), placement(instance, "rotation"), placement(instance, "scale"));
        if let Some(kind) = instance["pickKind"].as_str() {
            state.interaction.instance_pick_kinds.insert(id.clone(), kind.into());
        }
        if instance["componentPickable"] == false {
            state.interaction.component_unpickable_instance_ids.insert(id.clone());
        }
        if instance["disabled"] == true {
            state.selection.disabled_instance_ids.insert(id.clone());
        }
        if instance["provisional"] == true {
            state.selection.provisional_instance_ids.insert(id.clone());
        }
        let admitted = state.scene.draws.push(SceneDraw3d { mesh_key, mesh_version, instances: vec![Instance3d { component_source: None, id, model, color: [1.0; 4], selected: false, hovered: false, material: Default::default() }], shadow_role: Default::default() });
        assert!(admitted.is_ok(), "the draw registry admits the fixture");
    }
    state
}

fn ask(state: &mut World3dState, accept: &Value, picked: &[&str]) {
    let selection = json!({ "engagementSessionActive": true, "ids": ["kept"], "toolPick": { "accept": accept, "picked": picked } });
    sync_world3d_scene_selection(&mut state.session, &mut state.selection, &mut state.gumball, &mut state.scene, &selection.to_string());
}

fn at(pointer: &Value) -> [f32; 2] {
    let [x, y]: [f32; 2] = serde_json::from_value(pointer.clone()).expect("fixture pointer");
    [CENTRE + x, CENTRE - y]
}

fn send(state: &mut World3dState, intent: WorldInteractionIntent) {
    enqueue_world3d_event(&mut state.selection, &mut state.authority, intent).expect("the interaction queue admits a pointer intent");
}

fn press(state: &mut World3dState, [x, y]: [f32; 2], down: bool, contact: WorldPointerContact) {
    send(state, WorldInteractionIntent::pointer_button(x, y, down, 0, &PointerModifiers::default()).touched_by(contact));
}

fn glide(state: &mut World3dState, [x, y]: [f32; 2], dx: f32, down: bool) {
    send(state, WorldInteractionIntent::pointer_move(x, y, dx, 0.0, down, 0, &PointerModifiers::default()));
}

fn drain(state: &mut World3dState) -> Vec<ActionDescriptor> {
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    let mut actions = Vec::new();
    for _ in 0..4096 {
        let Some(generation) = world3d_interaction_front_generation(&state.camera, &state.authority) else { return actions };
        let step = with_world_step_context(1, |context| step_world3d_interaction(state, generation, &mut input, context));
        assert_ne!(step, WorldInteractionAuthorityStep::Fault, "a pick never faults the surface");
        while let Some(action) = input.take_action_step().expect("live action authority") {
            actions.push(action.into_descriptor().expect("bounded action materializes"));
        }
    }
    panic!("a pick terminates");
}

fn named(actions: &[ActionDescriptor], name: &str) -> Vec<Value> {
    actions.iter().filter(|action| action.action == name).map(|action| serde_json::to_value(action.args.as_ref().expect("arguments")).expect("json arguments")).collect()
}

fn element(name: &str) -> WorldToolPickElement {
    match name {
        "vertex" => WorldToolPickElement::Vertex,
        "edge" => WorldToolPickElement::Edge,
        "face" => WorldToolPickElement::Face,
        _ => WorldToolPickElement::Object,
    }
}

#[test]
fn a_click_takes_exactly_what_the_shared_fixture_says_and_hover_marks_the_same() {
    let _gate = world_test_gate();
    let corpus = corpus();
    assert_eq!(corpus["tolerancePx"], json!({ "vertex": TOOL_PICK_VERTEX_SCREEN_PX as u32, "edge": TOOL_PICK_EDGE_SCREEN_PX as u32 }));
    for case in corpus["cases"].as_array().expect("fixture cases") {
        let name = case["name"].as_str().expect("case name");
        let expected = &case["expected"];
        let mut state = world(&corpus, case["instances"].as_array().expect("case instances"));
        ask(&mut state, &case["accept"], &[]);
        glide(&mut state, at(&case["pointer"]), 0.0, false);
        assert!(named(&drain(&mut state), "interactionHover").is_empty(), "{name}: the shared hover stays silent");
        let picks = expected["type"] == "pick";
        let taken = picks.then(|| (expected["objectId"].as_str().expect("object").to_string(), expected["element"].as_str().expect("element").to_string(), expected["index"].as_u64().unwrap_or_default() as u32));
        assert_eq!(state.selection.tool_pick.hover, taken.as_ref().map(|(object, kind, index)| WorldToolPickMark { instance: object.clone(), element: element(kind), index: *index }), "{name}: hover");
        press(&mut state, at(&case["pointer"]), true, WorldPointerContact::Mouse);
        press(&mut state, at(&case["pointer"]), false, WorldPointerContact::Mouse);
        let actions = drain(&mut state);
        assert!(named(&actions, "interactionSelect").is_empty(), "{name}: the selection is never touched");
        assert_eq!(state.selection.selected_ids, ["kept"], "{name}");
        let sent = named(&actions, "worldToolPick");
        assert_eq!(sent.len(), usize::from(picks), "{name}");
        if let Some((object, kind, index)) = taken {
            assert_eq!(sent[0]["id"], if kind == "object" { object } else { format!("{object}.{kind}.{index}") }, "{name}");
            assert_eq!(sent[0]["granularity"], kind, "{name}");
            assert_eq!((&sent[0]["pane"], &sent[0]["surfaceId"], &sent[0]["windowId"]), (&json!("shape"), &json!("cad/shape"), &json!("window-1")), "{name}");
            assert_eq!(sent[0]["position"].as_array().map(Vec::len), Some(3), "{name}");
        }
        assert_eq!(named(&actions, "worldPointerDown").len(), usize::from(expected["type"] == "none"), "{name}: only a click on nothing reaches the drawing plane");
        assert_eq!(state.selection.tool_pick.refusal.as_deref(), expected["kind"].as_str(), "{name}: refusal");
    }
}

#[test]
fn outlines_have_the_pieces_the_shared_fixture_counts() {
    let _gate = world_test_gate();
    let corpus = corpus();
    let theme = semio_ui_theme::Theme::default();
    for case in corpus["outlines"].as_array().expect("fixture outlines") {
        let name = case["name"].as_str().expect("outline name");
        let id = case["instance"]["id"].as_str().expect("instance id");
        let kind = case["element"].as_str().expect("element");
        let index = case["index"].as_u64().unwrap_or_default() as u32;
        let pieces = case["segments"].as_u64().unwrap_or_default() + 3 * case["points"].as_u64().unwrap_or_default();
        let picked = if kind == "object" { id.to_string() } else { format!("{id}.{kind}.{index}") };
        let mut state = world(&corpus, std::slice::from_ref(&case["instance"]));
        ask(&mut state, &json!(["solid"]), &[&picked]);
        let count = |state: &World3dState| {
            let mut lines = Vec::new();
            append_tool_pick_lines(&state.selection, &state.interaction, &state.scene, &state.overlay, &theme, &mut lines, [1.0; 4]);
            lines.len() as u64 / 2
        };
        assert_eq!(count(&state), pieces, "{name}: picked");
        state.selection.tool_pick.hover = Some(WorldToolPickMark { instance: id.into(), element: element(kind), index });
        assert_eq!(count(&state), pieces * 2, "{name}: picked and hovered");
    }
}

#[test]
fn a_refusal_is_told_in_english_and_german_and_ends_with_the_next_question() {
    let _gate = world_test_gate();
    let corpus = corpus();
    for case in corpus["messages"].as_array().expect("fixture messages") {
        let accept: Vec<String> = serde_json::from_value(case["accept"].clone()).expect("accepted kinds");
        for (locale, text) in [("en", &case["en"]), ("de", &case["de"])] {
            assert_eq!(&json!(world3d_tool_pick_message(case["kind"].as_str().expect("kind"), &accept, locale)), text);
        }
    }
    let line = &corpus["cases"][0];
    let mut state = world(&corpus, line["instances"].as_array().expect("case instances"));
    ask(&mut state, &json!(["face"]), &[]);
    press(&mut state, at(&line["pointer"]), true, WorldPointerContact::Mouse);
    drain(&mut state);
    assert_eq!(state.selection.tool_pick.refusal_text("en").as_deref(), Some("Not accepted here: curve. Click: face."));
    assert_eq!(state.selection.tool_pick.refusal_text("de").as_deref(), Some("Hier nicht wählbar: Kurve. Anklickbar: Fläche."));
    ask(&mut state, &json!(["wire"]), &[]);
    assert_eq!(state.selection.tool_pick.refusal_text("en"), None, "another question clears the refusal");
}

#[test]
fn a_finger_picks_only_when_it_lifts_where_it_landed() {
    let _gate = world_test_gate();
    let corpus = corpus();
    let line = &corpus["cases"][0];
    let [x, y] = at(&line["pointer"]);
    use WorldPointerContact::{Finger, HeldFinger, Mouse};
    let picks = |run: &dyn Fn(&mut World3dState)| {
        let mut state = world(&corpus, line["instances"].as_array().expect("case instances"));
        ask(&mut state, &line["accept"], &[]);
        run(&mut state);
        let actions = drain(&mut state);
        assert!(named(&actions, "interactionSelect").is_empty());
        named(&actions, "worldToolPick").len()
    };
    assert_eq!(picks(&|state| press(state, [x, y], true, Mouse)), 1, "a mouse picks on the press");
    assert_eq!(picks(&|state| press(state, [x, y], true, Finger)), 0, "a finger that has not lifted yet picks nothing");
    assert_eq!(picks(&|state| { press(state, [x, y], true, Finger); glide(state, [x + 2.0, y], 2.0, true); press(state, [x + 2.0, y], false, Finger); }), 1, "a tap picks");
    assert_eq!(picks(&|state| { press(state, [x, y], true, Finger); glide(state, [x + 60.0, y], 60.0, true); glide(state, [x, y], -60.0, true); press(state, [x, y], false, Finger); }), 0, "a finger that travels picks nothing");
    assert_eq!(picks(&|state| { press(state, [x, y], true, HeldFinger); press(state, [x, y], false, HeldFinger); }), 0, "a long press picks nothing");
}

#[test]
fn a_finger_lifted_after_the_question_changed_picks_nothing() {
    let _gate = world_test_gate();
    let corpus = corpus();
    let line = &corpus["cases"][0];
    let mut state = world(&corpus, line["instances"].as_array().expect("case instances"));
    ask(&mut state, &line["accept"], &[]);
    press(&mut state, at(&line["pointer"]), true, WorldPointerContact::Finger);
    drain(&mut state);
    ask(&mut state, &json!(["wire"]), &[]);
    press(&mut state, at(&line["pointer"]), false, WorldPointerContact::Finger);
    assert!(named(&drain(&mut state), "worldToolPick").is_empty());
}

#[test]
fn moving_on_or_leaving_the_window_ends_the_hover_mark() {
    let _gate = world_test_gate();
    let corpus = corpus();
    let line = &corpus["cases"][0];
    let [x, y] = at(&line["pointer"]);
    let mut state = world(&corpus, line["instances"].as_array().expect("case instances"));
    ask(&mut state, &line["accept"], &[]);
    glide(&mut state, [x, y], 0.0, false);
    assert_eq!(named(&drain(&mut state), "worldPointerMove").len(), 1, "the drawing point still follows the pointer");
    assert!(state.selection.tool_pick.hover.is_some());
    glide(&mut state, [x, y - 300.0], 0.0, false);
    drain(&mut state);
    assert!(state.selection.tool_pick.hover.is_none(), "moved off");
    glide(&mut state, [x, y], 0.0, false);
    drain(&mut state);
    assert!(world3d_hover_clear_is_owed(&state.selection, &state.authority));
    send(&mut state, WorldInteractionIntent::pointer_leave(-1.0, -1.0));
    drain(&mut state);
    assert!(state.selection.tool_pick.hover.is_none(), "left the window");
    assert!(!world3d_hover_clear_is_owed(&state.selection, &state.authority));
}

#[test]
fn a_tool_that_leaves_empty_presses_to_the_selection_survives_a_long_press_that_drags() {
    let _gate = world_test_gate();
    let corpus = corpus();
    let line = &corpus["cases"][0];
    let [x, y] = at(&line["pointer"]);
    let shift = PointerModifiers { shift: true, ..PointerModifiers::default() };
    let mut state = world(&corpus, line["instances"].as_array().expect("case instances"));
    let selection = json!({ "engagementSessionActive": true, "engagementOnSelection": true, "toolPick": { "accept": line["accept"] } });
    sync_world3d_scene_selection(&mut state.session, &mut state.selection, &mut state.gumball, &mut state.scene, &selection.to_string());
    send(&mut state, WorldInteractionIntent::pointer_button(x, y, true, 0, &shift).touched_by(WorldPointerContact::HeldFinger));
    send(&mut state, WorldInteractionIntent::pointer_move(x + 40.0, y, 40.0, 0.0, true, 0, &shift));
    send(&mut state, WorldInteractionIntent::pointer_button(x + 40.0, y, false, 0, &shift));
    let actions = drain(&mut state);
    assert!(named(&actions, "worldToolPick").is_empty());
    assert!(named(&actions, "interactionSelect").is_empty());
}
