//! 🔏️ Bounded record hashing reborrows the original canonical source on every turn.
use super::*;
use semio_framework_hash::Sha256;
use semio_framework_value::retained_clone::retained_clone_grant_admits;

/// 🧮️ Counts canonical bytes before hashing their exact length-framed record without a JSON allocation.
pub struct ArtifactCanonicalRecordDigest {
 cursor:ArtifactCanonicalJsonCursor,
 hash:Sha256,
 length:u64,
 offset:usize,
 phase:u8,
 result:Option<[u8;32]>,
}
/// 🎟️ The most canonical encoder steps one record digest unit batches inside its grant.
const ARTIFACT_CANONICAL_RECORD_UNIT_STEPS:usize=64;
impl Default for ArtifactCanonicalRecordDigest{fn default()->Self{Self{cursor:Default::default(),hash:Sha256::new(),length:0,offset:0,phase:0,result:None}}}
impl ArtifactCanonicalRecordDigest{
 pub fn digest(&self)->Option<[u8;32]>{self.result}
 pub fn next_demand(&self)->RetirementDemand{
  match self.phase{0|3=>self.cursor.next_encode_demand(),1=>RetirementDemand{copy_bytes:size_of::<ArtifactCanonicalJsonCursor>(),depth:1,..Default::default()},2=>RetirementDemand{copy_bytes:1,depth:1,..Default::default()},4=>RetirementDemand{copy_bytes:size_of::<Sha256>()+32,depth:1,..Default::default()},_=>Default::default()}
 }
 pub fn advance(&mut self,source:&(impl ArtifactCanonicalJson+?Sized),domain:&[u8],prefix:&[u8],grant:RetainedCloneGrant)->semio_framework_value::RetainedWorkOutcome{
  let mut work=0;let result=(||{
  let demand=self.next_demand();if self.phase==5{return Ok(RetainedCloneStep::Complete(Default::default()))}if !retained_clone_grant_admits(grant,demand){return Ok(RetainedCloneStep::Progress(Default::default()))}
  work=1;
  if self.phase==4{self.result=Some(self.hash.clone().finalize());self.phase=5;return Ok(RetainedCloneStep::Complete(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
  if self.phase==1{self.cursor=Default::default();self.phase=2;return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:demand.copy_bytes,..Default::default()}))}
  if self.phase==2{
   let domain_length=(domain.len()as u64).to_be_bytes();let prefix_length=(prefix.len()as u64).to_be_bytes();let length=self.length.to_be_bytes();let mut at=self.offset;let mut copied=0;
   let parts=[b"semio.artifact.cursor.v2".as_slice(),domain_length.as_slice(),domain,prefix_length.as_slice(),prefix,length.as_slice()];
   let frame_len=parts.iter().try_fold(0usize,|sum,part|sum.checked_add(part.len())).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"canonical record frame extent overflow"))?;
   let limit=grant.maximum_copy_bytes.min(ARTIFACT_CANONICAL_JSON_BULK_BYTES);
   for part in parts{if at>=part.len(){at-=part.len();continue}let count=(part.len()-at).min(limit-copied);self.hash.update(&part[at..at+count]);copied+=count;at=0;if copied==limit{break}}
   self.offset+=copied;if self.offset==frame_len{self.phase=3;}
   return Ok(RetainedCloneStep::Progress(RetainedCloneProgress{copied_items:1,copied_bytes:copied,..Default::default()}))
  }
  let mut output=[0;ARTIFACT_CANONICAL_JSON_BULK_BYTES];let mut emitted=0;let mut total=RetainedCloneProgress::default();
  for _ in 0..ARTIFACT_CANONICAL_RECORD_UNIT_STEPS{
   let left=RetainedCloneGrant{maximum_items:grant.maximum_items.saturating_sub(total.copied_items),maximum_copy_bytes:grant.maximum_copy_bytes.saturating_sub(total.copied_bytes),maximum_capacity_bytes:grant.maximum_capacity_bytes.saturating_sub(total.retained_capacity_bytes),maximum_release_bytes:grant.maximum_release_bytes.saturating_sub(total.released_bytes),..grant};
   let step=self.cursor.encode_chunk_admitted(source,&mut output[..ARTIFACT_CANONICAL_JSON_BULK_BYTES-emitted],left).map_err(|error|error.reason)?;
   if self.phase==0{self.length=self.length.checked_add(step.written_bytes as u64).ok_or_else(||ValueError::literal(ValueRefusalKind::OwnershipLimit,"canonical record byte extent overflow"))?}else{self.hash.update(&output[..step.written_bytes])}
   emitted+=step.written_bytes;let progress=step.ownership.progress();total=total.saturating_add(progress);
   if matches!(step.ownership,RetainedCloneStep::Complete(_)){self.phase=if self.phase==0{1}else{4};break}
   if progress==RetainedCloneProgress::default()||total.copied_items>=grant.maximum_items||emitted==ARTIFACT_CANONICAL_JSON_BULK_BYTES{break}
  }
  Ok(RetainedCloneStep::Progress(total))
  })();semio_framework_value::RetainedWorkOutcome{result,work}
 }
}

#[cfg(test)]
#[path="🧪️.rs"]
mod tests;
