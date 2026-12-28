//! 🧪️ Test-only model of publication freshness and source-bound replacement receipts.
use semio_plugin_decl_views::CapturedDocumentIncarnation;

#[derive(Clone,Copy)]
enum Step{Ordinary,Child,Start,Drain,Retire,Receipt}
#[derive(Clone,Copy)]
struct CommitReceipt{expected_handle:(u64,u64),receipt_handle:(u64,u64),mounted_owner:u64,receipt_owner:u64,previous:u64,committed:u64}
#[derive(Debug,PartialEq,Eq)]
struct Decision{allow:bool,adopt:Option<u64>}
fn decision(captured:Option<CapturedDocumentIncarnation>,live:u64,step:Step,receipt:Option<CommitReceipt>)->Decision{
 let current=captured.map(CapturedDocumentIncarnation::value);
 match step{
  Step::Ordinary|Step::Child|Step::Start=>Decision{allow:current==Some(live),adopt:None},
  Step::Drain|Step::Retire=>Decision{allow:true,adopt:None},
  Step::Receipt=>{let adopt=receipt.filter(|r|r.expected_handle==r.receipt_handle&&r.mounted_owner==r.receipt_owner&&current==Some(r.previous)&&r.previous.checked_add(1)==Some(r.committed)&&r.committed==live).map(|r|r.committed);Decision{allow:true,adopt}}
 }
}
fn number(value:&serde_json::Value)->u64{value.as_u64().unwrap_or_else(||value.as_str().unwrap().parse().unwrap())}
#[test]
fn source_bound_receipt_never_confuses_replacement_with_retirement(){
 let vectors:serde_json::Value=serde_json::from_str(include_str!("cases.json")).unwrap();
 for row in vectors.as_array().unwrap(){
  let captured=CapturedDocumentIncarnation::capture(number(&row["captured"]));let live=number(&row["live"]);
  let step=match row["step"].as_str().unwrap(){"ordinary"=>Step::Ordinary,"child"=>Step::Child,"start"=>Step::Start,"drain"=>Step::Drain,"retire"=>Step::Retire,"receipt"=>Step::Receipt,_=>panic!("unknown gate step")};
  let receipt=if matches!(step,Step::Receipt){Some(CommitReceipt{expected_handle:(number(&row["owner"]),number(&row["owner_generation"])),receipt_handle:(number(&row["handle"]),number(&row["handle_generation"])),mounted_owner:number(&row["mounted_owner"]),receipt_owner:number(&row["receipt_owner"]),previous:number(&row["previous"]),committed:number(&row["committed"])})}else{None};
  let actual=decision(Some(captured),live,step,receipt);let expected=Decision{allow:row["allow"].as_bool().unwrap(),adopt:row.get("adopt").map(number)};assert_eq!(actual,expected,"{}",row["name"]);
 }
 assert!(!decision(None,0,Step::Ordinary,None).allow);assert!(decision(None,0,Step::Retire,None).allow);
}
