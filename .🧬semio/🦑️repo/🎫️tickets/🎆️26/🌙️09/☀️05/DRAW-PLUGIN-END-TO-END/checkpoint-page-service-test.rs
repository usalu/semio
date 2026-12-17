//! 🪪️ Real service reservation, publication and SQLite recovery law.
use super::*;
use semio_hub_directory::CheckpointPageDirectory;

#[tokio::test]
async fn checkpoint_page_reservation_survives_reopen_and_rebuild(){
 let root=semio_hub_testing::test_artifact_root().join(format!("checkpoint-page-{}",time_ordered_id()));
 std::fs::create_dir_all(&root).unwrap();
 let path=root.join("directory.sqlite");
 let f=GenesisFixture::create_at(path.to_str().unwrap()).await;
 let reservation=f.reservation.clone();let scope=f.intent.scope.clone();let checkpoint=f.checkpoint.clone();let intent=f.intent.clone();let prepared=f.prepared.clone();let digest=[0xaau8;32];let second=[0xbbu8;32];
 let now=now_ms()as u64;
 assert!(!f.service.dir.published_checkpoint_has_page(&scope,checkpoint.checkpoint_id,digest).await.unwrap());
 let mut wrong=reservation.clone();wrong.plan.scope.document_id="other-document".into();
 assert!(f.service.dir.stage_checkpoint_page(&wrong,0,digest,now).await.is_err());
 let mut wrong=reservation.clone();wrong.plan.checkpoint_id=ArtifactHash([0;32]);
 assert!(f.service.dir.stage_checkpoint_page(&wrong,0,digest,now).await.is_err());
 let mut wrong=reservation.clone();wrong.write_epoch+=1;
 assert!(f.service.dir.stage_checkpoint_page(&wrong,0,digest,now).await.is_err());
 assert!(f.service.dir.stage_checkpoint_page(&reservation,0,digest,reservation.expires_at_ms).await.is_err());
 assert!(f.service.dir.stage_checkpoint_page(&reservation,1,second,now).await.is_err());
 f.service.dir.stage_checkpoint_page(&reservation,0,digest,now).await.unwrap();
 assert!(f.service.dir.stage_checkpoint_page(&reservation,0,second,now).await.is_err());
 assert!(f.service.dir.seal_checkpoint_pages(&reservation,2,now).await.is_err());
 drop(f);
 let sqlite=SqliteDirectory::connect(path.to_str().unwrap()).await.unwrap();let backend=Arc::new(HubDirectories::Sqlite(sqlite));let service=DirectoryService::new(backend.clone(),32);
 backend.stage_checkpoint_page(&reservation,1,second,now_ms()as u64).await.unwrap();
 backend.seal_checkpoint_pages(&reservation,2,now_ms()as u64).await.unwrap();
 assert!(backend.stage_checkpoint_page(&reservation,2,[0xcc;32],now_ms()as u64).await.is_err());
 assert!(!backend.published_checkpoint_has_page(&scope,checkpoint.checkpoint_id,digest).await.unwrap());
 service.publish_document_genesis(intent,&prepared,checkpoint.clone(),reservation.clone(),now_ms()as u64).await.unwrap();
 assert!(backend.stage_checkpoint_page(&reservation,0,digest,now_ms()as u64).await.is_err());
 assert!(backend.published_checkpoint_has_page(&scope,checkpoint.checkpoint_id,digest).await.unwrap());
 assert!(!backend.published_checkpoint_has_page(&scope,checkpoint.checkpoint_id,[0xcc;32]).await.unwrap());
 let other=directory::os_directory::DocumentScope::new(scope.space_id.clone(),"other-document");
 assert!(!backend.published_checkpoint_has_page(&other,checkpoint.checkpoint_id,digest).await.unwrap());
 assert!(!backend.published_checkpoint_has_page(&scope,ArtifactHash([0;32]),digest).await.unwrap());
 drop(service);drop(backend);
 let reopened=SqliteDirectory::connect(path.to_str().unwrap()).await.unwrap();
 assert!(reopened.published_checkpoint_has_page(&scope,checkpoint.checkpoint_id,second).await.unwrap());
 reopened.rebuild_projections().await.unwrap();
 assert!(reopened.published_checkpoint_has_page(&scope,checkpoint.checkpoint_id,second).await.unwrap());
 {let conn=reopened.lock().unwrap();conn.execute("DELETE FROM hub_artifact_cas_reference WHERE space_id=?1 AND document_id=?2 AND checkpoint_id=?3",rusqlite::params![scope.space_id,scope.document_id,checkpoint.checkpoint_id.0.as_slice()]).unwrap();}
 assert!(!reopened.published_checkpoint_has_page(&scope,checkpoint.checkpoint_id,second).await.unwrap());
 drop(reopened);std::fs::remove_dir_all(root).unwrap();
}
