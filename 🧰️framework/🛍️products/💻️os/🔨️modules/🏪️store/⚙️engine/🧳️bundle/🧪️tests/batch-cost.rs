//! 🧪️ Branch counters remain bounded at their platform limit.
use super::*;
#[test]
fn branch_cost_saturates_without_changing_the_receipt(){
 for row in include_str!("batch-cost.csv").lines().skip(1){
  let fields:Vec<_>=row.split(',').collect();let number=|text:&str|match text{"max"=>usize::MAX,"max-1"=>usize::MAX-1,_=>text.parse().unwrap()};
  let(initial,increment,expected)=(number(fields[0]),number(fields[1]),number(fields[2]));
  let mut cost=BatchBranchCost{advances:0,copied_items:initial,copied_bytes:initial};let receipt=RetainedCloneProgress{copied_items:increment,copied_bytes:increment,..Default::default()};
  cost.record(receipt);assert_eq!((cost.copied_items,cost.copied_bytes),(expected,expected));assert_eq!((receipt.copied_items,receipt.copied_bytes),(increment,increment));
 }
 let mut cost=BatchBranchCost{advances:u64::MAX,..Default::default()};cost.record(Default::default());assert_eq!(cost.advances,u64::MAX);
}
