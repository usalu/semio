#[cfg(test)] mod shell_observer_law {
 use super::*;
 use crate::{native_blob_worker,semio_renderer_wgpu_host_base};
 use semio_framework::{MediaClass,MediaForm,MediaType,kernel::{Effect,Event,RequestId,RequestOutcome}};
 use std::sync::{Arc,Mutex};
 #[derive(Clone,PartialEq,Eq)]struct Identity{app_instance_id:u32,parent_document_id:Option<String>}
 #[derive(Clone)]struct Program{current:Arc<std::sync::atomic::AtomicBool>,reads:Arc<std::sync::atomic::AtomicUsize>,change_after_first:bool}
 impl Program{async fn read_app_document_identity(&self,instance:u32)->Result<Identity,String>{let n=self.reads.fetch_add(1,std::sync::atomic::Ordering::SeqCst);let name=if self.current.load(std::sync::atomic::Ordering::SeqCst)&&(!self.change_after_first||n==0){"doc"}else{"foreign"};Ok(Identity{app_instance_id:instance,parent_document_id:Some(name.to_owned())})}}
 #[test]
 fn actual_shell_observer_binds_document_and_returns_worker_receipt(){
  semio_framework_async::block_on(async {
   let folder=std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").unwrap()).join(format!("media-observer-{}",std::process::id()));std::fs::create_dir_all(&folder).unwrap();
   let store=Some(Arc::new(semio_os_store_sync_native::FolderEventLogStorage::new(folder.clone())));let publication=Arc::new(Mutex::new(None));let effect_cancel=semio_framework_async::CancelToken::root_now();let current=Arc::new(std::sync::atomic::AtomicBool::new(true));let effect_program=Program{current:current.clone(),reads:Arc::new(std::sync::atomic::AtomicUsize::new(0)),change_after_first:false};let(sender,_receiver)=tokio::sync::mpsc::channel::<(Option<NativeOriginalMediaEffectOwner>,Vec<Effect>,tokio::sync::oneshot::Sender<Result<Option<Event>,String>>)>(1);
   let observe=__OBSERVER__;
   let loan=OriginalMediaWireLoan{operation_id:"00000000000000a1".into(),generation:"0000000000000009".into(),instance_id:7,document_id:"doc".into(),base_revision:"a".repeat(64)};let owner=NativeOriginalMediaEffectOwner{loan,sequence:31};
   let mut page=Vec::new();page.extend_from_slice(b"SPB1");page.extend_from_slice(&0u32.to_be_bytes());page.extend_from_slice(&1u32.to_be_bytes());page.extend_from_slice(&3u64.to_be_bytes());page.extend_from_slice(&3u32.to_be_bytes());page.extend_from_slice(&[0;32]);page.extend_from_slice(b"abc");
   let effect=Effect::BlobWrite{req:RequestId(23),media_type:MediaType{class:MediaClass::Data,form:MediaForm::Value},bytes:page};match observe(Some(owner.clone()),vec![effect.clone()]).await.unwrap().unwrap(){Event::Completed{req,result:RequestOutcome::Ok(bytes)}=>{assert_eq!(req.0,23);assert!(String::from_utf8(bytes).unwrap().contains(env!("SCOPED_PAGE_ORACLE")))},_=>panic!("wrong native shell completion")};current.store(false,std::sync::atomic::Ordering::SeqCst);assert!(observe(Some(owner),vec![effect]).await.is_err());std::fs::remove_dir_all(folder).unwrap();
  });
 }
 #[test]
 fn actual_shell_observer_refuses_document_change_during_storage(){
  semio_framework_async::block_on(async {
   let folder=std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").unwrap()).join(format!("media-observer-change-{}",std::process::id()));std::fs::create_dir_all(&folder).unwrap();
   let store=Some(Arc::new(semio_os_store_sync_native::FolderEventLogStorage::new(folder.clone())));let publication=Arc::new(Mutex::new(None));let effect_cancel=semio_framework_async::CancelToken::root_now();let current=Arc::new(std::sync::atomic::AtomicBool::new(true));let effect_program=Program{current,reads:Arc::new(std::sync::atomic::AtomicUsize::new(0)),change_after_first:true};let(sender,_receiver)=tokio::sync::mpsc::channel::<(Option<NativeOriginalMediaEffectOwner>,Vec<Effect>,tokio::sync::oneshot::Sender<Result<Option<Event>,String>>)>(1);
   let observe=__OBSERVER__;
   let loan=OriginalMediaWireLoan{operation_id:"00000000000000a1".into(),generation:"0000000000000009".into(),instance_id:7,document_id:"doc".into(),base_revision:"a".repeat(64)};let owner=NativeOriginalMediaEffectOwner{loan,sequence:31};
   let mut page=Vec::new();page.extend_from_slice(b"SPB1");page.extend_from_slice(&0u32.to_be_bytes());page.extend_from_slice(&1u32.to_be_bytes());page.extend_from_slice(&3u64.to_be_bytes());page.extend_from_slice(&3u32.to_be_bytes());page.extend_from_slice(&[0;32]);page.extend_from_slice(b"abc");
   let effect=Effect::BlobWrite{req:RequestId(23),media_type:MediaType{class:MediaClass::Data,form:MediaForm::Value},bytes:page};assert!(observe(Some(owner),vec![effect]).await.is_err());std::fs::remove_dir_all(folder).unwrap();
  });
 }
}
