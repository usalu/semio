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
