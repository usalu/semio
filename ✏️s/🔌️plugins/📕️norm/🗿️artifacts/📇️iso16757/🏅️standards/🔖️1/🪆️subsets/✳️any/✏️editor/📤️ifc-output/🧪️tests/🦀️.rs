//! 🧪 Funded IFC host output over a generated CC0 fixture.

use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, close_original_effect_step};
use semio_framework_value::{retained_clone::RetainedCloneGrant, retirement::{RetireOwned, controlled::ControlledRetirement}};
use semio_s_artifact_norm_iso16757_checks_common::part_libraries::part_5::{IfcExportJob, IfcStepWriter};

fn now() -> Option<u64> { Some(1000) }

fn stock() -> RetainedCloneGrant {
    RetainedCloneGrant { maximum_items: 65536, maximum_copy_bytes: 134217728, maximum_capacity_bytes: 268435456, maximum_release_bytes: 536870912, maximum_depth: 4096 }
}

fn retire<T: RetireOwned>(value: T, caller: &mut OriginalJobFixtureCaller) {
    let mut owner = ControlledRetirement::new(value).unwrap_or_else(|_| panic!("fixture owner must support retirement"));
    for _ in 0..65536 {
        if owner.terminal_is_empty() { return; }
        let demand = owner.next_demand(4096).expect("retirement demand");
        caller.turn(stock(), |cx| close_original_effect_step(cx, demand, |effect| owner.step(4096, effect))).expect("retirement step");
    }
    panic!("fixture retirement did not finish");
}

#[test]
fn funded_original_output_matches_canonical_ifc_bytes() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣fixture.json")).expect("fixture");
    assert_eq!(fixture["license"], "CC0-1.0");
    let mut snapshot = Iso16757Snapshot::default();
    snapshot.catalogue.metadata.names.preferred.text = fixture["catalogueName"].as_str().unwrap().into();
    snapshot.catalogue.products[0].names.preferred.text = fixture["productName"].as_str().unwrap().into();
    let mut canonical = IfcStepWriter::new(&snapshot.catalogue).expect("canonical projection"); let mut expected = String::new();
    while let Some(record) = canonical.next_record() { expected.push_str(&record); }
    let mut producer = IfcExportJob::new(&snapshot.catalogue, ArtifactOutputChunks::MAXIMUM_TOTAL_BYTES);
    producer.advance(usize::MAX).expect("complete IFC");
    let cursor = producer.take_output_cursor().expect("complete output");
    let mut handoff = IfcOutputHandoff::new(cursor).unwrap_or_else(|_| panic!("retirement support"));
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(16757), Generation(1), stock(), now, 1500, 65536);
    for _ in 0..65536 {
        if caller.turn(stock(), |cx| handoff.step_authorized(cx)).expect("original output step") == IfcOutputStep::Ready { break; }
    }
    let download = caller.turn(stock(), |cx| handoff.publish_authorized(cx)).expect("original publication").expect("sealed output");
    assert_eq!((download.filename.as_str(), download.mime_type.as_str(), download.encoding.as_deref()), (fixture["filename"].as_str().unwrap(), fixture["mimeType"].as_str().unwrap(), None));
    let ArtifactDownloadOutput { filename, mime_type, encoding, chunks, media_export_handle, media_export_metadata, notices } = download;
    assert!(notices.is_empty());
    assert!(media_export_handle.is_none() && media_export_metadata.is_none());
    let mut actual = Vec::new();
    loop {
        let (mut part, mut terminal) = (None, false);
        let available = caller.turn(stock(), |cx| chunks.take_chunk_original(&mut part, &mut terminal, cx)).expect("original drain");
        if !available { continue; } else if terminal { break; }
        let part = part.expect("output chunk");
        actual.extend_from_slice(&part);
        retire(part, &mut caller);
    }
    assert_eq!(actual, expected.as_bytes());
    if let Some(path) = std::env::var_os("SEMIO_IFC_HOST_FIXTURE_OUTPUT") { std::fs::write(path, &actual).expect("host fixture output"); }
    handoff.begin_close();
    for _ in 0..65536 {
        if handoff.terminal_is_empty() { break; }
        let demand = handoff.close_demands(4096).expect("handoff close demand");
        caller.turn(stock(), |cx| close_original_effect_step(cx, demand, |effect| handoff.close_step(4096, effect))).expect("handoff close");
    }
    assert!(handoff.terminal_is_empty());
    retire((filename, mime_type, encoding, chunks), &mut caller);
    caller.retire(stock());
}
