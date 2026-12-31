use super::{source_fault_required,JobPublicationKind};

#[test]
fn source_authority_preserves_fault_and_refuses_foreign_publication() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["sourceAuthorityCases"].as_array().unwrap() {
        let kind=match row["publication"].as_str().unwrap(){"none"=>None,"fault"=>Some(JobPublicationKind::Fault),"checkpoint"=>Some(JobPublicationKind::Checkpoint{applied_progress:1}),_=>panic!("unknown publication")};
        let outcome=match source_fault_required(row["matches"].as_bool().unwrap(),kind){Ok(false)=>"continue",Ok(true)=>"stage-fault",Err(_)=>"refuse"};
        assert_eq!(outcome,row["expected"].as_str().unwrap());
    }
}

#[test]
fn empty_export_publishes_typed_refusal_only_after_composition() {
    let fixture:serde_json::Value=serde_json::from_str(include_str!("🧫️fixtures/🔣️.json")).unwrap();
    for row in fixture["emptyExportCases"].as_array().unwrap() {
        let actual=semio_s_artifact_raster_raster_editor_export_work::empty_refusal_ready(row["phase"].as_u64().unwrap() as u8,row["bandReady"].as_bool().unwrap(),row["empty"].as_bool().unwrap());
        assert_eq!(actual,row["refusal"].as_bool().unwrap());
    }
    let fault=semio_framework_diagnostic::try_decode_fault_bytes(super::EMPTY_EXPORT_FAULT.as_bytes()).expect("canonical typed fault");
    assert_eq!(fault.code.0,"raster.export.no-visible-pixels");
}
