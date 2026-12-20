use super::*;
use semio_s_artifact_process_process3d_config::Process3dConfigSetCursor;

/// 🧹️ A gesture that places nothing leaves zero trace: no transaction, no edit.
#[semio_framework_async_macros::async_test]
async fn a_gesture_that_places_nothing_leaves_zero_trace() {
    assert!(process3d_world_commit("worldPointerDown", "seed", WorldToolRequest { mutations: Vec::new() }).expect("the world tool accepts the gesture").is_none());
}

/// 📤️ A placed world gesture is ONE edit stamped with its transaction, and the viewer's replay cursor (config, never
/// history) moves past the inserted step on the config lane of the same emit.
#[semio_framework_async_macros::async_test]
async fn a_world_gesture_emits_one_stamped_edit_and_moves_the_viewers_cursor() {
    use semio_plugin::{AppOperationContext, HistoryView};
    let snapshot = semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document();
    let history = HistoryView::empty();
    let operation = AppOperationContext { app_instance_id: 1, parent_document_id: "process3d-world".into(), operation_id: 1, generation: 0, canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: "world-seed".into() };
    let doc = ArtifactView::with_operation(&snapshot, &history, operation);
    let config = Process3dConfig { resolved_up_to: Some(0), ..Process3dConfig::default() };
    let cfg = ConfigView { snapshot: &config, window: None };
    let machine = &snapshot.workshop.machines[0];
    let capability = &machine.capabilities[0];
    let step = ProcessStep { id: "step-1".into(), label: "step".into(), input: snapshot.stock_id.clone(), enabled: true, origin: Some(StepOrigin { machine_id: machine.id.clone(), capability_id: capability.id.clone() }), measure: semio_s_artifact_process_process3d_inferences::measure_for_capability(capability, None) };
    let emit = world_emit("worldPointerDown", &doc, &cfg, step, Vec::new()).expect("the gesture emits");
    let transaction = emit.transaction.as_ref().expect("the gesture is a tool transaction");
    assert_eq!(transaction.tool, "s.process.process3d@1/*#editor#worldPointerDown");
    assert!(matches!(&emit.artifact_mutations[..], [Process3dMutation::CreateStep(create)] if create.index == 0), "the step lands at the viewer's cursor");
    assert_eq!(emit.config_mutations, vec![Process3dConfigMutation::SetCursor(Process3dConfigSetCursor{ value: Some(1) })], "the cursor moves past the new step on the config lane");
}

/// 🧲️ An armed capability placed by a pointer-down on the demo workshop emits one stamped step without leaking any retained map.
#[semio_framework_async_macros::async_test]
async fn an_armed_capability_pointer_down_places_one_step_on_the_demo_document() {
    use semio_plugin::{AppOperationContext, HistoryView};
    use semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document;
    let snapshot = default_document();
    let history = HistoryView::empty();
    let operation = AppOperationContext { app_instance_id: 1, parent_document_id: "process3d-world".into(), operation_id: 1, generation: 0, canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: "world-seed".into() };
    let doc = ArtifactView::with_operation(&snapshot, &history, operation);
    let config = Process3dConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let view = semio_plugin::ViewModel { active_utility_id: Some(placement::PLACE_CAPABILITY_UTILITY.into()), ..semio_plugin::ViewModel::new(semio_plugin::Locale::En, semio_plugin::Terminology::Native) };
    let ctx = semio_s_artifact_process_process3d_kit::Process3dDispatchCtx { interaction: Default::default(), view_state: Some(&view) };
    let machine = snapshot.workshop.machines.iter().find(|machine| machine.id == "saw").expect("the demo workshop installs the generic saw");
    let chosen = Some((machine.id.as_str(), "cut"));
    let emit = world_pointer_down::handle_placement(&world_pointer_down::WorldPointerDown { position: [0.1, 0.0, 0.15] }, &doc, &cfg, &ctx, chosen).expect("the placement emits");
    assert!(matches!(&emit.artifact_mutations[..], [Process3dMutation::CreateStep(_)]));
}

