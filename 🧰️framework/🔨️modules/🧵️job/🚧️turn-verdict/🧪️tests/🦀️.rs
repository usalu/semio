use super::*;
use semio_framework_value_retained_clone::{RetainedCloneProgress,ValueError};

fn law()->serde_json::Value{serde_json::from_str(include_str!("../🧫️fixtures/🔣️.json")).expect("turn verdict fixture")}
fn axes(value:&serde_json::Value)->Vec<usize>{value.as_array().expect("axes").iter().map(|axis|axis.as_u64().expect("axis") as usize).collect()}

#[test]
fn a_step_waits_only_while_it_fits_a_whole_turn_and_patience_lasts(){
    let law=law();
    assert_eq!(law["idleLimit"],TURN_IDLE_LIMIT);
    for row in law["verdicts"].as_array().expect("verdicts"){
        let(need,turn)=(axes(&row["need"]),axes(&row["turn"]));
        let need=RetirementDemand{copy_bytes:need[0],capacity_bytes:need[1],release_bytes:need[2],depth:need[3]};
        let turn=RetainedCloneGrant{maximum_items:turn[0],maximum_copy_bytes:turn[1],maximum_capacity_bytes:turn[2],maximum_release_bytes:turn[3],maximum_depth:turn[4]};
        let verdict=match turn_verdict(need,turn,row["idle"].as_u64().expect("idle") as u32){TurnVerdict::Wait=>"wait",TurnVerdict::Failed(refusal)=>refusal.code()};
        assert_eq!(verdict,row["verdict"].as_str().expect("verdict"),"{}",row["name"]);
    }
    let mut patience=TurnPatience::default();
    assert_eq!((patience.observe(false),patience.observe(false),patience.observe(true),patience.observe(false)),(1,2,0,1));
}

#[test]
fn only_a_violated_invariant_or_a_refused_settlement_stays_terminal(){
    for row in law()["containment"].as_array().expect("containment"){
        let kind=ValueRefusalKind::from_wire(row["cause"].as_str().expect("cause")).expect("refusal kind");
        let failure=OriginalTurnFailure::from(ValueError::literal(kind,"injected").with_retained_progress(RetainedCloneProgress{copied_items:1,..Default::default()}));
        assert_eq!(contained_fault(&failure).map(|fault|fault.code.0),row["code"].as_str().map(str::to_owned),"{}",row["cause"]);
    }
    let fault=OriginalTurnFailure::from(Fault::new(FaultOrigin::Framework,"toolRun.injected","injected"));
    assert_eq!(contained_fault(&fault).map(|fault|fault.code.0).as_deref(),Some("toolRun.injected"));
    let mut refused=OriginalTurnFailure::from(Fault::new(FaultOrigin::Framework,"toolRun.injected","injected"));
    refused.receipt_refusal=Some(ValueError::literal(ValueRefusalKind::WorkLimit,"injected receipt"));
    assert_eq!(contained_fault(&refused),None);
}
