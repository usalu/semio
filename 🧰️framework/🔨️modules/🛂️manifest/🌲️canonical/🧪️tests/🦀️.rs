//! 🧪️ Host contribution canonical trees equal serde_json's parse of their `ToValue` wire.
use super::*;
use semio_framework_pack_json::{retained_alias,retained_alias_demand,ArtifactCanonicalJsonTreeCursor};
use semio_framework_value::{DslValue,Number,RetainedAllocationEffect,RetirementDemand,ToValue,ValueError,retained_clone::{RetainedCloneGrant,RetainedCloneStep}};
use semio_framework_value_clone_source_testing::FixtureSource;
use semio_framework_value_testing_admission as admission;

fn grant(demand:RetirementDemand)->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes.max(4096),maximum_capacity_bytes:demand.capacity_bytes.max(4096),maximum_release_bytes:demand.release_bytes.max(4096),maximum_depth:demand.depth.max(64)}}

fn lent<R>(bank:&mut admission::EffectBank,demand:RetirementDemand,run:impl FnOnce(&mut RetainedAllocationEffect<'_>)->R)->R{
 let(mut run,mut result)=(Some(run),None);
 let(poll,_)=admission::driven::<ValueError>(bank,grant(demand),1<<20,|effect,reply,_|{result=Some((run.take().expect("one lent action"))(effect));Ok(reply.complete(Ok(RetainedCloneStep::Progress(Default::default()))))});
 match poll{admission::RetainedWorkPoll::Complete(turn)=>{turn.result.expect("lent action");},admission::RetainedWorkPoll::Pending{..}=>panic!("lent action stayed pending")}
 bank.take_admitted();
 result.expect("lent action ran")
}

fn canonical<T:Tree+semio_framework_value::retirement::RetireOwned+Sync+'static>(root:T)->Vec<u8>{
 let mut bank=admission::EffectBank::new(admission::BankWallet::from_profile(&serde_json::json!({"items":1u64<<30,"copyBytes":1u64<<40,"capacityBytes":1u64<<40,"releaseBytes":1u64<<40,"depth":1u64<<20,"fuel":1u64<<60})));
 let source=FixtureSource::from_owner(root);
 let reference=source.borrow().project(0,|value|value as&dyn Tree);
 let(projection,_)=lent(&mut bank,retained_alias_demand(reference).unwrap(),|effect|retained_alias(reference,effect)).unwrap().expect("contribution canonical projection");
 let(mut cursor,_)=ArtifactCanonicalJsonTreeCursor::admit(projection,grant(ArtifactCanonicalJsonTreeCursor::constructor_demand())).unwrap_or_else(|(error,_)|panic!("contribution canonical cursor admission: {error}"));
 let mut output=Vec::new();
 for turn in 0..1_000_000{
  if cursor.terminal_is_empty(){break;}
  assert!(turn<999_999,"contribution canonical traversal did not settle");
  let demand=cursor.next_demand().unwrap();let mut byte=[0u8];let step=lent(&mut bank,demand,|effect|cursor.advance(&mut byte,effect)).unwrap();output.extend_from_slice(&byte[..step.written_bytes]);
 }
 assert!(cursor.is_complete());
 output
}

#[test]
fn program_contribution_canonical_tree_matches_its_to_value_wire_through_serde_json(){
 let payload=DslValue::Object(vec![("k".into(),DslValue::Array(vec![DslValue::Null,DslValue::Number(Number::Int(-2)),DslValue::String("é\"".into())]))]);
 for entry in [ProgramContributionEntry{plugin_id:"a.b".into(),topic_contribution:Some(TopicContribution::new("flow.extension",payload))},ProgramContributionEntry{plugin_id:"c".into(),topic_contribution:None}]{
  let wire=serde_json::Value::from(entry.to_value());
  let actual:serde_json::Value=serde_json::from_slice(&canonical(entry)).unwrap();
  assert_eq!(actual,wire);
 }
}