/// 📳️ A pointer gesture uses the same fresh-stock immersion proof as direct submission.
#[semio_framework_async_macros::async_test]
async fn vibration_pointer_placement_requires_a_valid_immersion() {
    use semio_plugin::{AppOperationContext, HistoryView};
    use semio_s_artifact_process_process3d_model::snapshot::{CapabilityParameter, CatalogText, MeasureRecipe, ParameterUnit, StockMaterial, WorkingSolid};
    let mut snapshot = semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document();
    snapshot.stock_payload.material = Some(StockMaterial::FreshConcrete);
    snapshot.stock_payload.solid = WorkingSolid::Box { width: 1.2, depth: 1.0, height: 0.5 };
    snapshot.stock_pose.position = [0.0, 0.0, 0.25];
    snapshot.step_payloads.clear();
    let machine = &mut snapshot.workshop.machines[0];
    machine.id = "pokerVibrator".into();
    let capability = &mut machine.capabilities[0];
    capability.id = "vibrate".into();
    capability.recipe = MeasureRecipe::VibrateConcrete { needle_radius: "needleRadius".into(), needle_length: "needleLength".into(), immersion_depth: "immersionDepth".into(), action_radius: "actionRadius".into(), duration: "duration".into() };
    capability.parameters = [("needleRadius", 0.03, ParameterUnit::Length), ("needleLength", 0.6, ParameterUnit::Length), ("immersionDepth", 0.4, ParameterUnit::Length), ("actionRadius", 0.4, ParameterUnit::Length), ("duration", 15.0, ParameterUnit::Duration)].into_iter().map(|(id, value, unit)| CapabilityParameter { id: id.into(), label: CatalogText::new(id, id), value, unit, min: 0.001, max: 100.0, step: 0.001 }).collect();
    capability.rules.clear();
    let history = HistoryView::empty();
    let operation = AppOperationContext { app_instance_id: 1, parent_document_id: "vibration-world".into(), operation_id: 1, generation: 0, canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: "vibration".into() };
    let doc = ArtifactView::with_operation(&snapshot, &history, operation);
    let config = Process3dConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let view = semio_plugin::ViewModel { active_utility_id: Some(placement::PLACE_CAPABILITY_UTILITY.into()), ..semio_plugin::ViewModel::new(semio_plugin::Locale::En, semio_plugin::Terminology::Native) };
    let ctx = semio_s_artifact_process_process3d_kit::Process3dDispatchCtx { interaction: Default::default(), view_state: Some(&view) };
    let chosen = Some(("pokerVibrator", "vibrate"));
    let place = |position| world_pointer_down::handle_placement(&world_pointer_down::WorldPointerDown { position }, &doc, &cfg, &ctx, chosen).unwrap();
    assert!(matches!(&place([0.0, 0.0, 0.5]).artifact_mutations[..], [Process3dMutation::CreateStep(_)]));
    assert!(place([0.59, 0.0, 0.5]).artifact_mutations.is_empty());
}

/// ✂️ A world click cuts only a certified steel sheet within the blade span.
#[semio_framework_async_macros::async_test]
async fn shear_pointer_placement_requires_a_valid_sheet_and_cut() {
    use semio_plugin::{AppOperationContext, HistoryView};
    use semio_s_artifact_process_process3d_model::snapshot::{CapabilityParameter, CatalogText, MeasureRecipe, ParameterUnit, StockMaterial, WorkingSolid};
    let mut snapshot = semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document();
    snapshot.stock_payload.material = Some(StockMaterial::MildSteel);
    snapshot.stock_payload.solid = WorkingSolid::Box { width: 0.8, depth: 0.6, height: 0.004 };
    snapshot.stock_pose.position = [0.0, 0.0, 0.002];
    snapshot.step_payloads.clear();
    let machine = &mut snapshot.workshop.machines[0];
    machine.id = "guillotineShear".into();
    let capability = &mut machine.capabilities[0];
    capability.id = "shear".into();
    capability.recipe = MeasureRecipe::ShearSheet { gap: "gap".into(), length: "length".into(), max_thickness: "rating".into(), rake: "rake".into() };
    capability.parameters = [("gap", 0.0005, ParameterUnit::Length), ("length", 1.25, ParameterUnit::Length), ("rating", 0.006, ParameterUnit::Length), ("rake", 0.03490658503988659, ParameterUnit::Angle)].into_iter().map(|(id, value, unit)| CapabilityParameter { id: id.into(), label: CatalogText::new(id, id), value, unit, min: 0.0, max: 10.0, step: 0.001 }).collect();
    capability.rules.clear();
    let history = HistoryView::empty();
    let operation = AppOperationContext { app_instance_id: 1, parent_document_id: "shear-world".into(), operation_id: 1, generation: 0, canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: "shear".into() };
    let doc = ArtifactView::with_operation(&snapshot, &history, operation);
    let config = Process3dConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let view = semio_plugin::ViewModel { active_utility_id: Some(placement::PLACE_CAPABILITY_UTILITY.into()), ..semio_plugin::ViewModel::new(semio_plugin::Locale::En, semio_plugin::Terminology::Native) };
    let ctx = semio_s_artifact_process_process3d_kit::Process3dDispatchCtx { interaction: Default::default(), view_state: Some(&view) };
    let chosen = Some(("guillotineShear", "shear"));
    let place = |position| world_pointer_down::handle_placement(&world_pointer_down::WorldPointerDown { position }, &doc, &cfg, &ctx, chosen).unwrap();
    assert!(matches!(&place([0.0, 0.075, 0.004]).artifact_mutations[..], [Process3dMutation::CreateStep(_)]));
    assert!(place([0.0, 0.3, 0.004]).artifact_mutations.is_empty());
}

