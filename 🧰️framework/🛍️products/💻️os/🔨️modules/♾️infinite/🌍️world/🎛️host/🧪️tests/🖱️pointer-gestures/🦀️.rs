//! 🧪️ host tests (🖱️pointer-gestures): compiled against the `testkit` surface of the world crates.

use semio_os_infinite_world_model::{WORLD_INTERACTION_ID_BYTE_CAPACITY, WORLD_INTERACTION_OBJECT_CAPACITY, WORLD_INTERACTION_TOPOLOGY_BYTE_CAPACITY, world_mesh_ownership_grant, WorldCatalogueDropPreviewRecord, WorldInteractionObjectKind, WorldInteractionStep};
use semio_os_infinite_world_components::{World3dRelocatePlane, World3dRelocateSession};
use semio_os_infinite_world_cursors::{render_pick_viewport, resolved_domain_id, selection_method_wire_str, WorldMarqueeGesture, WorldMarqueePublishJob, WorldMarqueeResult, WorldMarqueeResultPages, WorldRayPickCursor, WorldRayPickPurpose};
use semio_framework_test_fixtures::fixture_text;
#[cfg(any(test, feature = "testkit"))]
use semio_os_infinite_world_scene::TerrainMeshOracleData;
use semio_os_infinite_world_bridge::{world3d_scene_instance_interactions_are_bounded, World3dDynamicRetirement, World3dSceneInstanceEntry};
use semio_os_infinite_world_interaction::{INTERACTION_TARGETS_EMPTY, plan_world3d_camera_settle, plan_world3d_wheel, publish_world3d_plan_step, store_mesh, world_merge_code};
use semio_os_infinite_world_bridge::{world3d_begin_relocate_drag, world3d_cancel_relocate_drag, world3d_end_relocate_drag, world3d_relocate_active, world3d_relocate_mode};
use semio_os_infinite_world_host::World3dState;
use semio_ui_declaration::layout::ActionDescriptor;
use ui_scene::math::{Instance3d, Mat4, mesh3d_allocate_step, mesh3d_begin, mesh3d_seal, mesh3d_write_edge, mesh3d_write_u32, mesh3d_write_vec3, mesh3d_write_vec4, Mesh3dField, Mesh3dLease, Mesh3dSchema, Mesh3dWriteToken, SceneDraw3d, Vec3};
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress};
use semio_framework::SelectionMethod;

/// 📖️ Reads one test input at run time (relative to the package manifest) so it does not count as an embedded compile input.

/// 📖️ Reads several test inputs at run time and joins them into the one text the unsplit sources formed.
fn read_joined(paths: &[&str]) -> &'static str {
    let mut joined = String::new();
    for path in paths {
        joined.push_str(fixture_text!(path));
    }
    Box::leak(joined.into_boxed_str())
}

pub(crate) fn take_actions(input: &mut semio_ui_wgpu_input::InputState<ActionDescriptor>) -> Vec<ActionDescriptor> {
    let mut actions = Vec::new();
    while let Some(action) = input.take_action_step().expect("action authority live") {
        actions.push(action.into_descriptor().expect("bounded action materializes"));
    }
    actions
}


use semio_os_infinite_world_host::with_world_step_context;
use semio_os_infinite_world_host::{allocate_oracle_mesh, mesh_oracle_from_buffers, publish_oracle_mesh, publish_oracle_mesh_at_revision};


fn world_original_fixture_grant()->semio_framework_value::RetainedCloneGrant{
    let law:serde_json::Value=serde_json::from_str(fixture_text!("../../../🧪️tests/🔬️unit/🧫️retained-attributes.json")).unwrap();let axes=&law["grant"];
    semio_framework_value::RetainedCloneGrant{maximum_items:axes["items"].as_u64().unwrap()as usize,maximum_copy_bytes:axes["copyBytes"].as_u64().unwrap()as usize,maximum_capacity_bytes:axes["capacityBytes"].as_u64().unwrap()as usize,maximum_release_bytes:axes["releaseBytes"].as_u64().unwrap()as usize,maximum_depth:axes["depth"].as_u64().unwrap()as usize}
}

#[allow(non_snake_case)]
fn POINTER_GESTURES() -> &'static str {
    fixture_text!("../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🖱️pointer-gestures.json")
}

