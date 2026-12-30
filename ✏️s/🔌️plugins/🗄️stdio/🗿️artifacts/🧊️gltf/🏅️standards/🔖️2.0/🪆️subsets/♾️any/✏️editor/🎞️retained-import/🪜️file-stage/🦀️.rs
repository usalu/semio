//! 🪜️ One file command donates its original owners through the mounted instance session.
use super::pending::{with_session,BeginTurn,FinishTurn,PendingPickSession,PickCheck,PickKey,PickStart,StageTurn};
use semio_framework_job::{OriginalTurnFailure,StepContext};
use semio_plugin::{ArtifactInferenceSessionAccess,ArtifactInstanceOperationOwnerHandle};

/// 🧵️ Retains this command's mounted lookup and admission frontiers until retirement.
#[derive(Default,semio_framework_value::RetireOwned)]
#[value(send_only)]
pub struct FileStage{access:ArtifactInferenceSessionAccess<PendingPickSession>,begin:BeginTurn,check:PickCheck,stage:StageTurn,done:bool}
impl FileStage{
 pub fn done(&self)->bool{self.done}
 /// 📏️ Admits the first-file metadata, then verifies this file against the mounted pick.
 pub fn prepare(&mut self,owner:&ArtifactInstanceOperationOwnerHandle,index:usize,total:usize,key:PickKey<'_>,start:&mut Option<PickStart>,cx:&mut StepContext<'_>)->Result<Option<usize>,OriginalTurnFailure>{
  with_session(owner,&mut self.access,cx,|session,cx|{if index==0&&!self.begin.done()&&!session.begin(start,&mut self.begin,cx)?{return Ok(None)}session.remaining(index,total,key,&mut self.check,cx)})?.map_or(Ok(None),Ok)
 }
 /// 📤️ Transfers a complete pick into the final work's private package boundary.
 pub fn finish(&mut self,owner:&ArtifactInstanceOperationOwnerHandle,key:PickKey<'_>,finish:&mut FinishTurn,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{Ok(with_session(owner,&mut self.access,cx,|session,cx|session.finish(key,finish,cx))?.unwrap_or(false))}
 /// ♻️ Retires completed session metadata after its package is in this work.
 pub fn retire_completed(&mut self,owner:&ArtifactInstanceOperationOwnerHandle,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{Ok(with_session(owner,&mut self.access,cx,|session,cx|session.abandon(cx))?.unwrap_or(false))}
 /// 📥️ Donates an already-admitted file and, on index zero, its admitted pick metadata.
 pub fn step(&mut self,owner:&ArtifactInstanceOperationOwnerHandle,index:usize,total:usize,key:PickKey<'_>,start:&mut Option<PickStart>,file:&mut Option<(String,Vec<u8>)>,cx:&mut StepContext<'_>)->Result<bool,OriginalTurnFailure>{
  if self.done{return Ok(true)}
  let result=with_session(owner,&mut self.access,cx,|session,cx|{if index==0&&!self.begin.done()&&!session.begin(start,&mut self.begin,cx)?{return Ok(false)}session.stage(index,total,key,file,&mut self.stage,cx)})?;
  self.done=result.unwrap_or(false);Ok(self.done)
 }
}

#[cfg(test)]
#[path="🧪️tests/🦀️.rs"]
mod tests;