/// 📐️ A pointer gesture bends only a certified steel sheet within press capacity.
#[semio_framework_async_macros::async_test]
async fn air_bend_pointer_placement_requires_a_valid_sheet_and_stroke() {
    use semio_plugin::{AppOperationContext, HistoryView};
    use semio_s_artifact_process_process3d_model::snapshot::{CapabilityParameter, CatalogText, MeasureRecipe, ParameterUnit, StockMaterial, WorkingSolid};
    let mut snapshot = semio_s_artifact_process_process3d_model::standards::v1::subsets::any::io::text::snapshot::default_document();
    snapshot.stock_payload.material = Some(StockMaterial::MildSteel);
    snapshot.stock_payload.solid = WorkingSolid::Box { width: 0.8, depth: 0.6, height: 0.004 };
    snapshot.stock_pose.position = [0.0, 0.0, 0.002];
    snapshot.step_payloads.clear();
    let machine = &mut snapshot.workshop.machines[0];
    machine.id = "pressBrake".into();
    let capability = &mut machine.capabilities[0];
    capability.id = "airBend".into();
    capability.recipe = MeasureRecipe::AirBend { die_opening: "die".into(), bend_length: "length".into(), max_stroke: "stroke".into(), bend_radius: "radius".into(), bend_angle: "angle".into(), max_thickness: "rating".into(), table_length: "table".into() };
    capability.parameters = [("die", 0.032, ParameterUnit::Length), ("length", 1.25, ParameterUnit::Length), ("stroke", 0.03, ParameterUnit::Length), ("radius", 0.008, ParameterUnit::Length), ("angle", std::f64::consts::FRAC_PI_2, ParameterUnit::Angle), ("rating", 0.01, ParameterUnit::Length), ("table", 2.0, ParameterUnit::Length)].into_iter().map(|(id, value, unit)| CapabilityParameter { id: id.into(), label: CatalogText::new(id, id), value, unit, min: 0.0001, max: 10.0, step: 0.0001 }).collect();
    capability.rules.clear();
    let history = HistoryView::empty();
    let operation = AppOperationContext { app_instance_id: 1, parent_document_id: "brake-world".into(), operation_id: 1, generation: 0, canonical_base_revision: [0; 32], retained: Default::default(), authoring_seed: "brake".into() };
    let doc = ArtifactView::with_operation(&snapshot, &history, operation);
    let config = Process3dConfig::default();
    let cfg = ConfigView { snapshot: &config, window: None };
    let view = semio_plugin::ViewModel { active_utility_id: Some(placement::PLACE_CAPABILITY_UTILITY.into()), ..semio_plugin::ViewModel::new(semio_plugin::Locale::En, semio_plugin::Terminology::Native) };
    let ctx = semio_s_artifact_process_process3d_kit::Process3dDispatchCtx { interaction: Default::default(), view_state: Some(&view) };
    let chosen = Some(("pressBrake", "airBend"));
    let place = |position| world_pointer_down::handle_placement(&world_pointer_down::WorldPointerDown { position }, &doc, &cfg, &ctx, chosen).unwrap();
    assert!(matches!(&place([0.0, 0.05, 0.004]).artifact_mutations[..], [Process3dMutation::CreateStep(_)]));
    assert!(place([0.0, 0.295, 0.004]).artifact_mutations.is_empty());
}

/// 🪚️ The ghost uses the exact profile intersection, rather than offsets at the centreline endpoints.
#[test]
fn band_saw_preview_uses_the_proven_profile_edges() {
    use semio_s_artifact_process_process3d_inferences::band_saw::{BandSawSettings,resolve_band_saw};
    use semio_s_artifact_process_process3d_model::snapshot::Pose;
    let settings = BandSawSettings { kerf:0.0015,blade_width:0.01,minimum_radius:0.04,throat_depth:0.44,max_cut_height:0.3 };
    let pose = Pose { position:[0.08,0.06,0.02], ..Pose::default() };
    let path=[[0.0,0.0],[0.07071067811865475-0.08,0.07071067811865475-0.06],[-0.02,0.02]];
    let plan=resolve_band_saw(settings,&path,&pose,[[0.0,0.0,0.0],[0.08,0.08,0.02]],true).unwrap();
    let json=placement::band_saw_ghost_json(&plan,"ok");
    let segments: serde_json::Value=serde_json::from_str(&json).unwrap();
    let rows=segments.as_array().unwrap();
    for profile in &plan.pieces {
        let start=profile.outline[profile.arc_index];
        assert!(rows.iter().any(|row| row["from"][0].as_f64().is_some_and(|x|(x-start[0]).abs()<1e-12) && row["from"][1].as_f64().is_some_and(|y|(y-start[1]).abs()<1e-12)));
    }
    assert!(rows.iter().any(|row| row["from"][2].as_f64()==Some(0.0) && row["to"][2].as_f64()==Some(0.02)));
}
