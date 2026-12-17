//! 🪪️ Private page-membership facts tied to an exact checkpoint CAS reservation.
use super::*;
/// 🪪️ Stores immutable facts and reads only published checkpoint membership.
pub trait CheckpointPageDirectory: Send + Sync + 'static {
 /// 📥️ Appends one ordered page digest under an exact live reservation.
 async fn stage_checkpoint_page(&self,reservation:&ArtifactCasReservation,ordinal:u32,digest:[u8;32],now_ms:u64)->DirectoryResult<()>;
 /// 🔐️ Seals the trusted caller's complete page count under that reservation.
 async fn seal_checkpoint_pages(&self,reservation:&ArtifactCasReservation,pages:u32,now_ms:u64)->DirectoryResult<()>;
 /// 🔎️ Tests private membership only; a caller must independently authorize document access.
 async fn published_checkpoint_has_page(&self,scope:&DocumentScope,checkpoint:ArtifactHash,digest:[u8;32])->DirectoryResult<bool>;
}
