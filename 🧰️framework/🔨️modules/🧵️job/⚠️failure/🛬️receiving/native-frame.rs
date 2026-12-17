//! 🛟️ Keeps a native frame recovery outcome and its original receiving refusal together.
use super::{OriginalReceivingPrimary,RetainedCloneProgress};
use semio_framework_job_receiving::OriginalNativeReceivingOutcome;
use semio_framework_value_retained_clone::{RetainedWorkOutcome,retirement::{RetireOwned,RetirementSupport}};

/// 🚦️ The original frame recovery state without transferring any child owner.
#[derive(Clone,Copy,Debug,PartialEq,Eq)]
pub enum OriginalNativeFrameStatus { Idle, Pending, Settled(RetainedCloneProgress), ChildPending, Unsupported }

/// 📬️ An original frame outcome and its independently measured Work.
#[derive(Debug)]
pub struct OriginalNativeFrameOutcome(RetainedWorkOutcome<OriginalNativeFrameStatus,OriginalReceivingPrimary>);
impl OriginalNativeFrameOutcome {
 /// 🔓️ Returns the full original frame outcome after Source settlement.
 pub fn into_outcome(self)->RetainedWorkOutcome<OriginalNativeFrameStatus,OriginalReceivingPrimary>{self.0}
 /// 🚦️ Borrows the completed frame status.
 pub fn status(&self)->Option<OriginalNativeFrameStatus>{self.0.result.as_ref().ok().copied()}
 /// ⚠️ Borrows the original frame refusal.
 pub fn failure(&self)->Option<&OriginalReceivingPrimary>{self.0.result.as_ref().err()}
 /// ⛽️ Returns the original callback Work.
 pub fn work(&self)->u128{self.0.work}
 /// 📊️ Returns the original frame's physical receipt.
 pub fn retained_progress(&self)->RetainedCloneProgress{match &self.0.result{Ok(OriginalNativeFrameStatus::Settled(progress))=>*progress,Ok(_)=>Default::default(),Err(failure)=>failure.retained_progress()}}
}
impl From<RetainedWorkOutcome<OriginalNativeFrameStatus,OriginalReceivingPrimary>> for OriginalNativeFrameOutcome {
 fn from(outcome:RetainedWorkOutcome<OriginalNativeFrameStatus,OriginalReceivingPrimary>)->Self{Self(outcome)}
}
impl RetireOwned for OriginalNativeFrameOutcome {
 type RetirementCursor=<Option<OriginalReceivingPrimary> as RetireOwned>::RetirementCursor;
 fn retirement_ready(&self)->bool{self.failure().is_none_or(RetireOwned::retirement_ready)}
 fn retirement_seed(self)->Self::RetirementCursor{self.0.result.err().retirement_seed()}
 fn controlled_retirement_supported()->bool{<Option<OriginalReceivingPrimary> as RetireOwned>::controlled_retirement_supported()}
 fn controlled_retirement_supported_in(path:&RetirementSupport<'_>)->bool{path.supports::<Option<OriginalReceivingPrimary>>()}
}

/// 🔗️ The original frame recovery and all independent Source refusals.
pub type OriginalNativeFrameSource=OriginalNativeReceivingOutcome<OriginalNativeFrameOutcome>;

#[cfg(test)]
mod tests {
 use super::*;
 use semio_framework_value_retained_clone::{ValueError,ValueRefusalKind};
 #[test]
 fn frame_retains_status_receipt_work_and_failure() {
  let cases:serde_json::Value=serde_json::from_str(include_str!("🧪️tests/native-frame.json")).unwrap();
  for row in cases.as_array().unwrap(){
   let expected=RetainedCloneProgress{copied_items:row["items"].as_u64().unwrap() as usize,copied_bytes:row["bytes"].as_u64().unwrap() as usize,..Default::default()};
   let result=match row["status"].as_str().unwrap(){
    "idle"=>Ok(OriginalNativeFrameStatus::Idle),"pending"=>Ok(OriginalNativeFrameStatus::Pending),
    "settled"=>Ok(OriginalNativeFrameStatus::Settled(expected)),"childPending"=>Ok(OriginalNativeFrameStatus::ChildPending),
    "unsupported"=>Ok(OriginalNativeFrameStatus::Unsupported),"failed"=>Err(ValueError::literal(ValueRefusalKind::InvariantViolated,"frame fixture failure").into()),_=>panic!("fixture status")
   };
   let frame=OriginalNativeFrameOutcome::from(RetainedWorkOutcome{result,work:u128::from(row["work"].as_u64().unwrap())});
   assert_eq!(frame.work(),u128::from(row["work"].as_u64().unwrap()));assert_eq!(frame.retained_progress(),expected);
   assert_eq!(frame.failure().is_some(),row["status"]=="failed");assert_eq!(frame.status().is_some(),row["status"]!="failed");
   let turn=frame.into_outcome();assert_eq!(turn.work,u128::from(row["work"].as_u64().unwrap()));
  }
 }
}