fn fixture() -> serde_json::Value {
    serde_json::from_str(POINTER_GESTURES()).expect("pointer gesture fixture parses")
}

fn gesture(id: &str) -> serde_json::Value {
    fixture()["gestures"].as_array().expect("gesture list").iter().find(|case| case["id"] == id).unwrap_or_else(|| panic!("fixture case {id}")).clone()
}

/// 🧫️ A `World3dState` carrying the fixture's own scene: its mesh, both rendered instances, their
/// shared topology target and the bound interaction domain.
fn fixture_state() -> World3dState {
    let scene = fixture()["scene"].clone();
    let mut state = World3dState::new(scene["surfaceId"].as_str().expect("surfaceId").into(), scene["controllerId"].as_str().expect("controllerId").into());
    state.session.bound_domain_id = Some(scene["domainId"].as_str().expect("domainId").into());
    state.session.bound_domain_granularity_id = Some(scene["domainGranularityId"].as_str().expect("domainGranularityId").into());
    let numbers = |value: &serde_json::Value| value.as_array().expect("number list").iter().map(|entry| entry.as_f64().expect("number") as f32).collect::<Vec<f32>>();
    let mesh = scene["meshes"].as_array().expect("mesh list")[0].clone();
    let data = mesh_oracle_from_buffers(numbers(&mesh["data"]["positions"]), numbers(&mesh["data"]["normals"]), mesh["data"]["indices"].as_array().expect("index list").iter().map(|entry| entry.as_u64().expect("index") as u32).collect());
    let mesh_key = mesh["id"].as_str().expect("mesh id").to_string();
    store_mesh(&mut state.session, &mut state.interaction, &mut state.authority, &mut state.scene, mesh_key.clone(), publish_oracle_mesh(data));
    let mesh_version = *state.scene.mesh_versions.get(&mesh_key).expect("mesh version");
    let mut instances = Vec::new();
    for instance in scene["instances"].as_array().expect("instance list") {
        let id = instance["id"].as_str().expect("instance id").to_string();
        let target = instance["interactionId"].as_str().expect("instance interactionId").to_string();
        let position = numbers(&instance["position"]);
        let mut model = Mat4::identity();
        model.cols[3][0] = position[0];
        model.cols[3][1] = position[1];
        model.cols[3][2] = position[2];
        state.interaction.instance_interaction_ids.insert(id.clone(), target);
        if let Some(granularity) = instance["interactionGranularityId"].as_str() {
            state.interaction.instance_interaction_granularity_ids.insert(id.clone(), granularity.to_string());
        }
        instances.push(Instance3d { component_source: None, id, model, color: [1.0; 4], selected: false, hovered: false, material: Default::default() });
    }
    state.scene.draws.push(SceneDraw3d { mesh_key, mesh_version, instances, shadow_role: Default::default() });
    state
}

/// 🎯️ A ray straight down onto one rendered instance, in the mesh's own world space — the fixture's
/// quad lies in the `z = 0` plane, so `-Z` from above hits whichever instance the model sits under.
fn instance_ray(state: &World3dState, instance_id: &str) -> (Vec3, Vec3) {
    let instance = state.scene.draws.iter().flat_map(|draw| draw.instances.iter()).find(|instance| instance.id == instance_id).expect("rendered instance");
    let translation = instance.model.cols[3];
    (Vec3::new(translation[0], translation[1], translation[2] + 4.0), Vec3::new(0.0, 0.0, -1.0))
}

fn ray_cursor(state: &World3dState, purpose: WorldRayPickPurpose, origin: Vec3, direction: Vec3, merge: u8) -> WorldRayPickCursor {
    WorldRayPickCursor {
        revision: state.session.interaction_revision,
        generation: 1,
        purpose,
        origin,
        direction,
        local_x: 0.0,
        local_y: 0.0,
        viewport: render_pick_viewport(&state.session),
        view_projection: ui_scene::math::projection_spec_view_proj(&state.camera.orbit.to_camera(), state.camera.projection_spec, render_pick_viewport(&state.session).w, render_pick_viewport(&state.session).h),
        projection_spec: state.camera.projection_spec,
        draw: 0,
        instance: 0,
        primitive: 0,
        mesh: None,
        mesh_probe: 0,
        merge,
        best: None,
        pick_target: 0,
        best_target: None,
        complete: false,
        faulted: false,
    }
}

