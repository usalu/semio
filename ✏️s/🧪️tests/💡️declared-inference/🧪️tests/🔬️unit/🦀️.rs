//! 🧪️ Runs every declared snapshot inference and hands the values to the ajv oracle.

use pack::snapshot::ArtifactPack;
use semio_framework_pack_json::JsonMemberPolicy;
use semio_framework_schema_composition::{ArtifactCompositionFields, ChildRefFields, ChildRefVisitor};
use semio_framework_schema_registry::{ArtifactInferenceDescriptor, FacetLeaves};
use semio_framework_value::retained_clone::{RetainedCloneGrant, RetainedCloneProgress};
use semio_framework_value::{FromValue, ToValue};
use semio_plugin_decl_registry::{inference_child_dependency, ArtifactInferenceExecutionRequest, ArtifactInferenceService, WireArtifactInferenceBudget, WireArtifactInferenceCacheMode, snapshot_inference_service};
use std::io::Write;
use std::process::{Command, Stdio};

/// 📇️ A descriptor whose publisher is a subset root rather than the inference crate.
fn declared(id: &'static str, json_schema: &'static str) -> ArtifactInferenceDescriptor {
    ArtifactInferenceDescriptor { id, inference: FacetLeaves { rust: "", typescript: "", graphql: "", json_schema, proto: "" } }
}

fn check<I, S>(descriptor: &ArtifactInferenceDescriptor, rows: &mut Vec<serde_json::Value>)
where
    S: ArtifactPack + ArtifactCompositionFields + Default + FromValue,
    I: semio_os_kernel::InferenceSpec<S>,
{
    let kind = descriptor.id.rsplit_once('.').map_or(descriptor.id, |(schema, _)| schema);
    let service = snapshot_inference_service::<I, S>(kind, descriptor);
    let snapshot = S::default();
    let dependencies = dependencies_of(&snapshot, |_| Vec::new());
    let outcome = run(&service, &snapshot.encode_pack(), &dependencies);
    rows.push(match outcome {
        Ok(value) => serde_json::json!({ "id": descriptor.id, "schema": descriptor.inference.json_schema, "value": serde_json::Value::from(value) }),
        Err(error) => serde_json::json!({ "id": descriptor.id, "schema": descriptor.inference.json_schema, "error": error }),
    });
}

/// 🏃️ One cold execution of `service` over a parent pack and its owned children.
fn run(service: &ArtifactInferenceService, pack: &[u8], dependencies: &[(String, Vec<u8>)]) -> Result<semio_framework_value::DslValue, String> {
    let budgets = WireArtifactInferenceBudget { allocation_bytes: 1 << 26, work_units: 1 << 20, recursion_depth: 64 };
    let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 26, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 64 };
    let request = ArtifactInferenceExecutionRequest {
        operation: 1,
        generation: 1,
        cancelled: false,
        policy: &[],
        budgets: &budgets,
        retained: grant,
        cancellation_id: "declared-inference",
        previous_state: None,
        requested_cache_mode: WireArtifactInferenceCacheMode::Cold,
        canonical_payload: pack,
        dependencies,
    };
    let mut sequence = 0;
    let mut progress = RetainedCloneProgress::default();
    let mut cx = semio_framework_job::StepContext::new(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(1_000_000, u64::MAX, grant), semio_framework_job::root_cancel_token(), || Some(TICK.fetch_add(INTERVAL_US, std::sync::atomic::Ordering::Relaxed)), &mut sequence, &mut progress);
    service.infer(&request, &mut cx).map_err(|error| error.to_string()).and_then(|step| {
        let payload = step.execution.and_then(|execution| execution.canonical_payload).ok_or_else(|| "no value".to_string())?;
        semio_os_kernel::pack_rt::decode_wire_value(&payload).map_err(|error| error.to_string())
    })
}

