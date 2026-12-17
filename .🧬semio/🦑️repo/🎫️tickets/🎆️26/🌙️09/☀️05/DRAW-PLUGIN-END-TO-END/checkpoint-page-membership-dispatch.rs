//! 🔀️ Routes checkpoint page membership only to an implementing durable backend.
use super::*;
use semio_hub_directory::CheckpointPageDirectory;
impl CheckpointPageDirectory for HubDirectories {
 async fn stage_checkpoint_page(&self,reservation:&ArtifactCasReservation,ordinal:u32,digest:[u8;32],now_ms:u64)->DirectoryResult<()>{match self{Self::Sqlite(inner)=>inner.stage_checkpoint_page(reservation,ordinal,digest,now_ms).await,Self::Postgres(_)|Self::Neo4j(_)=>Err(DirectoryError::Backend("checkpoint page membership is unavailable for this backend".into()))}}
 async fn seal_checkpoint_pages(&self,reservation:&ArtifactCasReservation,pages:u32,now_ms:u64)->DirectoryResult<()>{match self{Self::Sqlite(inner)=>inner.seal_checkpoint_pages(reservation,pages,now_ms).await,Self::Postgres(_)|Self::Neo4j(_)=>Err(DirectoryError::Backend("checkpoint page membership is unavailable for this backend".into()))}}
 async fn published_checkpoint_has_page(&self,scope:&DocumentScope,checkpoint:ArtifactHash,digest:[u8;32])->DirectoryResult<bool>{match self{Self::Sqlite(inner)=>inner.published_checkpoint_has_page(scope,checkpoint,digest).await,Self::Postgres(_)|Self::Neo4j(_)=>Err(DirectoryError::Backend("checkpoint page membership is unavailable for this backend".into()))}}
}