/// 🏁️ Drives one bounded pick to completion and returns the descriptor it published, if any.
fn publish_pick(state: &mut World3dState, mut cursor: WorldRayPickCursor) -> Option<ActionDescriptor> {
    let mut turns = 0;
    while with_world_step_context(1, |context| cursor.step(&state.session, &state.selection, &state.interaction, &state.scene, 1, context)) != WorldInteractionStep::Complete {
        turns += 1;
        assert!(turns < 256, "bounded pick terminates");
    }
    let mut plan = cursor.finish_plan(&state.session, &state.selection, &state.interaction, &state.scene, 1).expect("live pick")?;
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    let mut turns = 0;
    while with_world_step_context(1, |context| publish_world3d_plan_step(&mut state.session, &mut state.camera, &mut state.selection, &mut state.scene, &mut plan, 1, &mut input, context)).expect("bounded publication") != WorldInteractionStep::Complete {
        turns += 1;
        assert!(turns < 64, "bounded publication terminates");
    }
    take_actions(&mut input).into_iter().next()
}

fn arg<'a>(action: &'a ActionDescriptor, key: &str) -> &'a str {
    action.args.as_ref().and_then(|args| args.get(key)).and_then(|value| value.as_str()).unwrap_or_else(|| panic!("action {} carries a text arg {key}, got {:?}", action.action, action.args))
}

/// 🎯️ The `targets` arg as the framework's own decoder reads it: `DslValue::as_str` then
/// `serde_json`. A structured array answers `as_str` with `None`, which is exactly the defect.
fn decoded_targets(action: &ActionDescriptor) -> serde_json::Value {
    serde_json::from_str(arg(action, "targets")).expect("targets is JSON text")
}

#[test]
fn the_instance_interaction_carrier_is_schema_bounded_and_retires_one_entry_per_step() {
    let _gate = semio_os_infinite_world_host::world_test_gate();
    let scene = fixture()["scene"].clone();
    let parsed: Vec<World3dSceneInstanceEntry> = serde_json::from_value(scene["instances"].clone()).expect("shared instance records satisfy the native carrier");
    assert!(scene["instances"].to_string().len() <= WORLD_INTERACTION_TOPOLOGY_BYTE_CAPACITY, "the encoded fixture is inside the existing topology-byte authority");
    assert!(world3d_scene_instance_interactions_are_bounded(&parsed));
    assert_eq!(parsed[0].interaction_granularity_id, None, "the first instance exercises scene fallback");
    assert_eq!(parsed[1].interaction_granularity_id.as_deref(), Some("node"), "the second instance carries the schema-first override");

    let mut overlong = parsed.clone();
    overlong[0].interaction_granularity_id = Some("g".repeat(WORLD_INTERACTION_ID_BYTE_CAPACITY + 1));
    assert!(!world3d_scene_instance_interactions_are_bounded(&overlong), "an override beyond the existing interaction-id byte authority is refused");
    let mut overfull = vec![parsed[0].clone(); WORLD_INTERACTION_OBJECT_CAPACITY + 1];
    assert!(!world3d_scene_instance_interactions_are_bounded(&overfull), "an instance carrier beyond the existing interaction-object authority is refused");
    overfull.clear();

    let mut state = fixture_state();
    let initial = state.interaction.instance_interaction_ids.len() + state.interaction.instance_interaction_granularity_ids.len();
    let mut retirement = World3dDynamicRetirement { phase: 6, blocked: None };
    let mut steps = 0;
    while !with_world_step_context(1,|context|retirement.step(&mut state.selection, &mut state.interaction, &mut state.scene, &mut state.bridge,context)) {
        steps += 1;
        assert!(steps <= initial + 3, "interaction carrier retirement remains one entry or phase transition per step");
    }
    assert_eq!(steps, initial + 3);
    assert!(state.interaction.instance_interaction_ids.is_empty() && state.interaction.instance_interaction_granularity_ids.is_empty());
    assert!(retirement.terminal_is_empty());
}

