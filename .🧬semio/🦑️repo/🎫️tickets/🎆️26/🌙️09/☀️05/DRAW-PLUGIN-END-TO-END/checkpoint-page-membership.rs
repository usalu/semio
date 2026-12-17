//! 🪪️ Immutable checkpoint-scoped page facts under an exact live CAS reservation.
use super::*;
const MAX_PAGES: u32 = 131_072;
fn conflict(message: &'static str) -> DirectoryError { DirectoryError::Conflict(message.into()) }
fn check_reservation(tx: &Transaction<'_>, token: &ArtifactCasReservation, now_ms: u64) -> DirectoryResult<i64> {
 let epoch=i64::try_from(token.write_epoch).map_err(backend)?;
 let generation=i64::try_from(token.generation).map_err(backend)?;
 let expiry=i64::try_from(token.expires_at_ms).map_err(backend)?;
 let now=i64::try_from(now_ms).map_err(backend)?;
 let plan=encode_artifact_cas_ownership_v1(&token.plan).map_err(|e|conflict_error(e.to_string()))?;
 let live:i64=tx.query_row("SELECT EXISTS(SELECT 1 FROM hub_artifact_cas_reservation WHERE space_id=?1 AND document_id=?2 AND checkpoint_id=?3 AND generation=?4 AND write_epoch=?5 AND expires_at_ms=?6 AND expires_at_ms>?7 AND plan=?8)",rusqlite::params![token.plan.scope.space_id,token.plan.scope.document_id,token.plan.checkpoint_id.0.as_slice(),generation,epoch,expiry,now,plan],|r|r.get(0)).map_err(backend)?;
 if live==0{return Err(conflict("checkpoint page reservation is missing, expired, or superseded"))}Ok(epoch)
}
fn conflict_error(message:String)->DirectoryError{DirectoryError::Conflict(message)}
impl semio_hub_directory::CheckpointPageDirectory for SqliteDirectory {
 /// 📥️ Appends one ordered page fact under the exact reservation; identical retries are idempotent.
 async fn stage_checkpoint_page(&self,token:&ArtifactCasReservation,ordinal:u32,digest:[u8;32],now_ms:u64)->DirectoryResult<()> {
  if ordinal>=MAX_PAGES{return Err(conflict("checkpoint page count exceeds bound"))}let mut conn=self.lock()?;let tx=conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).map_err(backend)?;let epoch=check_reservation(&tx,token,now_ms)?;let scope=&token.plan.scope;let id=token.plan.checkpoint_id.0.as_slice();
  let sealed:i64=tx.query_row("SELECT EXISTS(SELECT 1 FROM hub_checkpoint_page_seal WHERE space_id=?1 AND document_id=?2 AND checkpoint_id=?3 AND write_epoch=?4)",rusqlite::params![scope.space_id,scope.document_id,id,epoch],|r|r.get(0)).map_err(backend)?;
  let previous:Option<Vec<u8>>=tx.query_row("SELECT digest FROM hub_checkpoint_page_fact WHERE space_id=?1 AND document_id=?2 AND checkpoint_id=?3 AND write_epoch=?4 AND ordinal=?5",rusqlite::params![scope.space_id,scope.document_id,id,epoch,i64::from(ordinal)],|r|r.get(0)).optional().map_err(backend)?;
  if let Some(previous)=previous {if previous!=digest{return Err(conflict("checkpoint page fact changed"))}tx.commit().map_err(backend)?;return Ok(())}
  if sealed!=0{return Err(conflict("checkpoint page ledger is sealed"))}
  let next:i64=tx.query_row("SELECT COALESCE(MAX(ordinal)+1,0) FROM hub_checkpoint_page_fact WHERE space_id=?1 AND document_id=?2 AND checkpoint_id=?3 AND write_epoch=?4",rusqlite::params![scope.space_id,scope.document_id,id,epoch],|r|r.get(0)).map_err(backend)?;
  if next!=i64::from(ordinal){return Err(conflict("checkpoint page facts must be consecutive"))}
  tx.execute("INSERT INTO hub_checkpoint_page_fact(space_id,document_id,checkpoint_id,write_epoch,ordinal,digest) VALUES (?1,?2,?3,?4,?5,?6)",rusqlite::params![scope.space_id,scope.document_id,id,epoch,i64::from(ordinal),digest.as_slice()]).map_err(backend)?;tx.commit().map_err(backend)?;Ok(())
 }
 /// 🔐️ Seals only the complete consecutive set; the trusted caller supplies the verified count.
 async fn seal_checkpoint_pages(&self,token:&ArtifactCasReservation,pages:u32,now_ms:u64)->DirectoryResult<()> {
  if pages>MAX_PAGES{return Err(conflict("checkpoint page count exceeds bound"))}let mut conn=self.lock()?;let tx=conn.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate).map_err(backend)?;let epoch=check_reservation(&tx,token,now_ms)?;let scope=&token.plan.scope;let id=token.plan.checkpoint_id.0.as_slice();
  let count:i64=tx.query_row("SELECT COALESCE(MAX(ordinal)+1,0) FROM hub_checkpoint_page_fact WHERE space_id=?1 AND document_id=?2 AND checkpoint_id=?3 AND write_epoch=?4",rusqlite::params![scope.space_id,scope.document_id,id,epoch],|r|r.get(0)).map_err(backend)?;if count!=i64::from(pages){return Err(conflict("checkpoint page seal count differs"))}
  let previous:Option<i64>=tx.query_row("SELECT pages FROM hub_checkpoint_page_seal WHERE space_id=?1 AND document_id=?2 AND checkpoint_id=?3 AND write_epoch=?4",rusqlite::params![scope.space_id,scope.document_id,id,epoch],|r|r.get(0)).optional().map_err(backend)?;if let Some(previous)=previous {if previous!=count{return Err(conflict("checkpoint page seal changed"))}}else{tx.execute("INSERT INTO hub_checkpoint_page_seal(space_id,document_id,checkpoint_id,write_epoch,pages) VALUES (?1,?2,?3,?4,?5)",rusqlite::params![scope.space_id,scope.document_id,id,epoch,count]).map_err(backend)?;}tx.commit().map_err(backend)?;Ok(())
 }
 /// 🔎️ Tests private membership only for a currently published exact checkpoint reference.
 async fn published_checkpoint_has_page(&self,scope:&DocumentScope,checkpoint:ArtifactHash,digest:[u8;32])->DirectoryResult<bool>{let conn=self.lock()?;let value:i64=conn.query_row("SELECT EXISTS(SELECT 1 FROM hub_artifact_cas_reference r JOIN hub_checkpoint_page_seal s ON s.space_id=r.space_id AND s.document_id=r.document_id AND s.checkpoint_id=r.checkpoint_id AND s.write_epoch=r.write_epoch JOIN hub_checkpoint_page_fact p ON p.space_id=s.space_id AND p.document_id=s.document_id AND p.checkpoint_id=s.checkpoint_id AND p.write_epoch=s.write_epoch WHERE r.space_id=?1 AND r.document_id=?2 AND r.checkpoint_id=?3 AND p.ordinal<s.pages AND p.digest=?4)",rusqlite::params![scope.space_id,scope.document_id,checkpoint.0.as_slice(),digest.as_slice()],|r|r.get(0)).map_err(backend)?;Ok(value!=0)}
}
