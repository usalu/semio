#[cfg(test)] mod folder_law {
 use super::*;
 use semio_framework::{MediaClass,MediaForm,MediaType,kernel::{OriginalMediaWireAck,Effect,Event,RequestId,RequestOutcome}};
 use std::sync::{Arc,Mutex};
 #[test]
 fn exact_ingress_owner_reaches_bounded_folder_and_correlated_completion(){
  semio_framework_async::block_on(async {
   let folder=std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").unwrap()).join(format!("media-ingress-{}",std::process::id()));std::fs::create_dir_all(&folder).unwrap();
   let store=Arc::new(semio_os_store_sync_native::FolderEventLogStorage::new(folder.clone()));let state=Arc::new(Mutex::new(None));let pool=semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch,1));let cancel=semio_framework_async::CancelToken::root_now();
   let loan=OriginalMediaWireLoan{operation_id:"00000000000000a1".into(),generation:"0000000000000009".into(),instance_id:7,document_id:"doc".into(),base_revision:"a".repeat(64)};let request=NativeOriginalMediaRequest{loan:loan.clone(),maximum:32,generation:9};let transfer=NativeOriginalMediaTransfer{request:&request,sequence:31,extent:3};
   let mut cross=|_,owner:Option<NativeOriginalMediaEffectOwner>,_closing|{let owner=owner.unwrap();let store=store.clone();let state=state.clone();let pool=pool.clone();let cancel=cancel.clone();let loan=loan.clone();async move{
    let mut page=Vec::new();page.extend_from_slice(b"SPB1");page.extend_from_slice(&0u32.to_be_bytes());page.extend_from_slice(&1u32.to_be_bytes());page.extend_from_slice(&3u64.to_be_bytes());page.extend_from_slice(&3u32.to_be_bytes());page.extend_from_slice(&[0;32]);page.extend_from_slice(b"abc");
    let effect=Effect::BlobWrite{req:RequestId(23),media_type:MediaType{class:MediaClass::Data,form:MediaForm::Value},bytes:page};let expected=blob_write_request(Some(&owner),std::slice::from_ref(&effect)).unwrap();
    let reply=crate::folder_handler::handle(pool,store,state,owner,effect,cancel).await.unwrap();validate_blob_completion(expected,&reply).unwrap();match reply{Event::Completed{result:RequestOutcome::Ok(bytes),..}=>assert!(String::from_utf8(bytes).unwrap().contains(env!("SCOPED_PAGE_ORACLE"))),_=>panic!("wrong native completion")}
    Ok(CommandIngressStatus::OriginalMediaAck(OriginalMediaWireAck{loan,owner:31,seq:31,kind:ORIGINAL_MEDIA_COMMAND_KIND,extent:3,phase:Phase::Complete,page_index:None,result:Receipt::Accepted}))
   }};
   transfer.cross(Crossing::Complete,&mut cross,&||true).await.unwrap();drop(cross);drop(pool);drop(store);std::fs::remove_dir_all(folder).unwrap();
  });
 }
 #[test]
 fn actual_program_bridge_reenters_held_instance_with_worker_receipt(){
  semio_framework_async::block_on(async {
   let folder=std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").unwrap()).join(format!("media-reentry-{}",std::process::id()));std::fs::create_dir_all(&folder).unwrap();
   let store=Arc::new(semio_os_store_sync_native::FolderEventLogStorage::new(folder.clone()));let state=Arc::new(Mutex::new(None));let pool=semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch,1));let cancel=semio_framework_async::CancelToken::root_now();
   let loan=OriginalMediaWireLoan{operation_id:"00000000000000a1".into(),generation:"0000000000000009".into(),instance_id:7,document_id:"doc".into(),base_revision:"a".repeat(64)};let request=NativeOriginalMediaRequest{loan:loan.clone(),maximum:32,generation:9};let completed=Arc::new(std::sync::atomic::AtomicUsize::new(0));let client=crate::KernelClient{loan,completed:completed.clone(),cancel_blob:false};let program=crate::ProgramBridgeEntry{backend:crate::ProgramBridgeBackend::Wasm{client}};
   let source=Ok(Some((std::io::Cursor::new(b"abc".to_vec()),"x.png".to_owned(),"image/png",3)));
   let observe=move |owner:Option<NativeOriginalMediaEffectOwner>,effects:Vec<Effect>|{let store=store.clone();let state=state.clone();let pool=pool.clone();let cancel=cancel.clone();async move{let Some(effect)=effects.into_iter().next() else{return Ok(None)};let owner=owner.ok_or("missing owner")?;crate::folder_handler::handle(pool,store,state,owner,effect,cancel).await.map(Some)}};
   assert!(program.deliver_original_media(&request,source,observe,||true,|_,_|{}).await.unwrap());assert_eq!(completed.load(std::sync::atomic::Ordering::SeqCst),1);std::fs::remove_dir_all(folder).unwrap();
  });
 }
 #[test]
 fn stale_owner_never_reenters_and_cancel_can_close(){
  semio_framework_async::block_on(async {
   let folder=std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").unwrap()).join(format!("media-stale-{}",std::process::id()));std::fs::create_dir_all(&folder).unwrap();
   let store=Arc::new(semio_os_store_sync_native::FolderEventLogStorage::new(folder.clone()));let state=Arc::new(Mutex::new(None));let pool=semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch,1));let cancel=semio_framework_async::CancelToken::root_now();let alive=Arc::new(std::sync::atomic::AtomicBool::new(true));let current=alive.clone();
   let loan=OriginalMediaWireLoan{operation_id:"00000000000000a1".into(),generation:"0000000000000009".into(),instance_id:7,document_id:"doc".into(),base_revision:"a".repeat(64)};let request=NativeOriginalMediaRequest{loan:loan.clone(),maximum:32,generation:9};let completed=Arc::new(std::sync::atomic::AtomicUsize::new(0));let client=crate::KernelClient{loan,completed:completed.clone(),cancel_blob:true};let program=crate::ProgramBridgeEntry{backend:crate::ProgramBridgeBackend::Wasm{client}};
   let source=Ok(Some((std::io::Cursor::new(b"abc".to_vec()),"x.png".to_owned(),"image/png",3)));
   let observe=move |owner:Option<NativeOriginalMediaEffectOwner>,effects:Vec<Effect>|{let store=store.clone();let state=state.clone();let pool=pool.clone();let cancel=cancel.clone();let alive=alive.clone();async move{let Some(effect)=effects.into_iter().next() else{return Ok(None)};let owner=owner.ok_or("missing owner")?;let event=crate::folder_handler::handle(pool,store,state,owner,effect,cancel).await?;alive.store(false,std::sync::atomic::Ordering::SeqCst);Ok(Some(event))}};
   assert!(!program.deliver_original_media(&request,source,observe,||current.load(std::sync::atomic::Ordering::SeqCst),|_,_|{}).await.unwrap());assert_eq!(completed.load(std::sync::atomic::Ordering::SeqCst),0);std::fs::remove_dir_all(folder).unwrap();
  });
 }
}