/// 🔍️ The pre-fix shape used the RENDER id and hardcoded `object`; both must differ
/// from the fixture's declared topology target on every case.
#[test]
fn an_instance_pick_selects_the_topology_target_at_its_declared_granularity() {
    let _gate = semio_os_infinite_world_host::world_test_gate();
    for id in ["instance-pick-replaces", "instance-pick-additive", "instance-pick-subtractive", "instance-pick-subtractive-on-command", "instance-pick-invertive", "second-instance-of-one-topology-id-pick"] {
        let case = gesture(id);
        let expect = case["expect"].clone();
        let mut state = fixture_state();
        let (origin, direction) = instance_ray(&state, case["instanceId"].as_str().expect("instanceId"));
        let merge = world_merge_code(case["modifiers"]["shiftKey"].as_bool().unwrap_or(false), case["modifiers"]["ctrlKey"].as_bool().unwrap_or(false), case["modifiers"]["metaKey"].as_bool().unwrap_or(false));
        let cursor = ray_cursor(&state, WorldRayPickPurpose::Instance, origin, direction, merge);
        let action = publish_pick(&mut state, cursor).unwrap_or_else(|| panic!("{id} publishes an action"));
        assert_eq!(action.action, expect["action"].as_str().expect("action id"), "{id}");
        assert_eq!(arg(&action, "domainId"), expect["domainId"].as_str().expect("domainId"), "{id}");
        assert_eq!(arg(&action, "merge"), expect["merge"].as_str().expect("merge"), "{id}");
        assert_eq!(arg(&action, "method"), expect["method"].as_str().expect("method"), "{id}");
        assert_eq!(decoded_targets(&action), expect["targets"], "{id}");

        let render_id = case["instanceId"].as_str().expect("instanceId");
        let topology_id = expect["targets"][0]["id"].as_str().expect("expected target id");
        assert_ne!(render_id, topology_id, "{id}: the fixture's own scene renders the target under a different id");
        assert_ne!(expect["targets"][0]["granularity"].as_str().expect("granularity"), "object", "{id}: the old hardcoded pick granularity cannot satisfy the fixture");
    }
}

#[test]
fn an_instance_hover_reports_the_resolved_granularity_on_the_pointer_channel() {
    let _gate = semio_os_infinite_world_host::world_test_gate();
    for id in ["instance-hover", "instance-hover-override"] {
        let case = gesture(id);
        let expect = case["expect"].clone();
        let mut state = fixture_state();
        let (origin, direction) = instance_ray(&state, case["instanceId"].as_str().expect("instanceId"));
        let cursor = ray_cursor(&state, WorldRayPickPurpose::Hover, origin, direction, 0);
        let action = publish_pick(&mut state, cursor).expect("hover publishes an action");
        assert_eq!(action.action, expect["action"].as_str().expect("action id"), "{id}");
        assert_eq!(arg(&action, "domainId"), expect["domainId"].as_str().expect("domainId"), "{id}");
        assert_eq!(arg(&action, "channel"), expect["channel"].as_str().expect("channel"), "{id}");
        assert_eq!(decoded_targets(&action), expect["targets"], "{id}");
        assert_eq!(state.selection.local_hover_id.as_deref(), expect["targets"][0]["id"].as_str(), "{id}: the local marker is the topology target");
        assert_eq!(state.selection.local_hover_granularity_id.as_deref(), expect["targets"][0]["granularity"].as_str(), "{id}: local hover retains the exact target pair");
    }
}

fn retire_grouped_hover_fixture(state: &mut World3dState) {
    assert!(semio_os_infinite_world_bridge::begin_world3d_dynamic_retirement(&mut state.session, &mut state.camera, &mut state.retirement, &mut state.scene, &mut state.assets));
    for _ in 0..4096 {
        if with_world_step_context(1, |context| semio_os_infinite_world_host::step_world3d_dynamic_retirement(state, context).expect("funded world retirement")) {
            break;
        }
    }
    assert!(semio_os_infinite_world_host::world3d_dynamic_retirement_terminal_is_empty(state));
}

