fn field_input(field:&str,source:&str)->semio_framework_value::DslValue{let mut accepted=|_|true;let mut control=semio_framework_value_native_owned::native_decoding::NativeDecodeControl::new(64*1024,&mut accepted);crate::text::field_input::parse_layer_field_input(field,source,&mut control).unwrap()}
use super::*;
use crate::text::apply_drawing_mutation;
use semio_s_artifact_draw_drawing_model::create_drawing_shape_layer_rect;
use semio_s_artifact_draw_drawing_model::default_drawing_document;
use semio_s_artifact_draw_drawing_model::create_drawing_path_layer;
use protocol::os_spr::protocol_laws::{assert_fatal_never_applies, assert_missing_target_is_error, assert_mutation_diff_absorb_law, assert_mutation_inverse_law, assert_outcome_policy_matrix};
use protocol::{ColdMutation, Mutation, SemanticMutation};

fn base_document() -> DrawingSnapshot {
    let mut doc = default_drawing_document("mutations-test", None);
    doc.layers.push(create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Rect")).to_string().into()).expect("nonempty authored identity"), "Rect"));
    doc
}

#[semio_framework_async_macros::async_test]
async fn set_layer_visible_inverse_law() {
    let base = base_document();
    let layer_id = semio_s_artifact_draw_drawing_model::layer_id(&base.layers[0]).clone();
    let mutation: DrawingMutation = set_layer_visible(layer_id.into(), false);
    assert_mutation_inverse_law(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn rename_layer_inverse_law() {
    let base = base_document();
    let layer_id = semio_s_artifact_draw_drawing_model::layer_id(&base.layers[0]).clone();
    let mutation: DrawingMutation = rename_layer(layer_id.into(), "Renamed".into());
    assert_mutation_inverse_law(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn create_layer_inverse_law() {
    let base = base_document();
    let mutation: DrawingMutation = create_layer(None, None, create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("New")).to_string().into()).expect("nonempty authored identity"), "New", Vec::new().into()));
    assert_mutation_inverse_law(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn delete_layer_inverse_law() {
    let base = base_document();
    let layer_id = semio_s_artifact_draw_drawing_model::layer_id(&base.layers[0]).clone();
    let mutation: DrawingMutation = delete_layer(layer_id.into());
    assert_mutation_inverse_law(&base, &mutation).await;
}

/// 🗣️ The copy carries the name suffix its mutation names, so a German copy reads "Kopie" and an English one "copy".
#[test]
fn duplicate_layer_names_the_copy_with_its_own_suffix() {
    let base = base_document();
    let layer_id = semio_s_artifact_draw_drawing_model::layer_id(&base.layers[0]).clone();
    let source_name = semio_s_artifact_draw_drawing_model::layer_base(&base.layers[0]).name.to_string_owner();
    for suffix in [" copy", " Kopie"] {
        let payload = semio_s_artifact_draw_drawing_structure::duplicate_layer::mutation::DuplicateLayer { layer_id: layer_id.clone(), identities: vec![semio_s_artifact_draw_drawing_model::identity::DrawingIdentityAssignment{source:layer_id.clone(),target:"duplicate-target".into()}].into(), name_suffix: suffix.into() };
        let duplicate = semio_s_artifact_draw_drawing_model::clone_drawing_layer_node(&base.layers[0], &payload.name_suffix.to_string_owner(), &payload.identities).expect("clone");
        assert_eq!(semio_s_artifact_draw_drawing_model::layer_base(&duplicate).name.to_string_owner(), format!("{source_name}{suffix}"));
    }
}

#[semio_framework_async_macros::async_test]
async fn duplicate_layer_inverse_law() {
    let base = base_document();
    let layer_id = semio_s_artifact_draw_drawing_model::layer_id(&base.layers[0]).clone();
    let mutation: DrawingMutation = duplicate_layer(layer_id.clone(),vec![semio_s_artifact_draw_drawing_model::identity::DrawingIdentityAssignment{source:layer_id.clone(),target:"duplicate-target".into()}].into()," copy".into());
    assert_mutation_inverse_law(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn reorder_layer_inverse_law() {
    let mut base = base_document();
    base.layers.push(create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Second")).to_string().into()).expect("nonempty authored identity"), "Second", Vec::new().into()));
    let layer_id = semio_s_artifact_draw_drawing_model::layer_id(&base.layers[0]).clone();
    let mutation: DrawingMutation = reorder_layer(layer_id.into(), None, 1);
    assert_mutation_inverse_law(&base, &mutation).await;
}

#[semio_framework_async_macros::async_test]
async fn set_layer_opacity_diff_absorb_law() {
    let base = base_document();
    let layer_id = semio_s_artifact_draw_drawing_model::layer_id(&base.layers[0]).clone();
    let d1 = ColdMutation::diff(&set_layer_opacity::<DrawingMutation>(layer_id.clone().into(), 0.5), &base).diff().clone();
    let mid = protocol::apply_diff_cold(&d1, &base).expect("valid mutation diff");
    let d2 = ColdMutation::diff(&set_layer_opacity::<DrawingMutation>(layer_id.into(), 0.25), &mid).diff().clone();
    assert_mutation_diff_absorb_law(&base, d1, d2).await;
}

//#region 🧪️OutcomeLaws
/// ⚖️ `📋️contract-freeze.md` §C2 laws, per verb family: `assert_missing_target_is_error`/
/// `assert_fatal_never_applies` below, `assert_outcome_policy_matrix` cases further down (delete,
/// rename, set, create).
#[semio_framework_async_macros::async_test]
async fn delete_missing_layer_is_a_target_missing_error() {
    let base = base_document();
    assert_missing_target_is_error(&base, &delete_layer::<DrawingMutation>("does-not-exist".into())).await;
}

#[semio_framework_async_macros::async_test]
async fn rename_missing_layer_is_a_target_missing_error() {
    let base = base_document();
    assert_missing_target_is_error(&base, &rename_layer::<DrawingMutation>("does-not-exist".into(), "New Name".into())).await;
}

#[semio_framework_async_macros::async_test]
async fn set_layer_opacity_missing_layer_is_a_target_missing_error() {
    let base = base_document();
    assert_missing_target_is_error(&base, &set_layer_opacity::<DrawingMutation>("does-not-exist".into(), 0.5)).await;
}

#[semio_framework_async_macros::async_test]
async fn create_layer_duplicate_id_never_applies() {
    let base = base_document();
    let duplicate = create_layer::<DrawingMutation>(None, None, base.layers[0].clone());
    assert_fatal_never_applies(&duplicate.diff(&base)).await;
}

#[semio_framework_async_macros::async_test]
async fn delete_layer_outcome_obeys_the_policy_matrix() {
    let base = base_document();
    let layer_id = semio_s_artifact_draw_drawing_model::layer_id(&base.layers[0]).clone();
    assert_outcome_policy_matrix(&base, &delete_layer::<DrawingMutation>(layer_id.into())).await;
}

#[semio_framework_async_macros::async_test]
async fn rename_layer_outcome_obeys_the_policy_matrix() {
    let base = base_document();
    let layer_id = semio_s_artifact_draw_drawing_model::layer_id(&base.layers[0]).clone();
    assert_outcome_policy_matrix(&base, &rename_layer::<DrawingMutation>(layer_id.into(), "Renamed".into())).await;
}

#[semio_framework_async_macros::async_test]
async fn set_layer_opacity_outcome_obeys_the_policy_matrix() {
    let base = base_document();
    let layer_id = semio_s_artifact_draw_drawing_model::layer_id(&base.layers[0]).clone();
    assert_outcome_policy_matrix(&base, &set_layer_opacity::<DrawingMutation>(layer_id.into(), 0.5)).await;
}

#[semio_framework_async_macros::async_test]
async fn create_layer_outcome_obeys_the_policy_matrix() {
    let base = base_document();
    assert_outcome_policy_matrix(&base, &create_layer::<DrawingMutation>(None, None, create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("New")).to_string().into()).expect("nonempty authored identity"), "New", Vec::new().into()))).await;
}
//#endregion 🧪️OutcomeLaws

#[semio_framework_async_macros::async_test]
async fn dispatch_registers_semantic_descriptors() {
    register_drawing_mutation_descriptors(::semio_framework_schema_state::StateClass::Artifact).expect("mutation descriptor registration");
    for kind in DrawingMutation::kinds() {
        assert!(protocol::is_approved_verb(kind.verb), "verb '{}' must be in APPROVED_VERBS", kind.verb);
        assert_eq!(kind.entity, match kind.kind { "set-artboard" => "artboard", "update-image" => "image", "set-shape-coordinate" => "shape", "import-image-asset" | "remove-image-asset" => "image-asset", "update-path-geometry" => "path", "update-text" => "text", "set-group-isolation" => "group", "drag-layers" | "rotate-layers" | "scale-layers" => "layers", "drag-path-points" => "path-points", _ => "layer" });
    }
    assert_eq!(DrawingMutation::kinds().len(), KINDS.len());
}

#[test]
fn field_patch_validation_fixtures() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎛️field-patch/🔣️.json")).unwrap();
    let document = base_document();
    let id = semio_s_artifact_draw_drawing_model::layer_id(&document.layers[0]);
    for case in cases.as_array().unwrap() {
        let patch = &case["patch"];
        let value = semio_framework_pack_json::to_dsl_value(&semio_framework_pack_json::parse(&patch["value"].to_string(), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap());
        let group_document = DrawingSnapshot { layers: vec![semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Group")).to_string().into()).expect("nonempty authored identity"), "Group")].into(), ..Default::default() };
        let (target, target_id) = if patch["field"] == "isolation" { (&group_document, semio_s_artifact_draw_drawing_model::layer_id(&group_document.layers[0])) } else { (&document, id) };
        let operation = drawing_op_for_layer_field(target, target_id, patch["field"].as_str().unwrap(), &value);
        assert_eq!(operation.is_some(), case["accepted"].as_bool().unwrap(), "{case}");
        if patch["field"] == "rotationDegrees" {
            let DrawingMutation::UpdateLayerTransform(update) = operation.unwrap() else { panic!("rotation must use a semantic transform mutation") };
            assert!((update.transform.rotation - std::f64::consts::FRAC_PI_2).abs() < 1e-12);
        }
    }
}

#[test]
fn stroke_fields_preserve_appearance_and_undo() {
    use protocol::{ColdMutation, Mutation};
    let original = DrawingSnapshot { layers: vec![create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Stroke target")).to_string().into()).expect("nonempty authored identity"), "Stroke target")].into(), ..Default::default() };
    let id = semio_s_artifact_draw_drawing_model::layer_id(&original.layers[0]);
    let mut document = original.clone();
    for (field, input) in [("strokeWidth", "3"), ("strokeColor", "#123456"), ("strokeCap", "round"), ("strokeJoin", "bevel"), ("strokeDash", "8")] {
        let value = field_input(field, input);
        let operation = drawing_op_for_layer_field(&document, id, field, &value).unwrap();
        let inverse = operation.inverse(&document).expect("valid retained mutation inverse fixture");
        let before = document.clone();
        apply_drawing_mutation(&mut document, &operation).unwrap();
        let mut undone = document.clone();
        for undo in inverse { apply_drawing_mutation(&mut undone, &undo).unwrap(); }
        assert_eq!(undone, before);
    }
    let stroke = semio_s_artifact_draw_drawing_model::layer_base(&document.layers[0]).attributes.stroke.as_ref().unwrap();
    assert_eq!((stroke.width, stroke.cap.as_str(), stroke.join.as_str()), (3.0, "round", "bevel"));
    assert_eq!(stroke.dash, Some([8.0].into_iter().collect()));
    let scene = semio_s_artifact_draw_drawing_scene::preparation::testkit::scene_nodes(&document);
    assert_eq!(scene.iter().find_map(|node| node.stroke.as_ref()), Some(stroke));
    assert_eq!(field_input("name", "123"), semio_framework_value::DslValue::String("123".into()));
}

#[test]
fn text_field_edits_preserve_numeric_strings_and_other_facets() {
    use protocol::{ColdMutation, Mutation};
    let layer = semio_s_artifact_draw_drawing_model::create_drawing_text_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Text")).to_string().into()).expect("nonempty authored identity"), "Text");
    let id = semio_s_artifact_draw_drawing_model::layer_id(&layer).clone();
    let mut document = DrawingSnapshot { layers: vec![layer].into(), ..Default::default() };
    for (field, input) in [("textContent", "123"), ("textContent", "Grüße 🌍\nHello"), ("textSize", "36")] {
        let before = document.clone();
        let mutation = drawing_op_for_layer_field(&document, &id, field, &field_input(field, input)).unwrap();
        let inverse = mutation.inverse(&document).expect("valid retained mutation inverse fixture");
        apply_drawing_mutation(&mut document, &mutation).unwrap();
        let DrawingLayerNode::Text(text) = &document.layers[0] else { panic!("Expected text") };
        if field == "textContent" { assert_eq!(text.content, input); assert_eq!(text.size, 24.0); }
        else { assert_eq!(text.size, 36.0); assert_eq!(text.content, "Text"); }
        for undo in inverse { apply_drawing_mutation(&mut document, &undo).unwrap(); }
        assert_eq!(document, before);
    }
    assert!(drawing_op_for_layer_field(&document, &id, "textSize", &field_input("textSize", "0")).is_none());
    let shape = base_document();
    assert!(drawing_op_for_layer_field(&shape, semio_s_artifact_draw_drawing_model::layer_id(&shape.layers[0]), "textContent", &field_input("textContent", "123")).is_none());
}

#[test]
fn all_inspector_blend_modes_preserve_other_fields_and_undo() {
    let cases: serde_json::Value = serde_json::from_str(include_str!("../../../../🧪️tests/🧫️fixtures/🧬️mutations/🎛️field-patch/🔣️.json")).unwrap();
    let original = base_document();
    let id = semio_s_artifact_draw_drawing_model::layer_id(&original.layers[0]);
    for case in cases.as_array().unwrap().iter().filter(|case| case["patch"]["field"] == "blendMode" && case["accepted"] == true) {
        let mode = case["patch"]["value"].as_str().unwrap();
        let operation = drawing_op_for_layer_field(&original, id, "blendMode", &field_input("blendMode", mode)).unwrap();
        let inverse = operation.inverse(&original).expect("valid retained mutation inverse fixture");
        let mut document = original.clone();
        apply_drawing_mutation(&mut document, &operation).unwrap();
        let mut expected = original.clone();
        semio_s_artifact_draw_drawing_model::layer_base_mut(&mut expected.layers[0]).blend_mode = mode.into();
        assert_eq!(document, expected, "{mode}");
        for undo in inverse { apply_drawing_mutation(&mut document, &undo).unwrap(); }
        assert_eq!(document, original, "{mode}");
    }
}

//#region ⏪️TimeTravel
/// 🗺️ A drawing with two rects and a two-anchor path, plus the selection-transform log the canvas tool would have
/// committed over it — one leaf of every relative kind, then a downstream drag that depends on all of them.
fn selection_history() -> (DrawingSnapshot, Vec<DrawingMutation>) {
    let mut base = base_document();
    base.layers.push(create_drawing_shape_layer_rect(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Other")).to_string().into()).expect("nonempty authored identity"), "Other"));
    base.layers.push(create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Spine")).to_string().into()).expect("nonempty authored identity"), "Spine", vec![semio_s_artifact_draw_drawing_model::PathSegment::Move { to: [0.0, 0.0] }, semio_s_artifact_draw_drawing_model::PathSegment::Line { to: [10.0, 0.0] }].into()));
    let [_, rect, other, spine] = [0, 1, 2, 3].map(|index| semio_s_artifact_draw_drawing_model::layer_id(&base.layers[index]).clone());
    let anchor = DrawingPathPointTarget { layer_id: spine.clone().into(), index: 1, point: semio_s_artifact_draw_drawing_geometry::editing::PathPoint::Anchor };
    let log = vec![
        drag_layers([rect.clone()].into_iter().collect(), 10.0, 0.0),
        rotate_layers([rect.clone(), other.clone()].into_iter().collect(), 0.0, 0.0, std::f64::consts::FRAC_PI_2),
        scale_layers([other].into_iter().collect(), 0.0, 0.0, 2.0, 2.0),
        drag_path_points(vec![anchor].into(), 0.0, 5.0),
        drag_layers([rect, spine].into_iter().collect(), 1.0, 1.0),
    ];
    (base, log)
}

/// ⏪️ Opens a standalone store over `base`, commits `log` one edit per leaf, supersedes the leaf at `index` with
/// `edited` and drives the Report replay to its end: the preview base is the fold of the prefix, the replay is the
/// fresh fold of the edited log, and an overwrite finalizes exactly that state. Returns the report.
async fn replay_history_edit(base: &DrawingSnapshot, log: &[DrawingMutation], index: usize, edited: &DrawingMutation) -> protocol::ReplayReport {
    use protocol::OpBinary;
    let mut store = store::ArtifactStore::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot, DrawingMutation>(semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA, "selection-time-travel", base.clone(), None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer), protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.expect("the store opens");
    store.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().expect("funded bounded document owners"));
    for mutation in log {
        store.dispatch(store::os_store::store_schema::ArtifactCommand::Apply { mutations: vec![mutation.clone()], transaction: None }, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("a selection transform applies");
    }
    let ids: Vec<protocol::MutationId> = store.mutation_ops().expect("applied operations").into_iter().map(|operation| operation.mutation_id).collect();
    assert_eq!(ids.len(), log.len(), "one applied operation per committed leaf");
    let drafts: protocol::HistoryInputDrafts = [(ids[index].clone(), protocol::InputReplacement::Input { schema: semio_s_artifact_draw_drawing_model::DRAWING_DOCUMENT_SCHEMA.into(), payload: edited.encode_op().expect("the edited leaf encodes") })].into_iter().collect();
    let mut prefix = base.clone();
    for mutation in &log[..index] {
        apply_drawing_mutation(&mut prefix, mutation).expect("the prefix folds");
    }
    let preview = store.state_before(&ids[index], &drafts).expect("the preview base folds");
    assert_eq!(preview.as_ref(), &prefix, "the preview base is the state right before the edited leaf, nothing downstream");
    let mut replay = store.begin_report_replay(&drafts, Some(&ids[index])).expect("the replay begins at the edited leaf");
    assert!(matches!(replay.step(store.replay_edits(), &mut || false).expect("the replay steps"), store::os_store::replay::ReplayStep::Finished(_)));
    let result = replay.finish().expect("a finished replay yields its result");
    let report = store.replay_report(&result).expect("report");
    let mut fresh = base.clone();
    for (position, mutation) in log.iter().enumerate() {
        let mutation = if position == index { edited } else { mutation };
        if !mutation.diff(&fresh).messages().iter().any(|message| matches!(message.level, semio_framework_diagnostic::Severity::Error | semio_framework_diagnostic::Severity::Fatal)) {
            apply_drawing_mutation(&mut fresh, mutation).expect("the edited log folds");
        }
    }
    assert_eq!(result.state().expect("the replay reached a state").as_ref(), &fresh, "the replay equals the fresh fold of the edited log");
    if !report.blocks_finalize() {
        store.commit_finished_replay(result, store::HistoryFinalization::Overwrite, &mut semio_plugin::artifact_app_laws::fixture_identity()).await.expect("overwrite commits");
        assert_eq!(store.snapshot_ref(), &fresh, "the overwritten history folds to the edited state");
    } else {
        result.retire_unscheduled().expect("refused history releases its replay state");
    }
    semio_os_store_test_support::close_plain_test_store(&mut store);
    report
}

/// ⏪️ Time travel edits each relative selection leaf's inputs, never the canvas tool: re-offsetting the drag,
/// re-pivoting the rotation, re-factoring the scale and re-offsetting the path-point drag each replay every downstream
/// transform onto the edited state — exactly the fresh fold of the edited log — and never block finalizing.
#[semio_framework_async_macros::async_test]
async fn every_selection_leaf_edited_in_history_replays_its_downstream() {
    let (base, log) = selection_history();
    let DrawingMutation::DragPathPoints(points) = &log[3] else { panic!("the fourth leaf drags path points") };
    let edits = [
        (0, drag_layers(vec![semio_s_artifact_draw_drawing_model::layer_id(&base.layers[1]).clone()].into(), -4.0, 3.0)),
        (1, rotate_layers(vec![semio_s_artifact_draw_drawing_model::layer_id(&base.layers[1]).clone(), semio_s_artifact_draw_drawing_model::layer_id(&base.layers[2]).clone()].into(), 5.0, 5.0, std::f64::consts::PI)),
        (2, scale_layers(vec![semio_s_artifact_draw_drawing_model::layer_id(&base.layers[2]).clone()].into(), 1.0, 1.0, 0.5, 3.0)),
        (3, drag_path_points(points.targets.clone(), 7.0, -2.0)),
    ];
    for (index, edited) in &edits {
        let report = replay_history_edit(&base, &log, *index, edited).await;
        assert!(!report.blocks_finalize(), "a re-parametrised {} never blocks finalizing: {report:?}", edited.label().resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::En));
        assert_eq!(report.outcomes.len(), log.len() - index, "the replay reports the edited leaf and every downstream one");
    }
}

/// 🚨️ An edit that retargets a drag onto a layer that does not exist reports the edited leaf's own
/// `mutation.target-missing` Error, which blocks finalizing until it is edited again or withdrawn.
#[semio_framework_async_macros::async_test]
async fn a_drag_retargeted_onto_a_missing_layer_blocks_finalizing() {
    let (base, log) = selection_history();
    let report = replay_history_edit(&base, &log, 0, &drag_layers(vec!["ghost".into()].into(), 10.0, 0.0)).await;
    assert!(report.blocks_finalize(), "{report:?}");
    assert!(report.outcomes[0].messages.iter().any(|message| message.code.0 == "mutation.target-missing"), "{report:?}");
}

/// 🪧️ A history-edit reference chip reads a layer by its own name in the shown document (the generic default, gap N3), and
/// every layer reference of the four selection leaves takes "Use selection" from the canvas selection domain.
#[test]
fn layer_references_read_their_name_and_take_the_canvas_selection() {
    let mut base = base_document();
    semio_s_artifact_draw_drawing_model::layer_base_mut(&mut base.layers[0]).name="Rectangle <Name> & Ü".into();
    let id = semio_s_artifact_draw_drawing_model::layer_id(&base.layers[0]).to_string_owner();
    let names = semio_plugin_time_travel_panel::panel_pointer::time_travel_entity_names(&semio_framework_value::ToValue::to_value(&base), &[id.as_str()].into_iter().collect());
    assert_eq!(names.get(&id).map(|label| label.resolve(semio_ui_locale::Terminology::Native, semio_ui_locale::Locale::De).to_owned()).as_deref(), Some("Rectangle <Name> & Ü"));
    fn references(value: &serde_json::Value, into: &mut Vec<serde_json::Value>) {
        match value {
            serde_json::Value::Object(fields) => {
                into.extend(fields.get("x-semio-ui").and_then(|ui| ui.get("ref")).cloned());
                fields.values().for_each(|field| references(field, into));
            }
            serde_json::Value::Array(items) => items.iter().for_each(|item| references(item, into)),
            _ => {}
        }
    }
    for schema in [<DragLayers as protocol::MutationLeaf>::PAYLOAD_SCHEMA, <RotateLayers as protocol::MutationLeaf>::PAYLOAD_SCHEMA, <ScaleLayers as protocol::MutationLeaf>::PAYLOAD_SCHEMA, <DragPathPoints as protocol::MutationLeaf>::PAYLOAD_SCHEMA] {
        let mut found = Vec::new();
        references(&serde_json::from_str(schema).expect("leaf schema"), &mut found);
        assert!(!found.is_empty(), "{schema}");
        for reference in found {
            assert_eq!((reference["domain"].as_str(), reference["granularity"].as_str()), (Some("strokes"), Some("stroke")), "{reference}");
        }
    }
}
//#endregion ⏪️TimeTravel

/// ⚖️ Ordered-collection law on a MIDDLE row: deleting or moving the middle layer inverts to its original index.
#[semio_framework_async_macros::async_test]
async fn deleting_or_moving_a_middle_layer_inverts_at_its_original_index() {
    let mut base = base_document();
    base.layers.push(create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Middle")).to_string().into()).expect("nonempty authored identity"), "Middle", Vec::new().into()));
    base.layers.push(create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Last")).to_string().into()).expect("nonempty authored identity"), "Last", Vec::new().into()));
    let middle = semio_s_artifact_draw_drawing_model::layer_id(&base.layers[1]).clone();
    assert_mutation_inverse_sum_law_for(&delete_layer(middle.clone().into()), &base).await;
    assert_mutation_inverse_sum_law_for(&reorder_layer(middle.into(), None, 0), &base).await;
    assert_mutation_inverse_sum_law_for(&create_layer(None, Some(1), create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Inserted")).to_string().into()).expect("nonempty authored identity"), "Inserted", Vec::new().into())), &base).await;
}

/// ⚖️ Absorb law across index shifts: a later delete or insert before an earlier add never moves it, because adds are anchored by id.
#[semio_framework_async_macros::async_test]
async fn absorbing_layer_adds_survives_earlier_sibling_shifts() {
    let mut base = base_document();
    base.layers.push(create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Middle")).to_string().into()).expect("nonempty authored identity"), "Middle", Vec::new().into()));
    base.layers.push(create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Last")).to_string().into()).expect("nonempty authored identity"), "Last", Vec::new().into()));
    let (first, last) = (semio_s_artifact_draw_drawing_model::layer_id(&base.layers[0]).clone(), semio_s_artifact_draw_drawing_model::layer_id(&base.layers[2]).clone());
    let steps: Vec<Vec<DrawingMutation>> = vec![
        vec![create_layer(None, Some(2), create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Inserted")).to_string().into()).expect("nonempty authored identity"), "Inserted", Vec::new().into())), delete_layer(first.clone().into())],
        vec![create_layer(None, Some(2), create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Inserted")).to_string().into()).expect("nonempty authored identity"), "Inserted", Vec::new().into())), create_layer(None, Some(0), create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Head")).to_string().into()).expect("nonempty authored identity"), "Head", Vec::new().into()))],
        vec![reorder_layer(last.clone().into(), None, 0), delete_layer(first.clone().into())],
        vec![create_layer(None, Some(1), create_drawing_path_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit((("Inserted")).to_string().into()).expect("nonempty authored identity"), "Inserted", Vec::new().into())), reorder_layer(last.into(), None, 0)],
    ];
    for pair in steps {
        let d1 = pair[0].diff(&base).diff().clone();
        let mid = protocol::apply_diff_cold(&d1, &base).expect("valid mutation diff");
        let d2 = pair[1].diff(&mid).diff().clone();
        assert_mutation_diff_absorb_law(&base, d1, d2).await;
    }
}

async fn assert_mutation_inverse_sum_law_for(mutation: &DrawingMutation, base: &DrawingSnapshot) {
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(mutation, base).await;
}

#[test]
fn image_size_fields_restore_the_asset_size_and_proportions() {
    let mut document = default_drawing_document("image-size", None);
    document.assets.insert("key", semio_s_artifact_draw_drawing_model::DrawingImageAsset { width: 4, height: 2, samples: vec![[0; 4]; 8].into() });
    document.layers.push(semio_s_artifact_draw_drawing_model::create_drawing_image_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("Image".to_string().into()).expect("nonempty authored identity"), "Image", "key"));
    let id = semio_s_artifact_draw_drawing_model::layer_id(&document.layers[1]).to_string_owner();
    for (field, expected) in [("imageReset", [4.0, 2.0]), ("imageProportions", [256.0, 128.0])] {
        let operation = drawing_op_for_layer_field(&document, &id, field, &field_input(field, "true")).unwrap();
        let DrawingMutation::UpdateImage(update) = operation else { panic!("image size must use the image mutation") };
        assert_eq!([update.width, update.height], expected, "{field}");
        assert!(drawing_op_for_layer_field(&document, &id, field, &field_input(field, "false")).is_none());
    }
}

#[test]
fn image_crop_fields_keep_the_pixel_scale_and_fill_keeps_the_frame() {
    let mut document = default_drawing_document("image-crop", None);
    document.assets.insert("key", semio_s_artifact_draw_drawing_model::DrawingImageAsset { width: 4, height: 2, samples: vec![[0; 4]; 8].into() });
    document.layers.push(semio_s_artifact_draw_drawing_model::create_drawing_image_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit("Image".to_string().into()).expect("nonempty authored identity"), "Image", "key"));
    let id = semio_s_artifact_draw_drawing_model::layer_id(&document.layers[1]).to_string_owner();
    for (field, value, size, crop) in [("imageCropWidth", "2", [128.0, 256.0], [0.0, 0.0, 2.0, 2.0]), ("imageFill", "true", [256.0, 256.0], [1.0, 0.0, 2.0, 2.0])] {
        let operation = drawing_op_for_layer_field(&document, &id, field, &field_input(field, value)).unwrap();
        let DrawingMutation::UpdateImage(update) = operation else { panic!("image crop must use the image mutation") };
        assert_eq!([update.width, update.height], size, "{field}");
        assert_eq!(update.crop.map(|crop| crop.rectangle()), Some(crop), "{field}");
    }
}