/// 📋️ The owned child refs of a snapshot.
struct Refs(Vec<(&'static str, String)>);

impl<'a> ChildRefVisitor<'a> for Refs {
    type Error = std::convert::Infallible;
    fn step(&mut self) -> Result<(), Self::Error> {
        Ok(())
    }
    fn child(&mut self, slot: &'static str, fields: ChildRefFields<'a>) -> Result<(), Self::Error> {
        self.0.push((slot, fields.child_id.to_string()));
        Ok(())
    }
}

/// 🧒️ One dependency per owned child of `snapshot`, its pack chosen by slot.
fn dependencies_of<S: ArtifactCompositionFields>(snapshot: &S, pack: impl Fn(&str) -> Vec<u8>) -> Vec<(String, Vec<u8>)> {
    let mut refs = Refs(Vec::new());
    let Ok(()) = snapshot.visit_child_refs(&mut refs);
    refs.0.into_iter().map(|(slot, child_id)| (inference_child_dependency(slot, &child_id), pack(slot))).collect()
}

/// 🧩️ A composed artifact's law: a missing child is refused by name, and a filled child changes the value the fixture's way.
fn composed<I, S, C>(descriptor: &ArtifactInferenceDescriptor, rows: &mut Vec<serde_json::Value>)
where
    S: ArtifactPack + ArtifactCompositionFields + Default + ToValue + FromValue,
    C: ArtifactPack + Default + FromValue,
    I: semio_os_kernel::InferenceSpec<S>,
{
    composed_beside::<I, S, C>(descriptor, rows, |_| Vec::new());
}

/// 🧩️ [`composed`] for an inference reading further children besides the case's slot: `other` packs them.
fn composed_beside<I, S, C>(descriptor: &ArtifactInferenceDescriptor, rows: &mut Vec<serde_json::Value>, other: fn(&str) -> Vec<u8>)
where
    S: ArtifactPack + ArtifactCompositionFields + Default + ToValue + FromValue,
    C: ArtifactPack + Default + FromValue,
    I: semio_os_kernel::InferenceSpec<S>,
{
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🧩️composed/🔣️.json")).expect("composed fixture");
    let case = fixture["cases"].as_array().expect("cases").iter().find(|case| case["inference"] == descriptor.id).unwrap_or_else(|| panic!("{}: no composed case", descriptor.id));
    let mut parent = serde_json::Value::from(S::default().to_value());
    for (field, value) in case["parent"].as_object().into_iter().flatten() {
        parent[field] = value.clone();
    }
    let parent: S = semio_framework_pack_json::from_json_str(&parent.to_string(), JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("{}: parent: {error}", descriptor.id));
    let filled: C = semio_framework_pack_json::from_json_str(&case["child"].to_string(), JsonMemberPolicy::Reject).unwrap_or_else(|error| panic!("{}: child: {error}", descriptor.id));
    let slot = case["slot"].as_str().expect("slot");
    let kind = descriptor.id.rsplit_once('.').map_or(descriptor.id, |(schema, _)| schema);
    let service = snapshot_inference_service::<I, S>(kind, descriptor);
    let pack = parent.encode_pack();
    let value = |child: &C| {
        let dependencies = dependencies_of(&parent, |named| if named == slot { child.encode_pack() } else { other(named) });
        assert!(!dependencies.is_empty(), "{}: the parent names no child", descriptor.id);
        serde_json::Value::from(run(&service, &pack, &dependencies).unwrap_or_else(|error| panic!("{}: {error}", descriptor.id)))
    };
    let (over_empty, over_filled) = (value(&C::default()), value(&filled));
    assert_ne!(over_empty, over_filled, "{}: the child does not enter the value", descriptor.id);
    for (pointer, expected) in case["expected"].as_object().expect("expected") {
        assert_eq!(over_filled.pointer(pointer).and_then(serde_json::Value::as_u64), expected.as_u64(), "{}: {pointer}", descriptor.id);
    }
    let refused = run(&service, &pack, &[]).map(|_| ()).expect_err("a missing child is refused");
    assert!(refused.contains("artifact-inference.child-missing"), "{}: {refused}", descriptor.id);
    rows.push(serde_json::json!({ "id": descriptor.id, "schema": descriptor.inference.json_schema, "value": over_filled }));
}

/// 📝️ One filled document: the value differs from the value over the empty one and goes to the schema oracle.
fn filled<I, S>(descriptor: &ArtifactInferenceDescriptor, document: S, rows: &mut Vec<serde_json::Value>)
where
    S: ArtifactPack + ArtifactCompositionFields + Default + FromValue,
    I: semio_os_kernel::InferenceSpec<S>,
{
    let kind = descriptor.id.rsplit_once('.').map_or(descriptor.id, |(schema, _)| schema);
    let service = snapshot_inference_service::<I, S>(kind, descriptor);
    let value = |snapshot: &S| serde_json::Value::from(run(&service, &snapshot.encode_pack(), &dependencies_of(snapshot, |_| Vec::new())).unwrap_or_else(|error| panic!("{}: {error}", descriptor.id)));
    let (over_empty, over_filled) = (value(&S::default()), value(&document));
    assert_ne!(over_empty, over_filled, "{}: the document does not enter the value", descriptor.id);
    rows.push(serde_json::json!({ "id": descriptor.id, "schema": descriptor.inference.json_schema, "value": over_filled }));
    <S as FromValue>::retire_decoded(document);
}

/// 📕️ One filled norm document: the named checks of its report carry the numbers of the worked formulas in the fixture.
fn norm_case<I, S>(descriptor: &ArtifactInferenceDescriptor, text: &str, family: &str, rows: &mut Vec<serde_json::Value>)
where
    S: ArtifactPack + ArtifactCompositionFields + Default + FromValue + pack::snapshot::ArtifactDsl,
    I: semio_os_kernel::InferenceSpec<S>,
{
    filled::<I, S>(descriptor, S::parse_dsl(text).unwrap_or_else(|error| panic!("{family}: {error:?}")), rows);
    let report = &rows.last().expect("report row")["value"];
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📑️norm-reports/🔣️.json")).expect("norm report fixture");
    let case = fixture["families"].as_array().expect("families").iter().find(|case| case["family"] == family).expect("family");
    for expected in case["checks"].as_array().expect("checks") {
        let found: Vec<_> = report["checks"].as_array().expect("report checks").iter().filter(|check| check["id"] == expected["id"] && expected.get("subject").is_none_or(|subject| check["subject"]["entityId"] == *subject)).collect();
        assert!(!found.is_empty(), "{family}: no check {}", expected["id"]);
        let tolerance = expected["relativeTolerance"].as_f64().expect("tolerance");
        for quantity in ["computed", "limit"] {
            if let Some(value) = expected.get(quantity).and_then(serde_json::Value::as_f64) {
                let actual: Vec<f64> = found.iter().filter_map(|check| check[quantity]["value"].as_f64()).collect();
                assert!(actual.iter().any(|actual| (actual - value).abs() <= tolerance * value.abs()), "{family} {} {quantity}: {actual:?} instead of {value} ({})", expected["id"], expected["formula"]);
            }
        }
    }
}

#[test]
fn every_declared_inference_satisfies_its_schema() {
    let mut rows = Vec::new();
    check::<semio_s_artifact_writer_writer_inferences::standards::v1::subsets::any::schema::inferences::WriterInference, _>(&semio_s_artifact_writer_writer_inferences::standards::v1::subsets::any::schema::inferences::writer_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_mathematical_equation_inferences::standards::v1::subsets::any::schema::inferences::EquationInference, _>(&semio_s_artifact_mathematical_equation_inferences::standards::v1::subsets::any::schema::inferences::equation_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_procedural_2d_model::inferences::Generation2dInference, _>(&semio_s_artifact_procedural_2d_model::inferences::generation2d_artifact_inference_descriptor(), &mut rows);
    composed::<semio_s_artifact_flow_flow_inferences::standards::v1::subsets::any::schema::inferences::FlowInference, _, semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot>(&semio_s_artifact_flow_flow_inferences::standards::v1::subsets::any::schema::inferences::flow_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::schema::inferences::GisTerrainInference, _>(&semio_s_artifact_gis_gisterrain_inferences::standards::v1::subsets::any::schema::inferences::gisterrain_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_vcs_vcs_inferences::standards::v1::subsets::any::schema::inferences::VcsInference, _>(&semio_s_artifact_vcs_vcs_inferences::standards::v1::subsets::any::schema::inferences::vcs_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_animate_presentation_inferences::standards::v1::subsets::any::schema::inferences::PresentationInference, _>(&semio_s_artifact_animate_presentation_inferences::standards::v1::subsets::any::schema::inferences::presentation_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_shooting_shooting_inferences::standards::v1::subsets::any::schema::inferences::ShootingInference, _>(&semio_s_artifact_shooting_shooting_inferences::standards::v1::subsets::any::schema::inferences::shooting_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_demonstrator_playground_inferences::standards::v1::subsets::any::schema::inferences::PlaygroundInference, _>(&semio_s_artifact_demonstrator_playground_inferences::standards::v1::subsets::any::schema::inferences::playground_artifact_inference_descriptor(), &mut rows);
    composed::<semio_s_artifact_sequence_sequence_inferences::standards::v1::subsets::any::schema::inferences::SequenceInference, _, semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot>(&semio_s_artifact_sequence_sequence_inferences::standards::v1::subsets::any::schema::inferences::sequence_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::inferences::Fem2dInference, _>(&declared("s.fem.fem2d.inference", include_str!("../../../../🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🧬️schema/💡️inferences/🔣️.json")), &mut rows);
    check::<semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::inferences::Fem3dInference, _>(&declared("s.fem.fem3d.inference", include_str!("../../../../🔌️plugins/🏗️fem/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/🌐️any/🧬️schema/💡️inferences/🔣️.json")), &mut rows);
    check::<semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::ModelInference, _>(&semio_s_artifact_bim_model_inferences::standards::v1::subsets::any::schema::inferences::bim_model_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_architect_program_inferences::standards::v1::subsets::any::schema::inferences::ProgramInference, _>(&semio_s_artifact_architect_program_inferences::standards::v1::subsets::any::schema::inferences::program_artifact_inference_descriptor(), &mut rows);
    composed::<semio_s_artifact_process_process3d_inferences::Process3dInference, _, semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot>(&semio_s_artifact_process_process3d_inferences::process3d_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_lowpoly_lowpoly_inferences::LowpolyInference, _>(&semio_s_artifact_lowpoly_lowpoly_inferences::lowpoly_artifact_inference_descriptor(), &mut rows);
    composed::<semio_s_artifact_reasoning_wires_inferences::standards::v1::subsets::any::schema::inferences::WiresInference, _, semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot>(&semio_s_artifact_reasoning_wires_inferences::standards::v1::subsets::any::schema::inferences::wires_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_forms_forms_inferences::standards::v1::subsets::any::schema::inferences::FormsInference, _>(&semio_s_artifact_forms_forms_inferences::standards::v1::subsets::any::schema::inferences::forms_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_layout_layout_model::inferences::LayoutInference, _>(&semio_s_artifact_layout_layout_model::inferences::layout_artifact_inference_descriptor(), &mut rows);
    composed::<semio_s_artifact_cad_cad_inferences::CadInference, _, semio_s_artifact_stdio_semio_brep::schema::snapshot::SemioBrepSnapshot>(&semio_s_artifact_cad_cad_inferences::cad_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_norm_en1990_inferences::En1990Inference, _>(&semio_s_artifact_norm_en1990_inferences::en1990_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_norm_din18599_inferences::Din18599Inference, _>(&semio_s_artifact_norm_din18599_inferences::din18599_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_norm_en1997_inferences::En1997Inference, _>(&semio_s_artifact_norm_en1997_inferences::en1997_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_norm_din16798_inferences::Din16798Inference, _>(&semio_s_artifact_norm_din16798_inferences::din16798_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_norm_en1991_inferences::En1991Inference, _>(&semio_s_artifact_norm_en1991_inferences::en1991_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_norm_en1992_inferences::En1992Inference, _>(&semio_s_artifact_norm_en1992_inferences::en1992_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_norm_vdi3805_inferences::Vdi3805Inference, _>(&semio_s_artifact_norm_vdi3805_inferences::vdi3805_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_norm_iso16757_inferences::Iso16757Inference, _>(&semio_s_artifact_norm_iso16757_inferences::iso16757_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_norm_en1993_inferences::En1993Inference, _>(&semio_s_artifact_norm_en1993_inferences::en1993_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_norm_en1994_inferences::En1994Inference, _>(&semio_s_artifact_norm_en1994_inferences::en1994_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_norm_din4108_inferences::Din4108Inference, _>(&semio_s_artifact_norm_din4108_inferences::din4108_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_norm_en1996_inferences::En1996Inference, _>(&semio_s_artifact_norm_en1996_inferences::en1996_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_norm_en1995_inferences::En1995Inference, _>(&semio_s_artifact_norm_en1995_inferences::en1995_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_norm_en1999_inferences::En1999Inference, _>(&semio_s_artifact_norm_en1999_inferences::en1999_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_norm_en1998_inferences::En1998Inference, _>(&semio_s_artifact_norm_en1998_inferences::en1998_artifact_inference_descriptor(), &mut rows);
    composed::<semio_s_artifact_playbook_playbook_inferences::standards::v1::subsets::any::schema::inferences::PlaybookInference, _, semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot>(&semio_s_artifact_playbook_playbook_inferences::standards::v1::subsets::any::schema::inferences::playbook_artifact_inference_descriptor(), &mut rows);
    composed::<semio_s_artifact_imperative_procedure_inferences::standards::v1::subsets::any::schema::inferences::ProcedureInference, _, semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot>(&semio_s_artifact_imperative_procedure_inferences::standards::v1::subsets::any::schema::inferences::procedure_artifact_inference_descriptor(), &mut rows);
    composed_beside::<semio_s_artifact_imperative_procedure_inferences::standards::v1::subsets::any::schema::inferences::run::ProcedureRunInference, _, semio_s_artifact_stdio_semio_flow::schema::snapshot::SemioFlowSnapshot>(&semio_s_artifact_imperative_procedure_inferences::standards::v1::subsets::any::schema::inferences::run::procedure_run_inference_descriptor(), &mut rows, |_| semio_s_artifact_stdio_semio_text_model::schema::snapshot::SemioTextSnapshot::default().encode_pack());
    check::<semio_s_artifact_remodel_remodeling_inferences::standards::v1::subsets::any::schema::inferences::RemodelingInference, _>(&semio_s_artifact_remodel_remodeling_inferences::standards::v1::subsets::any::schema::inferences::remodeling_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_energy_model_inferences::EnergyModelInference, _>(&semio_s_artifact_energy_model_inferences::energy_model_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::inferences::RewritingInference, _>(&semio_s_artifact_trinity_rewriting_inferences::standards::v1::subsets::any::schema::inferences::rewriting_artifact_inference_descriptor(), &mut rows);
    composed::<semio_s_artifact_trinity_jack_inferences::standards::v1::subsets::any::schema::inferences::JackComposedInference<semio_s_artifact_trinity_jack_semio_content::SemioJackContent>, _, semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot>(&semio_s_artifact_trinity_jack_inferences::standards::v1::subsets::any::schema::inferences::jack_artifact_inference_descriptor(), &mut rows);
    composed::<semio_s_artifact_dag_dag_inferences::standards::v1::subsets::any::schema::inferences::DagInference, _, semio_s_artifact_stdio_semio_graph::schema::snapshot::SemioGraphSnapshot>(&semio_s_artifact_dag_dag_inferences::standards::v1::subsets::any::schema::inferences::dag_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_draw_drawing_model::inferences::DrawingInference, _>(&semio_s_artifact_draw_drawing_model::inferences::drawing_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_raster_raster_model::inferences::RasterInference, _>(&semio_s_artifact_raster_raster_model::inferences::raster_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_las_schema::standards::v1_0::subsets::any::schema::inferences::LasInference, _>(&semio_s_artifact_stdio_las_schema::standards::v1_0::subsets::any::schema::inferences::las_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_html_inferences::standards::v5::subsets::any::schema::inferences::HtmlInference, _>(&semio_s_artifact_stdio_html_inferences::standards::v5::subsets::any::schema::inferences::html_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_epw_schema::standards::energyplus::subsets::any::schema::inferences::EpwInference, _>(&semio_s_artifact_stdio_epw_schema::standards::energyplus::subsets::any::schema::inferences::epw_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_zip_inferences::standards::v2_0::subsets::base::schema::inferences::ZipInference, _>(&semio_s_artifact_stdio_zip_inferences::standards::v2_0::subsets::base::schema::inferences::zip_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_gif_inferences::standards::v87a::subsets::any::schema::inferences::GifInference, _>(&semio_s_artifact_stdio_gif_inferences::standards::v87a::subsets::any::schema::inferences::gif_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_gif_schema::standards::v89a::subsets::any::schema::inferences::GifInference, _>(&semio_s_artifact_stdio_gif_schema::standards::v89a::subsets::any::schema::inferences::gif89a_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_mp4_inferences::standards::isobmff::subsets::any::schema::inferences::Mp4Inference, _>(&semio_s_artifact_stdio_mp4_inferences::standards::isobmff::subsets::any::schema::inferences::mp4_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_svg_schema::standards::v1_1::subsets::base::schema::inferences::SvgInference, _>(&semio_s_artifact_stdio_svg_schema::standards::v1_1::subsets::base::schema::inferences::svg_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_mp3_inferences::standards::mpeg1_layer3::subsets::any::schema::inferences::Mp3Inference, _>(&semio_s_artifact_stdio_mp3_inferences::standards::mpeg1_layer3::subsets::any::schema::inferences::mp3_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_ifc_4_inferences::standards::v4::subsets::any::schema::inferences::IfcInference, _>(&semio_s_artifact_stdio_ifc_4_inferences::standards::v4::subsets::any::schema::inferences::ifc_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_ifc_2x3_base_inferences::standards::v2x3::subsets::base::schema::inferences::Ifc2x3Inference, _>(&semio_s_artifact_stdio_ifc_2x3_base_inferences::standards::v2x3::subsets::base::schema::inferences::ifc2x3_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_bcf_inferences::standards::v2_1::subsets::any::schema::inferences::BcfInference, _>(&semio_s_artifact_stdio_bcf_inferences::standards::v2_1::subsets::any::schema::inferences::bcf_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_binary_schema::standards::v_raw::subsets::any::schema::inferences::BinaryInference, _>(&semio_s_artifact_stdio_binary_schema::standards::v_raw::subsets::any::schema::inferences::binary_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_csv_schema::standards::v_rfc4180::subsets::any::schema::inferences::CsvInference, _>(&semio_s_artifact_stdio_csv_schema::standards::v_rfc4180::subsets::any::schema::inferences::csv_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_step_inferences::standards::v_ap214::subsets::base::schema::inferences::StepInference, _>(&semio_s_artifact_stdio_step_inferences::standards::v_ap214::subsets::base::schema::inferences::step_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_tsv_inferences::standards::iana::subsets::any::schema::inferences::TsvInference, _>(&semio_s_artifact_stdio_tsv_inferences::standards::iana::subsets::any::schema::inferences::tsv_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::XlsxInference, _>(&semio_s_artifact_stdio_xlsx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::xlsx_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_pdf_schema::standards::v1_4::subsets::base::schema::inferences::PdfInference, _>(&semio_s_artifact_stdio_pdf_schema::standards::v1_4::subsets::base::schema::inferences::pdf_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_pdf_inferences::standards::v1_7::subsets::base::schema::inferences::Pdf17Inference, _>(&semio_s_artifact_stdio_pdf_inferences::standards::v1_7::subsets::base::schema::inferences::pdf17_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_docx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::DocxInference, _>(&semio_s_artifact_stdio_docx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::docx_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_md_schema::standards::v_commonmark::subsets::any::schema::inferences::MdInference, _>(&semio_s_artifact_stdio_md_schema::standards::v_commonmark::subsets::any::schema::inferences::md_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_xml_inferences::standards::v1_0::subsets::base::schema::inferences::XmlInference, _>(&semio_s_artifact_stdio_xml_inferences::standards::v1_0::subsets::base::schema::inferences::xml_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_png_schema::standards::v1_2::subsets::any::schema::inferences::PngInference, _>(&semio_s_artifact_stdio_png_schema::standards::v1_2::subsets::any::schema::inferences::png_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_jpg_inferences::standards::v_jfif_1_01::subsets::document::schema::inferences::JpgInference, _>(&semio_s_artifact_stdio_jpg_inferences::standards::v_jfif_1_01::subsets::document::schema::inferences::jpg_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_avi_mutations::standards::v1_0::subsets::any::schema::inferences::AviInference, _>(&semio_s_artifact_stdio_avi_mutations::standards::v1_0::subsets::any::schema::inferences::avi_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_pptx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::PptxInference, _>(&semio_s_artifact_stdio_pptx_base_inferences::standards::v_ecma_376::subsets::base::schema::inferences::pptx_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_wav_inferences::standards::riff_pcm::subsets::any::schema::inferences::WavInference, _>(&semio_s_artifact_stdio_wav_inferences::standards::riff_pcm::subsets::any::schema::inferences::wav_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_txt_inferences::standards::v_utf_8::subsets::any::schema::inferences::TxtInference, _>(&semio_s_artifact_stdio_txt_inferences::standards::v_utf_8::subsets::any::schema::inferences::txt_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_stl_inferences::standards::v_ascii::subsets::any::schema::inferences::StlInference, _>(&semio_s_artifact_stdio_stl_inferences::standards::v_ascii::subsets::any::schema::inferences::stl_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_dwg_inferences::standards::v_ac1024::subsets::any::schema::inferences::DwgInference, _>(&semio_s_artifact_stdio_dwg_inferences::standards::v_ac1024::subsets::any::schema::inferences::dwg_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_dxf_inferences::standards::v_r12::subsets::any::schema::inferences::DxfInference, _>(&semio_s_artifact_stdio_dxf_inferences::standards::v_r12::subsets::any::schema::inferences::dxf_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_tiff_inferences::standards::v6_0::subsets::document::schema::inferences::TiffInference, _>(&semio_s_artifact_stdio_tiff_inferences::standards::v6_0::subsets::document::schema::inferences::tiff_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_deflate_mutations::standards::v_rfc1950::subsets::any::schema::inferences::DeflateInference, _>(&semio_s_artifact_stdio_deflate_mutations::standards::v_rfc1950::subsets::any::schema::inferences::deflate_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_obj_inferences::standards::v3_0::subsets::any::schema::inferences::ObjInference, _>(&semio_s_artifact_stdio_obj_inferences::standards::v3_0::subsets::any::schema::inferences::obj_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_ply_inferences::standards::v1_0::subsets::any::schema::inferences::PlyInference, _>(&semio_s_artifact_stdio_ply_inferences::standards::v1_0::subsets::any::schema::inferences::ply_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_json_schema::standards::v_rfc8259::subsets::base::schema::inferences::JsonInference, _>(&semio_s_artifact_stdio_json_schema::standards::v_rfc8259::subsets::base::schema::inferences::json_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_inferences::schema::inferences::SemioInference, _>(&semio_s_artifact_stdio_semio_inferences::schema::inferences::semio_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_flow_schema::schema::inferences::SemioFlowInference, _>(&semio_s_artifact_stdio_semio_flow_schema::schema::inferences::semio_flow_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_animation_schema_2::schema::inferences::SemioAnimationInference, _>(&semio_s_artifact_stdio_semio_animation_schema_2::schema::inferences::semio_animation_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_video_inferences::schema::inferences::SemioVideoInference, _>(&semio_s_artifact_stdio_semio_video_inferences::schema::inferences::semio_video_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_model_schema::schema::inferences::SemioModelInference, _>(&semio_s_artifact_stdio_semio_model_schema::schema::inferences::semio_model_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_table_inferences::schema::inferences::SemioTableInference, _>(&semio_s_artifact_stdio_semio_table_inferences::schema::inferences::semio_table_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_cad_schema::schema::inferences::SemioCadInference, _>(&semio_s_artifact_stdio_semio_cad_schema::schema::inferences::semio_cad_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_document_schema::schema::inferences::SemioDocumentInference, _>(&semio_s_artifact_stdio_semio_document_schema::schema::inferences::semio_document_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_object_examples::schema::inferences::SemioObjectInference, _>(&semio_s_artifact_stdio_semio_object_examples::schema::inferences::semio_object_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_presentation_examples::schema::inferences::SemioPresentationInference, _>(&semio_s_artifact_stdio_semio_presentation_examples::schema::inferences::semio_presentation_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_audio_inferences::schema::inferences::SemioAudioInference, _>(&semio_s_artifact_stdio_semio_audio_inferences::schema::inferences::semio_audio_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_value_inferences::schema::inferences::SemioValueInference, _>(&semio_s_artifact_stdio_semio_value_inferences::schema::inferences::semio_value_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_text_inferences::schema::inferences::SemioTextInference, _>(&semio_s_artifact_stdio_semio_text_inferences::schema::inferences::semio_text_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_mesh_examples::schema::inferences::SemioMeshInference, _>(&semio_s_artifact_stdio_semio_mesh_examples::schema::inferences::semio_mesh_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_graph_inferences::schema::inferences::SemioGraphInference, _>(&semio_s_artifact_stdio_semio_graph_inferences::schema::inferences::semio_graph_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_drawing_inferences::schema::inferences::SemioDrawingInference, _>(&semio_s_artifact_stdio_semio_drawing_inferences::schema::inferences::semio_drawing_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_image_schema::schema::inferences::SemioImageInference, _>(&semio_s_artifact_stdio_semio_image_schema::schema::inferences::semio_image_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_brep_examples::schema::inferences::SemioBrepInference, _>(&semio_s_artifact_stdio_semio_brep_examples::schema::inferences::semio_brep_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_semio_kit_examples::schema::inferences::SemioKitInference, _>(&semio_s_artifact_stdio_semio_kit_examples::schema::inferences::semio_kit_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_stdio_bmp_inferences::standards::v_v3::subsets::any::schema::inferences::BmpInference, _>(&semio_s_artifact_stdio_bmp_inferences::standards::v_v3::subsets::any::schema::inferences::bmp_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_note_note_schema::standards::v1::subsets::any::schema::inferences::NoteInference, _>(&semio_s_artifact_note_note_schema::standards::v1::subsets::any::schema::inferences::note_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_puzzle_2d_inferences::standards::v1::subsets::any::schema::inferences::Puzzle2dInference, _>(&semio_s_artifact_puzzle_2d_inferences::standards::v1::subsets::any::schema::inferences::puzzle2d_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_puzzle_5d_diff::standards::v1::subsets::any::schema::inferences::Puzzle5dInference, _>(&semio_s_artifact_puzzle_5d_diff::standards::v1::subsets::any::schema::inferences::puzzle5d_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_puzzle_3d_inferences::Puzzle3dInference, _>(&semio_s_artifact_puzzle_3d_inferences::puzzle3d_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_block_2d_inferences::Block2dInference, _>(&semio_s_artifact_block_2d_inferences::block2d_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_block_5d_inferences::Block5dInference, _>(&semio_s_artifact_block_5d_inferences::block5d_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_block_3d_inferences::Block3dInference, _>(&semio_s_artifact_block_3d_inferences::block3d_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_space_home_inferences::standards::v1::subsets::any::schema::inferences::SHomeInference, _>(&semio_s_artifact_space_home_inferences::standards::v1::subsets::any::schema::inferences::home_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_sourcing_curation_inferences::standards::v1::subsets::any::schema::inferences::CurationInference, _>(&semio_s_artifact_sourcing_curation_inferences::standards::v1::subsets::any::schema::inferences::curation_artifact_inference_descriptor(), &mut rows);
    check::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1990_editor::En1990Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1990_editor::En1990Family>(), &mut rows);
    check::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_din18599_editor::DinV18599Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_din18599_editor::DinV18599Family>(), &mut rows);
    check::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_din16798_editor::DinEn16798Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_din16798_editor::DinEn16798Family>(), &mut rows);
    check::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1991_editor::En1991Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1991_editor::En1991Family>(), &mut rows);
    check::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1992_editor::En1992Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1992_editor::En1992Family>(), &mut rows);
    check::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1993_editor::En1993Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1993_editor::En1993Family>(), &mut rows);
    check::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1994_editor::En1994Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1994_editor::En1994Family>(), &mut rows);
    check::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_din4108_editor::Din4108Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_din4108_editor::Din4108Family>(), &mut rows);
    check::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1996_editor::En1996Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1996_editor::En1996Family>(), &mut rows);
    check::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1995_editor::En1995Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1995_editor::En1995Family>(), &mut rows);
    check::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1997_editor::En1997Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1997_editor::En1997Family>(), &mut rows);
    check::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_vdi3805_editor::Vdi3805Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_vdi3805_editor::Vdi3805Family>(), &mut rows);
    check::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_iso16757_editor::Iso16757Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_iso16757_editor::Iso16757Family>(), &mut rows);
    check::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1999_editor::En1999Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1999_editor::En1999Family>(), &mut rows);
    check::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1998_editor::En1998Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1998_editor::En1998Family>(), &mut rows);
    check::<semio_s_artifact_fem_2d::statics_inference::Fem2dStaticsInference, _>(&semio_s_artifact_fem_2d::statics_inference::fem2d_statics_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_fem_2d::modes_inference::Fem2dModesInference, _>(&semio_s_artifact_fem_2d::modes_inference::fem2d_modes_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_fem_3d::statics_inference::Fem3dStaticsInference, _>(&semio_s_artifact_fem_3d::statics_inference::fem3d_statics_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_fem_3d::modes_inference::Fem3dModesInference, _>(&semio_s_artifact_fem_3d::modes_inference::fem3d_modes_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_architect_program_inferences::standards::v1::subsets::any::schema::inferences::ProgramAnalysisInference, _>(&semio_s_artifact_architect_program_inferences::standards::v1::subsets::any::schema::inferences::program_analysis_inference_descriptor(), &mut rows);
    check::<semio_s_artifact_procedural_generation2d::evaluation_inference::Generation2dEvaluationInference, _>(&semio_s_artifact_procedural_generation2d::evaluation_inference::generation2d_evaluation_inference_descriptor(), &mut rows);
    filled::<semio_s_artifact_procedural_generation2d::evaluation_inference::Generation2dEvaluationInference, _>(&semio_s_artifact_procedural_generation2d::evaluation_inference::generation2d_evaluation_inference_descriptor(), <semio_s_artifact_procedural_2d_model::snapshot::Generation2dSnapshot as pack::snapshot::ArtifactDsl>::parse_dsl(include_str!("../../../../🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🎬️demo/🖼️assets/🗣️.dsl.semio")).expect("generation2d demo"), &mut rows);
    filled::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1990_editor::En1990Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1990_editor::En1990Family>(), semio_s_artifact_norm_en1990_examples::road_bridge_compliant::reference_snapshot(), &mut rows);
    norm_case::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_din18599_editor::DinV18599Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_din18599_editor::DinV18599Family>(), semio_s_artifact_norm_din18599_examples::compliant-detached::PRIMARY_TEXT, "din18599", &mut rows);
    norm_case::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1997_editor::En1997Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1997_editor::En1997Family>(), semio_s_artifact_norm_en1997_examples::compliant::PRIMARY_TEXT, "en1997", &mut rows);
    norm_case::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_din16798_editor::DinEn16798Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_din16798_editor::DinEn16798Family>(), semio_s_artifact_norm_din16798_examples::compliant-office::PRIMARY_TEXT, "din16798", &mut rows);
    norm_case::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1991_editor::En1991Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1991_editor::En1991Family>(), semio_s_artifact_norm_en1991_examples::de-office-compliant::PRIMARY_TEXT, "en1991", &mut rows);
    norm_case::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1992_editor::En1992Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1992_editor::En1992Family>(), semio_s_artifact_norm_en1992_examples::compliant-office-frame::PRIMARY_TEXT, "en1992", &mut rows);
    norm_case::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_vdi3805_editor::Vdi3805Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_vdi3805_editor::Vdi3805Family>(), semio_s_artifact_norm_vdi3805_examples::demo::PRIMARY_TEXT, "vdi3805", &mut rows);
    norm_case::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_iso16757_editor::Iso16757Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_iso16757_editor::Iso16757Family>(), semio_s_artifact_norm_iso16757_examples::demo::PRIMARY_TEXT, "iso16757", &mut rows);
    norm_case::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1993_editor::En1993Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1993_editor::En1993Family>(), semio_s_artifact_norm_en1993_examples::heb240_compliant::PRIMARY_TEXT, "en1993", &mut rows);
    norm_case::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1994_editor::En1994Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1994_editor::En1994Family>(), semio_s_artifact_norm_en1994_examples::composite_floor_beam::PRIMARY_TEXT, "en1994", &mut rows);
    norm_case::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_din4108_editor::Din4108Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_din4108_editor::Din4108Family>(), semio_s_artifact_norm_din4108_examples::demo::PRIMARY_TEXT, "din4108", &mut rows);
    norm_case::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1996_editor::En1996Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1996_editor::En1996Family>(), semio_s_artifact_norm_en1996_examples::loadbearing_wall::PRIMARY_TEXT, "en1996", &mut rows);
    norm_case::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1995_editor::En1995Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1995_editor::En1995Family>(), semio_s_artifact_norm_en1995_examples::glulam_floor_beam::PRIMARY_TEXT, "en1995", &mut rows);
    norm_case::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1999_editor::En1999Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1999_editor::En1999Family>(), semio_s_artifact_norm_en1999_examples::aluminium_roof_purlin::PRIMARY_TEXT, "en1999", &mut rows);
    norm_case::<semio_s_plugin_norm_compliance::NormReport<semio_s_artifact_norm_en1998_editor::En1998Family>, _>(&semio_s_plugin_norm_compliance::norm_report_descriptor::<semio_s_artifact_norm_en1998_editor::En1998Family>(), semio_s_artifact_norm_en1998_examples::seismic_rc_frame::PRIMARY_TEXT, "en1998", &mut rows);
    for (id, service, document) in seeded_searches() {
        let schema = service.metadata().payload.expect("published contract").output_schema;
        let value: serde_json::Value = serde_json::from_slice(&solve(&service, &document, "{}").0).expect("json result");
        rows.push(serde_json::json!({ "id": id, "schema": schema, "value": value }));
    }
    rows.push(energy_simulation_row());
    let oracle = concat!(env!("CARGO_MANIFEST_DIR"), "/../../🧪️tests/🔮️ajv/🟦️.ts");
    let mut child = Command::new("bun").arg(oracle).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().expect("bun");
    child.stdin.take().expect("stdin").write_all(serde_json::Value::Array(rows).to_string().as_bytes()).expect("rows");
    let output = child.wait_with_output().expect("oracle");
    assert!(output.status.success(), "{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
}

/// 🔋️ One January of BESTEST 600 over the committed Denver weather: the empty default model has nothing to simulate.
fn energy_simulation_row() -> serde_json::Value {
    let service = semio_s_artifact_energy_model_session::energy_simulation_inference_service();
    let snapshot = semio_s_artifact_energy_model_snapshot::original::EnergyModelSnapshot::from_model(&semio_s_artifact_energy_model_examples::bestest_600::model()).expect("snapshot");
    let weather = include_str!("../../../../🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🌦️denver-tmy/🌦️.epw");
    let parameters = serde_json::json!({ "weatherEpw": weather, "startMonth": 1, "endMonth": 1 }).to_string();
    let value: serde_json::Value = serde_json::from_slice(&solve(&service, &snapshot.encode_pack(), &parameters).0).expect("json result");
    serde_json::json!({ "id": service.metadata().inference_schema, "schema": service.metadata().payload.expect("published contract").output_schema, "value": value })
}

/// 📐️ Holds the solved values of one case to its closed forms.
fn assert_closed_forms(case: &serde_json::Value, statics: &serde_json::Value, modes: &serde_json::Value) {
    let solved = &statics["cases"][0];
    let row = |list: &str, key: &str, id: &serde_json::Value| solved[list].as_array().expect("rows").iter().find(|row| row[key] == *id).unwrap_or_else(|| panic!("no {id} in {list}")).clone();
    for expected in case["expected"].as_array().expect("expected") {
        let actual = match expected["of"].as_str().expect("kind") {
            "displacement" => row("displacements", "nodeId", &expected["node"])["values"][expected["dof"].as_u64().expect("dof") as usize].clone(),
            "station" => {
                let stations = row("elements", "elementId", &expected["element"])["result"]["stations"].as_array().expect("beam stations").clone();
                let station = if expected["at"] == "first" { &stations[0] } else { &stations[stations.len() - 1] };
                station[expected["quantity"].as_str().expect("quantity")].clone()
            }
            "bar" => row("elements", "elementId", &expected["element"])["result"]["n"].clone(),
            _ => modes["modal"][expected["mode"].as_u64().expect("mode") as usize]["frequencyHz"].clone(),
        };
        let (actual, value) = (actual.as_f64().expect("number").abs(), expected["value"].as_f64().expect("value"));
        let tolerance = expected["relativeTolerance"].as_f64().unwrap_or(1e-6);
        assert!((actual - value).abs() <= tolerance * value, "{} {}: {actual} instead of {value}", case["name"], expected["formula"]);
    }
}

#[test]
fn fem2d_results_match_the_closed_forms() {
    use semio_s_artifact_fem_2d_model::standards::v1::subsets::any::schema::snapshot::{Fem2dSnapshot, Fem2dSnapshotValue};
    use semio_os_kernel::Inference as _;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📐️closed-form/🔣️.json")).expect("closed-form fixture");
    for case in fixture["cases"].as_array().expect("cases") {
        let value: Fem2dSnapshotValue = semio_framework_pack_json::from_json_str(&case["document"].to_string(), JsonMemberPolicy::Reject).expect("document");
        let document = Fem2dSnapshot::from_reference(value).expect("snapshot");
        let statics = semio_s_artifact_fem_2d::statics_inference::Fem2dStaticsInference::infer(&document).expect("statics");
        let modes = semio_s_artifact_fem_2d::modes_inference::Fem2dModesInference::infer(&document).expect("modes");
        <Fem2dSnapshot as FromValue>::retire_decoded(document);
        let statics: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&statics)).expect("statics json");
        let modes: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&modes)).expect("modes json");
        assert_closed_forms(case, &statics, &modes);
    }
}

#[test]
fn fem3d_results_match_the_closed_forms() {
    use semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::{Fem3dSnapshot, Fem3dSnapshotValue};
    use semio_os_kernel::Inference as _;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/📐️closed-form/🔣️.json")).expect("closed-form fixture");
    for case in fixture["cases3d"].as_array().expect("cases") {
        let value: Fem3dSnapshotValue = semio_framework_pack_json::from_json_str(&case["document"].to_string(), JsonMemberPolicy::Reject).expect("document");
        let document = Fem3dSnapshot::from_reference(value).expect("snapshot");
        let statics = semio_s_artifact_fem_3d::statics_inference::Fem3dStaticsInference::infer(&document).expect("statics");
        let modes = semio_s_artifact_fem_3d::modes_inference::Fem3dModesInference::infer(&document).expect("modes");
        <Fem3dSnapshot as FromValue>::retire_decoded(document);
        let statics: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&statics)).expect("statics json");
        let modes: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&modes)).expect("modes json");
        assert_closed_forms(case, &statics, &modes);
    }
}

/// 🪝️ Raster and remodeling hold their children in custom handles: content neither inline in the document nor carried by the request is a refusal.
#[test]
fn custom_child_handles_are_never_read_as_empty() {
    use semio_s_artifact_raster_raster_model::{image_asset_child_handle, snapshot::RasterSnapshot, RasterImageAsset, SemioImageSnapshot};
    use semio_s_artifact_remodel_remodeling_inferences::standards::v1::subsets::any::schema::inferences::{remodeling_artifact_inference_descriptor, RemodelingInference};
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{remodeling_mesh_content_handle, RemodelingSnapshot};
    use semio_s_artifact_stdio_semio_mesh::schema::snapshot::SemioMeshSnapshot;
    let refused = |outcome: Result<semio_framework_value::DslValue, String>| {
        let error = outcome.map(|_| ()).expect_err("content that is nowhere is refused");
        assert!(error.contains("artifact-inference.child-missing"), "{error}");
    };

    let descriptor = remodeling_artifact_inference_descriptor();
    let service = snapshot_inference_service::<RemodelingInference, RemodelingSnapshot>("s.remodel.remodeling", &descriptor);
    let mut parent = RemodelingSnapshot::default();
    parent.results.mesh.mesh = remodeling_mesh_content_handle("child-mesh", 1);
    let pack = parent.encode_pack();
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🪝️custom-children/🔣️.json")).expect("custom children fixture");
    let filled: SemioMeshSnapshot = semio_framework_pack_json::from_json_str(&fixture["mesh"].to_string(), JsonMemberPolicy::Reject).expect("mesh child");
    let value = |child: &SemioMeshSnapshot| serde_json::Value::from(run(&service, &pack, &[(inference_child_dependency("mesh", "child-mesh"), child.encode_pack())]).expect("remodeling over the carried mesh"));
    let over_filled = value(&filled);
    assert_ne!(value(&SemioMeshSnapshot::default()), over_filled);
    assert_eq!(over_filled.pointer("/bounds/vertexCount").and_then(serde_json::Value::as_u64), Some(3));
    assert_eq!(over_filled.pointer("/bounds/faceCount").and_then(serde_json::Value::as_u64), Some(1));
    refused(run(&service, &pack, &[]));

    let descriptor = semio_s_artifact_raster_raster_model::inferences::raster_artifact_inference_descriptor();
    let service = snapshot_inference_service::<semio_s_artifact_raster_raster_model::inferences::RasterInference, RasterSnapshot>("s.raster.raster", &descriptor);
    let handle = image_asset_child_handle("a", &RasterImageAsset { mime: "image/png".into(), data: vec![1] });
    let child_id = handle.child_id.clone();
    let mut document = serde_json::Value::from(RasterSnapshot::default().to_value());
    document["assets"] = serde_json::json!({ "a": serde_json::Value::from(handle.to_value()) });
    let parent: RasterSnapshot = semio_framework_pack_json::from_json_str(&document.to_string(), JsonMemberPolicy::Reject).expect("raster with one asset");
    let pack = parent.encode_pack();
    <RasterSnapshot as FromValue>::retire_decoded(parent);
    run(&service, &pack, &[(inference_child_dependency("assets", &child_id), SemioImageSnapshot::default().encode_pack())]).expect("raster over the carried image");
    refused(run(&service, &pack, &[]));
}

/// 🀄️ The four wfc searches over one bundled example each.
fn seeded_searches() -> [(&'static str, ArtifactInferenceService, Vec<u8>); 4] {
    [
        ("s.wfc.wfc2d.solve", semio_s_artifact_wfc_2d::wfc2d_inference_service(), semio_s_artifact_wfc_2d::examples::two_room_corridor::document().encode_pack()),
        ("s.wfc.grid2d.solve", semio_s_artifact_wfc_grid2d::grid2d_inference_service(), semio_s_artifact_wfc_grid2d::examples::grid2d::pipes::document().encode_pack()),
        ("s.wfc.grid3d.solve", semio_s_artifact_wfc_grid3d::grid3d_inference_service(), semio_s_artifact_wfc_grid3d::examples::blocks::snapshot().encode_pack()),
        ("s.wfc.wfc3d.solve", semio_s_artifact_wfc_3d::wfc3d_inference_service(), semio_s_artifact_wfc_3d::examples::two_room_corridor::snapshot().encode_pack()),
    ]
}

/// ⏱️ A clock that moves past the partial result interval on every reading, so every change is published.
static TICK: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
const INTERVAL_US: u64 = 1_000_000;

/// 🧵️ Drives one retained execution to its end and closes it: the final document and the partial ones.
fn solve(service: &ArtifactInferenceService, document: &[u8], parameters: &str) -> (Vec<u8>, Vec<Vec<u8>>) {
    let budgets = WireArtifactInferenceBudget { allocation_bytes: 1 << 26, work_units: 1 << 30, recursion_depth: 64 };
    let grant = RetainedCloneGrant { maximum_items: 1 << 20, maximum_copy_bytes: 1 << 26, maximum_capacity_bytes: 1 << 26, maximum_release_bytes: 1 << 26, maximum_depth: 64 };
    let dependencies = vec![(semio_framework::INFERENCE_DOCUMENT_DEPENDENCY.to_string(), document.to_vec())];
    let request = ArtifactInferenceExecutionRequest {
        operation: 1,
        generation: 1,
        cancelled: false,
        policy: &[],
        budgets: &budgets,
        retained: grant,
        cancellation_id: "declared-inference",
        previous_state: None,
        requested_cache_mode: WireArtifactInferenceCacheMode::Cold,
        canonical_payload: parameters.as_bytes(),
        dependencies: &dependencies,
    };
    let mut route = (service.retained_factory().expect("a retained search").allocate)();
    let (mut sequence, mut result, mut partials) = (0, None, Vec::new());
    for _ in 0..1_000_000 {
        let mut progress = RetainedCloneProgress::default();
        let mut cx = semio_framework_job::StepContext::new(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(4096, u64::MAX, grant), semio_framework_job::root_cancel_token(), || Some(TICK.fetch_add(INTERVAL_US, std::sync::atomic::Ordering::Relaxed)), &mut sequence, &mut progress);
        let step = route.step(&request, semio_framework_job::RevisionId(0), &mut cx).unwrap_or_else(|error| panic!("{}: {error}", service.metadata().inference_schema));
        if let Some(payload) = step.execution.and_then(|execution| execution.canonical_payload) {
            if step.terminal {
                result = Some(payload);
            } else {
                partials.push(payload);
            }
        }
        if step.terminal {
            break;
        }
    }
    for _ in 0..1_000_000 {
        if route.terminal_is_empty() {
            break;
        }
        let mut progress = RetainedCloneProgress::default();
        let mut cx = semio_framework_job::StepContext::new(semio_framework_job::OperationId(1), semio_framework_job::Generation(1), semio_framework_job::StepBudget::new(4096, u64::MAX, grant), semio_framework_job::root_cancel_token(), || Some(TICK.fetch_add(INTERVAL_US, std::sync::atomic::Ordering::Relaxed)), &mut sequence, &mut progress);
        route.close_step(&mut cx).expect("close");
    }
    assert!(route.terminal_is_empty(), "{}: the search did not close", service.metadata().inference_schema);
    (result.expect("a final result"), partials)
}

/// 🎲️ The same seed over the same document gives the same bytes, and every result obeys the fixture's rules.
#[test]
fn seeded_searches_repeat_and_obey_their_rules() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🎲️seeded-searches/🔣️.json")).expect("seeded fixture");
    for (id, service, document) in seeded_searches() {
        for seed in fixture["seeds"].as_array().expect("seeds") {
            let parameters = serde_json::json!({ "seed": seed }).to_string();
            let (first, partials) = solve(&service, &document, &parameters);
            assert_eq!(first, solve(&service, &document, &parameters).0, "{id} seed {seed}: not deterministic");
            let result: serde_json::Value = serde_json::from_slice(&first).expect("json result");
            if let Some(allowed) = fixture["allowed"][id].as_array() {
                assert!(allowed.contains(&result["assignments"]), "{id} seed {seed}: {}", result["assignments"]);
            }
            for partial in &partials {
                let partial: serde_json::Value = serde_json::from_slice(partial).expect("json partial");
                assert!(partial["assignments"].is_object() || partial["assignments"].is_array(), "{id}: a partial lists its solved cells");
            }
        }
    }
}

/// 👁️ Partial results count the cells solved of the cells in total, and a run resumed from a published checkpoint ends with the same bytes.
#[test]
fn seeded_searches_publish_partial_results_and_resume_from_their_checkpoint() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🎲️seeded-searches/🔣️.json")).expect("seeded fixture");
    let seed = fixture["seeds"][0].clone();
    let publishing = fixture["publishesCheckpoints"].as_array().expect("searches with choices");
    for (id, service, document) in seeded_searches() {
        let (uninterrupted, partials) = solve(&service, &document, &serde_json::json!({ "seed": seed }).to_string());
        let mut checkpoints = Vec::new();
        for partial in &partials {
            let partial: serde_json::Value = serde_json::from_slice(partial).expect("json partial");
            let (solved, total) = (partial["solved"].as_u64().expect("solved"), partial["total"].as_u64().expect("total"));
            assert!(solved <= total && total > 0, "{id}: {solved} of {total}");
            let listed = partial["assignments"].as_array().map(Vec::len).or_else(|| partial["assignments"].as_object().map(serde_json::Map::len));
            assert_eq!(listed, Some(solved as usize), "{id}: a partial lists exactly its solved cells");
            checkpoints.extend(partial.get("checkpoint").cloned());
        }
        assert!(!checkpoints.is_empty() || !publishing.iter().any(|row| row == id), "{id}: no partial result with a checkpoint");
        for checkpoint in [checkpoints.first(), checkpoints.last()].into_iter().flatten() {
            let resumed = solve(&service, &document, &serde_json::json!({ "seed": seed, "checkpoint": checkpoint }).to_string()).0;
            assert_eq!(resumed, uninterrupted, "{id}: the resumed result differs");
        }
    }
}