#[test]
fn an_authored_instance_hover_group_publishes_on_the_native_pointer_channel() {
    let _gate = semio_os_infinite_world_host::world_test_gate();
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🎯️grouped-hover.json")).unwrap();
    for case in law["cases"].as_array().unwrap() {
        let mut state = fixture_state();
        let mut authored = case["instance"].clone();
        authored["meshId"] = state.scene.draws.get(0).unwrap().mesh_key.clone().into();
        let instance: World3dSceneInstanceEntry = serde_json::from_value(authored).unwrap();
        let draw = state.scene.draws.get_mut(0).unwrap();
        draw.instances[0].id = instance.id.clone();
        let position = instance.position.unwrap_or([0.0; 3]);
        for (axis, coordinate) in position.into_iter().enumerate() {
            draw.instances[0].model.cols[3][axis] = coordinate as f32;
        }
        let peer = &law["cases"][if instance.id == "axis@!ivector#in-0" { 1 } else { 0 }]["instance"];
        let peer: World3dSceneInstanceEntry = serde_json::from_value(peer.clone()).unwrap();
        draw.instances[1].id = peer.id.clone();
        draw.instances[1].model = Mat4::identity();
        let (origin, direction) = instance_ray(&state, &instance.id);
        state.session.bound_domain_granularity_id = case["defaultGranularity"].as_str().map(str::to_owned);
        state.interaction.instance_interaction_ids = instance.interaction_id.clone().map(|id| (instance.id.clone(), id)).into_iter().collect();
        state.interaction.instance_interaction_granularity_ids = instance.interaction_granularity_id.clone().map(|id| (instance.id.clone(), id)).into_iter().collect();
        state.interaction.instance_hover_targets = [(instance.id.clone(), instance.hover_targets.clone()), (peer.id, peer.hover_targets)]
            .into_iter().filter_map(|(id, targets)| targets.map(|targets| (id, targets))).collect();
        let hover = |state: &mut World3dState, origin| {
            let cursor = ray_cursor(state, WorldRayPickPurpose::Hover, origin, direction, 0);
            publish_pick(state, cursor)
        };
        let expected = &case["expected"];
        let action = hover(&mut state, origin).expect("instance hover publishes");
        assert_eq!(action.action, "interactionHover");
        assert_eq!(arg(&action, "channel"), "pointer");
        assert_eq!(&decoded_targets(&action), expected, "{}", case["name"]);
        if let Some(expected_paint) = case["expectedPaint"].as_array() {
            semio_os_infinite_world_host::apply_runtime_draw_flags(&mut state.selection, &mut state.interaction, &mut state.scene);
            let painted: std::collections::HashSet<_> = state.scene.draws.iter().flat_map(|draw| &draw.instances)
                .filter(|instance| instance.hovered).map(|instance| instance.id.as_str()).collect();
            assert_eq!(painted, expected_paint.iter().filter_map(serde_json::Value::as_str).collect(), "{}", case["name"]);
        }
        assert!(hover(&mut state, origin).is_none());
        let cursor = ray_cursor(&state, WorldRayPickPurpose::Instance, origin, direction, 0);
        let click = publish_pick(&mut state, cursor).expect("instance click publishes");
        assert_eq!(decoded_targets(&click), serde_json::json!([{
            "id": instance.interaction_id.as_deref().unwrap_or(&instance.id),
            "granularity": instance.interaction_granularity_id.as_deref().or(case["defaultGranularity"].as_str()).unwrap(),
        }]));
        if instance.hover_targets.is_some() {
            state.interaction.instance_hover_targets.remove(&instance.id);
            let updated = hover(&mut state, origin).expect("changed group with same primary publishes");
            assert_eq!(decoded_targets(&updated), decoded_targets(&click));
            state.interaction.instance_hover_targets.insert(instance.id.clone(), instance.hover_targets.unwrap());
            assert_eq!(&decoded_targets(&hover(&mut state, origin).unwrap()), expected);
        }
        let clear = hover(&mut state, Vec3::new(500.0, 500.0, 4.0)).expect("hover clear publishes");
        assert_eq!(decoded_targets(&clear), serde_json::json!([]));
        assert_eq!(&decoded_targets(&hover(&mut state, origin).unwrap()), expected);
        retire_grouped_hover_fixture(&mut state);
    }
}

