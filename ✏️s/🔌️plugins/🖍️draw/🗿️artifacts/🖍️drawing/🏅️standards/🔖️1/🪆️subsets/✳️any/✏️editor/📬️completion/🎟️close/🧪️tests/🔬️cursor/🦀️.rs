use super::*;
use semio_framework_job::OriginalRetirementPump;
use semio_framework_value::{OriginalRetirementPoll, RetainedWorkPoll, retirement::{RetirementCursor,RetirementStep}};

fn effect_turn<T>(grant: RetainedCloneGrant, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> T) -> T {
    let mut turn = OriginalRetirementPump::new().turn(1 << 24, u64::MAX, || Some(0), grant).unwrap();
    turn.with_effect(run).unwrap().unwrap().0
}

fn receipt(poll: OriginalRetirementPoll) -> (RetainedCloneProgress, u128) {
    match poll {
        RetainedWorkPoll::Complete(turn) => (turn.result.unwrap().progress(), turn.work),
        RetainedWorkPoll::Pending { work } => (Default::default(), work),
    }
}

fn grant(demand: RetirementDemand) -> RetainedCloneGrant {
    RetainedCloneGrant {
        maximum_items: 1,
        maximum_copy_bytes: demand.copy_bytes,
        maximum_capacity_bytes: demand.capacity_bytes,
        maximum_release_bytes: demand.release_bytes,
        maximum_depth: demand.depth,
    }
}
#[test]
fn completion_final_header_close_reports_actual_work_separately_from_bytes(){
 let expected:serde_json::Value=serde_json::from_str(include_str!("../../📐️.json")).unwrap();
 let mut cursor=Cursor{original:ManuallyDrop::new(Some(Source::Emit(Default::default(),Default::default()))),phase:18,faulted:false};
 let denied=effect_turn(Default::default(),|effect|cursor.close_step(0,effect));assert!(matches!(&denied,RetirementStep::BudgetExhausted));assert!(cursor.original.is_some());
 let clear=effect_turn(grant(cursor.next_demand(0).unwrap()),|effect|cursor.close_step(0,effect));assert!(cursor.terminal_is_empty());
 let cached=effect_turn(Default::default(),|effect|cursor.close_step(0,effect));
 let actual=serde_json::json!({"role":"completion","turns":[{"case":"denied","work":denied.work(),"items":0,"copyBytes":0},{"case":"clear","work":clear.work(),"items":1,"copyBytes":0},{"case":"cached","work":cached.work(),"items":0,"copyBytes":0}]});assert_eq!(actual,expected);assert!(matches!(clear,RetirementStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:0,..},1)));
}
