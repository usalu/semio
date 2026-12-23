//! 🐘️ The captured 768-shape PDF route progresses under the mounted work grant.
use super::*;

#[semio_framework_async_macros::async_test]
async fn drawing_scale_pdf_owned_route_under_mounted_grants() {
    let law: serde_json::Value = serde_json::from_str(fixture_text!("../../📦️owned/🧪️tests/🧫️fixtures/🐘️pdf-scale/🔣️.json")).unwrap();
    let rows: serde_json::Value = serde_json::from_str(fixture_text!("../../../../🧪️tests/🧫️fixtures/🎬️scene/📋️prepare/🔣️.json")).unwrap();
    let mut document = rows.as_array().unwrap().iter().find(|row| row["name"] == "rectangle").unwrap()["document"].clone();
    let template = document["layers"][0].clone();
    let columns = law["columns"].as_u64().unwrap();
    let rows = law["rows"].as_u64().unwrap();
    let spacing = law["spacing"].as_u64().unwrap();
    let mut layers = Vec::new();
    for row in 0..rows {
        for column in 0..columns {
            let mut layer = template.clone();
            layer["id"] = serde_json::json!(format!("shape-{row}-{column}"));
            layer["name"] = layer["id"].clone();
            layer["transform"]["x"] = serde_json::json!(column * spacing);
            layer["transform"]["y"] = serde_json::json!(row * spacing);
            layer["rect"]["width"] = law["shapeWidth"].clone();
            layer["rect"]["height"] = law["shapeHeight"].clone();
            layers.push(layer);
        }
    }
    document["layers"] = serde_json::Value::Array(layers);
    let mut document: DrawingSnapshot = serde_json::from_value(document).unwrap();
    document.artboard = Some(semio_s_artifact_draw_drawing_model::DrawingArtboard {
        width: law["artboardWidth"].as_f64().unwrap(),
        height: law["artboardHeight"].as_f64().unwrap(),
    });
    io_register(semio_s_artifact_draw_drawing::io().entries).unwrap();
    let envelope = store::os_store::document_materialize::create_document_envelope::<DrawingSnapshot, semio_s_artifact_draw_drawing_mutations::DrawingMutation>(
        "drawing.drawing", "scale-pdf-owned", document, None, &::semio_os_kernel::os_vcs::io::binary::genesis::ArtifactPackGenesisProducer,
    );
    let mut issuer = Store::new::<::semio_os_kernel::os_store::ArtifactSnapshotPublication>(envelope, protocol::ActorId(protocol::LOCAL_ACTOR_ID.into())).await.unwrap();
    issuer.install_document_store_owners_exact(::semio_os_kernel::os_store::document_store_owners::funded_bounded_artifact_store_owners().unwrap());
    let generation = issuer.generation();
    let revision = issuer.content_revision_now();
    let request = OwnedSerializerRequest {
        source: issuer.snapshot_read().unwrap().into_erased(),
        route: (semio_s_artifact_draw_drawing_model::DRAWING_DIALECT.into(), target("pdf")),
        generation, revision, options: DslValue::Null, children: None,
    };
    let grant = semio_plugin::MountedOwnerPolicyV1::INTERACTIVE_COMPONENT.preparation;
    let admission = io_begin_owned_serialization(request, grant).unwrap_or_else(|refusal| panic!("PDF admission: {}", refusal.error));
    let mut job = admission.job;
    let mut caller = serializer_caller(35, generation);
    let work: serde_json::Value = serde_json::from_str(fixture_text!("../../../../✏️editor/🎮️commands/📤️export-document/🧪️tests/🧫️fixtures/📦️transport/⏱️work.json")).unwrap();
    let fuel = work["unitsPerStep"].as_u64().unwrap();
    let mut counts = std::collections::BTreeMap::<&'static str, (u64, u64)>::new();
    let mut silent = 0u64;
    let mut last = "prepare";
    let mut complete = false;
    for turn in 0..law["maximumTurns"].as_u64().unwrap() {
        let (step, stage, spent, retained) = caller.turn(grant, |cx| cx.with_original_work_loan(fuel, cx.original_absolute_deadline_us(), |cx| {
            let before = (cx.fuel_remaining(), cx.retained_progress());
            let step = job.advance_serialization(cx);
            Ok((step, cx.stage(), before.0 - cx.fuel_remaining(), before.1 != cx.retained_progress()))
        })).unwrap();
        let entry = counts.entry(stage).or_default();
        entry.0 += 1;
        entry.1 += spent;
        silent = if spent > 0 || retained { 0 } else { silent + 1 };
        if stage != last || turn % 4096 == 0 {
            eprintln!("scale-pdf turn={turn} stage={stage} fuel={spent} retained={retained} silent={silent} grant={grant:?}");
            last = stage;
        }
        assert!(silent < law["maximumSilentTurns"].as_u64().unwrap(), "scale PDF made no funded progress: stage={stage} counts={counts:?}");
        match step {
            OwnedSerializerStep::Pending => {},
            OwnedSerializerStep::Complete => { complete = true; break; },
            other => panic!("scale PDF failed: stage={stage} step={other:?} fault={:?}", job.fault().map(|fault| fault.message.as_str())),
        }
    }
    assert!(complete, "scale PDF exceeded turn limit: stage={last} counts={counts:?}");
    assert!(counts.contains_key("vector-prepare") && counts.contains_key("pdf-write"), "scale PDF skipped expected stages: {counts:?}");
    assert!(counts["vector-prepare"].0 <= law["maximumVectorPrepareTurns"].as_u64().unwrap(), "vector preparation scattered paid work across too many scheduler turns: {counts:?}");
    let handoff = job.take_output(RetainedCloneGrant { maximum_items: 1, maximum_depth: 1, ..Default::default() }).unwrap().unwrap();
    let bytes = (0..handoff.output.page_count()).flat_map(|index| handoff.output.page(index).unwrap().iter().copied()).collect::<Vec<_>>();
    assert!(bytes.starts_with(b"%PDF-"));
    if let Some(directory) = std::env::var_os("SEMIO_TEST_ARTIFACT_DIR") {
        std::fs::create_dir_all(&directory).unwrap();
        std::fs::write(std::path::PathBuf::from(directory).join("scale-owned.pdf"), &bytes).unwrap();
    }
    eprintln!("scale-pdf complete bytes={} pages={} stages={counts:?}", bytes.len(), handoff.output.page_count());
    close_job(job, &mut issuer, &mut caller);
    caller.retire_exact();
    close_owned(handoff.output);
    for _ in 0..1_000_000 {
        if issuer.close_owned_terminal_is_empty() { break; }
        let demand = issuer.close_owned_demands(4096).unwrap();
        effect_turn(retirement_grant(demand), |effect| progress(issuer.close_owned_step(effect)));
    }
    assert!(issuer.close_owned_terminal_is_empty());
}