#[test]
fn authored_hover_groups_obey_escaped_payload_and_utf8_identifier_credits() {
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../../../../📺️renderer/🧑‍🎨engine/🧱️elements/🌐️World3dHost/🧪️tests/🧫️fixtures/🎯️grouped-hover.json")).unwrap();
    let limits = &law["limits"];
    let rows: Vec<_> = (0..limits["oversizedUniqueTargets"].as_u64().unwrap()).map(|index| {
        serde_json::json!({ "granularity": "handle", "id": format!("{}{index}", limits["oversizedTargetText"].as_str().unwrap()) })
    }).collect();
    let parse = |targets| serde_json::from_value::<World3dSceneInstanceEntry>(serde_json::json!({ "id": "instance", "meshId": "mesh", "hoverTargets": targets })).unwrap().hover_targets;
    assert!(serde_json::to_string(&rows).unwrap().len() > limits["payloadBytes"].as_u64().unwrap() as usize);
    assert!(parse(serde_json::json!(rows)).is_none());
    let duplicate = serde_json::json!({ "granularity": "handle", "id": "same" });
    assert!(parse(serde_json::json!(vec![duplicate; WORLD_INTERACTION_OBJECT_CAPACITY + 1])).is_none());
    let length = limits["idBytes"].as_u64().unwrap() as usize;
    let id = "ä".repeat(length / 2);
    let rows = serde_json::json!([{ "granularity": "face", "id": id }]);
    assert_eq!(serde_json::from_str::<serde_json::Value>(&parse(rows.clone()).unwrap()).unwrap(), rows);
    assert!(parse(serde_json::json!([{ "granularity": "face", "id": format!("{id}a") }])).is_none());
}

#[test]
fn authored_hover_falls_back_when_the_action_cannot_fit_the_group() {
    let _gate = semio_os_infinite_world_host::world_test_gate();
    let mut state = fixture_state();
    let cap = semio_ui_action::ACTION_STRING_BYTE_CAPACITY;
    state.session.controller_id = "c".repeat(cap);
    state.session.bound_domain_id = Some("d".repeat(cap));
    state.session.window_instance_id = Some("w".repeat(cap));
    let instance = state.scene.draws.get(0).unwrap().instances[0].id.clone();
    let rows: Vec<_> = (0..14).map(|index| {
        serde_json::json!({ "granularity": "granular!", "id": format!("{}{index:02}", "x".repeat(WORLD_INTERACTION_ID_BYTE_CAPACITY - 2)) })
    }).collect();
    let record: World3dSceneInstanceEntry = serde_json::from_value(serde_json::json!({ "id": instance, "meshId": "mesh", "hoverTargets": rows })).unwrap();
    state.interaction.instance_hover_targets.insert(instance.clone(), record.hover_targets.expect("the group fits the target string"));
    let (origin, direction) = instance_ray(&state, &instance);
    let cursor = ray_cursor(&state, WorldRayPickPurpose::Hover, origin, direction, 0);
    let hover = publish_pick(&mut state, cursor).expect("the ordinary target fits the action");
    let cursor = ray_cursor(&state, WorldRayPickPurpose::Instance, origin, direction, 0);
    let click = publish_pick(&mut state, cursor).unwrap();
    assert_eq!(decoded_targets(&hover), decoded_targets(&click));
    retire_grouped_hover_fixture(&mut state);
}

#[test]
fn a_background_click_clears_with_an_empty_target_list_rather_than_a_silence() {
    let _gate = semio_os_infinite_world_host::world_test_gate();
    let case = gesture("background-click-clears");
    let expect = case["expect"].clone();
    let mut state = fixture_state();
    let cursor = ray_cursor(&state, WorldRayPickPurpose::Instance, Vec3::new(500.0, 500.0, 4.0), Vec3::new(0.0, 0.0, -1.0), 0);
    let action = publish_pick(&mut state, cursor).expect("a background click still dispatches");
    assert_eq!(action.action, expect["action"].as_str().expect("action id"));
    assert_eq!(arg(&action, "merge"), expect["merge"].as_str().expect("merge"));
    assert_eq!(arg(&action, "method"), expect["method"].as_str().expect("method"));
    assert_eq!(decoded_targets(&action), expect["targets"]);
}

