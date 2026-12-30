//! 🧪️ Mounted lifecycle controls preserve sequence and owner identity.
use super::*;
use semio_plugin::{ArtifactInstanceOperationOwnerAliasRetirement,plugin_app_close_prelude::EmptyArtifactInstanceOperationOwner};
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
#[test]
fn mounted_begin_rejects_stale_abort_and_retires_matching_abort(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("../../🗃️pending/🧪️tests/lifecycle.json")).unwrap();let owner=ArtifactInstanceOperationOwnerHandle::new(Box::new(EmptyArtifactInstanceOperationOwner));let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut begin=PickControl::default();for _ in 0..10000{if begin.done(){break}caller.work_turn(grant,4096,|cx|{begin.step(&owner,Control::Begin,fixture["first"].as_str(),cx)?;Ok(())}).unwrap()}assert!(begin.done());caller.retire_owned(begin,grant);
 let mut wrong=PickControl::default();let mut refused=false;for _ in 0..10000{let result=caller.work_turn(grant,4096,|cx|{wrong.step(&owner,Control::Abort,fixture["next"].as_str(),cx)?;Ok(())});if result.is_err(){refused=true;break}}assert!(refused);caller.retire_owned(wrong,grant);
 let mut abort=PickControl::default();for _ in 0..10000{if abort.done(){break}caller.work_turn(grant,4096,|cx|{abort.step(&owner,Control::Abort,fixture["first"].as_str(),cx)?;Ok(())}).unwrap()}assert!(abort.done());caller.retire_owned(abort,grant);let mut alias=ArtifactInstanceOperationOwnerAliasRetirement::new(owner);for _ in 0..10000{if alias.terminal_is_empty(){break}caller.turn(grant,|cx|{alias.step(cx,grant).map_err(OriginalTurnFailure::from)?;Ok(())}).unwrap()}assert!(alias.terminal_is_empty());caller.finish();
}