#[test]
fn a_marquee_release_replaces_with_the_deduplicated_topology_targets() {
    let _gate = semio_os_infinite_world_host::world_test_gate();
    let case = gesture("marquee-release-replaces");
    let expect = case["expect"].clone();
    let mut state = fixture_state();
    state.session.interaction_revision = 3;
    state.interaction.interaction_objects.revision = 3;
    let mut results = WorldMarqueeResultPages::default();
    for instance in state.scene.draws[0].instances.clone() {
        let token = state.interaction.interaction_objects.admit(3, WorldInteractionObjectKind::Instance, &instance.id, None, instance.model, [0.0; 8], None).expect("marquee object token");
        assert!(results.push(WorldMarqueeResult::Object(token), instance.id.len()), "both rendered instances are admitted");
    }
    let gesture_state = WorldMarqueeGesture::new(3, 1, [0.0, 0.0]);
    let mut job = WorldMarqueePublishJob::new(2, gesture_state, results, false, false);
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    let mut turns = 0;
    while with_world_step_context(1, |context| job.step(&state.session, &state.interaction, 2, &mut input, context)).expect("bounded marquee publication") != WorldInteractionStep::Complete {
        turns += 1;
        assert!(turns < 128, "bounded marquee publication terminates");
    }
    let action = take_actions(&mut input).into_iter().next().expect("marquee publishes an action");
    assert_eq!(action.action, expect["action"].as_str().expect("action id"));
    assert_eq!(arg(&action, "domainId"), expect["domainId"].as_str().expect("domainId"));
    assert_eq!(arg(&action, "merge"), expect["merge"].as_str().expect("merge"));
    assert_eq!(decoded_targets(&action), expect["targets"], "only exact granularity/id pairs collapse; one id under two granularities remains two targets");
}

/// 🧭️ The zoom itself publishes nothing — the wire report is the SETTLE's, one per gesture, the
/// trailing debounce React's `dispatchWorldCameraDebounced` keeps (`WorldCameraSync`).
///
/// 🪟️ `windowId`, never `surfaceId`: the shell resolves `ActionAddress::window_instance_id` from
/// this argument, and a World3d surface IS keyed by its window instance id.
#[test]
fn a_camera_gesture_addresses_the_window_that_owns_the_surface() {
    let _gate = semio_os_infinite_world_host::world_test_gate();
    let case = gesture("orbit-completes-into-one-setcamera");
    let mut state = fixture_state();
    let mut plan = plan_world3d_wheel(&state.session, &state.camera, 1, 200.0).expect("bounded wheel plan");
    let mut input = semio_ui_wgpu_input::InputState::<ActionDescriptor>::default();
    let mut turns = 0;
    while with_world_step_context(1, |context| publish_world3d_plan_step(&mut state.session, &mut state.camera, &mut state.selection, &mut state.scene, &mut plan, 1, &mut input, context)).expect("bounded publication") != WorldInteractionStep::Complete {
        turns += 1;
        assert!(turns < 64, "bounded publication terminates");
    }
    assert!(take_actions(&mut input).is_empty(), "a navigation step never publishes per move");
    let mut settle = plan_world3d_camera_settle(&state.session, &state.camera, 2).expect("a moved camera owes one settle");
    let mut turns = 0;
    while with_world_step_context(1, |context| publish_world3d_plan_step(&mut state.session, &mut state.camera, &mut state.selection, &mut state.scene, &mut settle, 2, &mut input, context)).expect("bounded publication") != WorldInteractionStep::Complete {
        turns += 1;
        assert!(turns < 64, "bounded settle terminates");
    }
    let published = take_actions(&mut input);
    assert_eq!(published.iter().map(|action| action.action.as_str()).collect::<Vec<_>>(), vec!["noteWorldNavigation", "setCamera"], "the un-debounced navigation report lands ahead of the debounced camera report, exactly as React journals it");
    let action = published.into_iter().nth(1).expect("a camera gesture publishes its report");
    assert_eq!(action.action, case["expect"]["action"].as_str().expect("action id"));
    assert_eq!(arg(&action, "windowId"), fixture()["scene"]["surfaceId"].as_str().expect("surfaceId"));
    assert!(action.args.as_ref().and_then(|args| args.get("surfaceId")).is_none(), "the pre-fix `surfaceId` address is gone, not merely joined by `windowId`");
    let camera = action.args.as_ref().and_then(|args| args.get("camera")).expect("the pose nests under `camera`");
    assert!(
        camera.get("position").is_some() && camera.get("target").is_some() && camera.get("zoom").is_some() && camera.get("up").is_some(),
        "the pose carries React's `{{position, target, zoom, up}}` — never `fov`, which the guest camera value has no member for"
    );
    assert!(camera.get("fov").is_none(), "`fov` is gone from the wire, not merely joined by `zoom`");
    println!("pointer-gestures orbit-completes-into-one-setcamera: windowId={} camera={:?}", arg(&action, "windowId"), camera);
}

/// 🧮️ A marquee page with NO targets still writes the two bytes of `[]`, and its reservation says so.
///
/// ⚖️ `targets` became JSON TEXT, so the array's own punctuation is part of the action's byte
/// credits. `page_credit` charged the delimiters PER TARGET, which is zero for an empty page — and
/// the two-byte shortfall surfaced on the LAST string of the action (`method`), faulting the whole
/// publish. Measured on 6118 as `world3d interaction … leave step=Fault` with
/// `active=MarqueePublish[page=0 stage=5 targets=2b]`
/// (ticket 26/09/09/PROCEDURAL-3D-END-TO-END, `📓️wgpu-world3d-interaction-2026-09-13.md`).
#[test]
fn an_empty_marquee_page_reserves_the_bytes_of_its_own_empty_array() {
    let _gate = semio_os_infinite_world_host::world_test_gate();
    let state = fixture_state();
    let job = WorldMarqueePublishJob::new(2, WorldMarqueeGesture::new(state.session.interaction_revision, 1, [0.0, 0.0]), WorldMarqueeResultPages::default(), false, false);
    let base = semio_ui_action::checked_action_string_bytes(&[state.session.controller_id.as_str(), "interactionSelect", "domainId", resolved_domain_id(&state.session), "targets", "merge", job.merge, "method", selection_method_wire_str(SelectionMethod::Rectangle)])
        .expect("base action bytes");
    let credit = job.page_credit(&state.session, &state.interaction, 0).expect("empty page credit");
    assert_eq!(credit - base, INTERACTION_TARGETS_EMPTY.len(), "an empty page reserves exactly the `[]` it writes");
    println!("pointer-gestures empty-marquee-credit: base={base} credit={credit} array={}", INTERACTION_TARGETS_EMPTY.len());
}

/// ⎋️ React binds Escape as a CAPTURE-phase `keydown` while `relocateMode` is on and calls
/// `endRelocateDrag(null)`, which drops the ghost and dispatches NOTHING
/// (`🌐️World3dHost/🟦️.tsx:6873-6881`). It answers `false` when no drag was live, so the key falls
/// through to the chord table.
#[test]
fn escape_cancels_a_live_relocate_drag_and_commits_nothing() {
    let _gate = semio_os_infinite_world_host::world_test_gate();
    let mut state = fixture_state();
    assert!(!world3d_cancel_relocate_drag(&mut state.session, &mut state.camera, &mut state.gumball, &mut state.scene), "with no live drag Escape is not consumed");
    state.gumball.relocate = Some(World3dRelocateSession { object_id: "o1".into(), origin: [0.0, 0.0, 0.0], from: [0.0, 0.0, 0.0], plane: World3dRelocatePlane::Z, mesh_key: "mesh".into(), preview_model: ui_scene::math::Mat4::identity() });
    state.gumball.catalogue_drop_preview = Some(WorldCatalogueDropPreviewRecord { object_kind: "o1".into(), mesh_url: None, origin: [1.0, 1.0, 0.0] });
    assert!(world3d_cancel_relocate_drag(&mut state.session, &mut state.camera, &mut state.gumball, &mut state.scene), "a live drag consumes the key");
    assert!(!world3d_relocate_active(&state.gumball), "the session is gone");
    assert!(state.gumball.catalogue_drop_preview.is_none(), "the ghost is gone");
    assert!(world3d_end_relocate_drag(&mut state.session, &mut state.camera, &mut state.gumball, &mut state.scene, Some((0.0, 0.0))).is_none(), "a cancelled drag has nothing left to commit");
}

/// 🚚️ `activeUtility === "worldRelocate"` is React's `relocateMode`, and it is the ONLY state in
/// which a press arms the gesture.
#[test]
fn only_the_world_relocate_utility_arms_the_gesture() {
    let _gate = semio_os_infinite_world_host::world_test_gate();
    let mut state = fixture_state();
    state.session.active_utility = "select".into();
    assert!(!world3d_relocate_mode(&state.session));
    assert!(!world3d_begin_relocate_drag(&mut state.session, &mut state.camera, &mut state.selection, &mut state.gumball, &mut state.scene, 10.0, 10.0), "the select utility never arms a relocate");
    state.session.active_utility = "worldRelocate".into();
    assert!(world3d_relocate_mode(&state.session));
}
//#endregion WorldRelocateGestureLaws
