use semio_os_store_sync_native::FolderEventLogStorage;
use scope::{NativePagePublication,NativePageRead,OriginalPageScope};

fn page(index:u32,count:u32,size:u64,next:[u8;32],body:&[u8])->Vec<u8>{
 let mut page=Vec::new();page.extend_from_slice(b"SPB1");page.extend_from_slice(&index.to_be_bytes());page.extend_from_slice(&count.to_be_bytes());page.extend_from_slice(&size.to_be_bytes());page.extend_from_slice(&(body.len() as u32).to_be_bytes());page.extend_from_slice(&next);page.extend_from_slice(body);page
}

#[test]
fn original_scope_gates_folder_receipts_and_successors(){
 semio_framework_async::block_on(async {
  let folder=std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").unwrap()).join(format!("scope-page-{}",std::process::id()));std::fs::create_dir_all(&folder).unwrap();
  let store=FolderEventLogStorage::new(folder.clone());let scope=OriginalPageScope{actor:17,activation:3,instance:8,operation:7311,generation:9};let mut wrong=scope;wrong.operation+=1;
  let mut writer=NativePagePublication::new(scope,3).unwrap();let data=page(0,1,3,[0;32],b"abc");
  assert!(writer.put(&wrong,&data,&store,&|s|*s==scope,&||false).await.is_err());assert!(writer.put(&scope,&data,&store,&|_|true,&||true).await.is_err());assert!(!writer.complete());
  let checks=std::cell::Cell::new(0);assert!(writer.put(&scope,&data,&store,&|_|{let n=checks.get()+1;checks.set(n);n<3},&||false).await.is_err());assert!(!writer.complete());
  let(index,hash)=writer.put(&scope,&data,&store,&|s|*s==scope,&||false).await.unwrap();assert_eq!(index,0);assert_eq!(hash,env!("SCOPED_PAGE_ORACLE"));assert!(writer.complete());
  assert_eq!(writer.put(&scope,&data,&store,&|s|*s==scope,&||false).await.unwrap(),(0,hash.clone()));
  let mut reader=NativePageRead::new(scope,3,1,hash.clone()).unwrap();assert!(reader.read(&wrong,&hash,&store,&|s|*s==scope,&||false).is_err());assert!(reader.read(&scope,&"0".repeat(64),&store,&|s|*s==scope,&||false).is_err());assert_eq!(reader.read(&scope,&hash,&store,&|s|*s==scope,&||false).unwrap(),data);assert!(reader.complete());
  let mut handler=NativePagePublication::from_first_page(scope,&data).unwrap();let effect=semio_framework::kernel::Effect::BlobWrite{req:semio_framework::kernel::RequestId(17),media_type:semio_framework::MediaType{class:semio_framework::MediaClass::Data,form:semio_framework::MediaForm::Value},bytes:data.clone()};let answer=handler.handle(&scope,effect,&store,&|s|*s==scope,&||false).await.unwrap();match answer{semio_framework::kernel::Event::Completed{req,result:semio_framework::kernel::RequestOutcome::Ok(bytes)}=>{assert_eq!(req.0,17);assert_eq!(String::from_utf8(bytes).unwrap(),format!("{{\"index\":0,\"hash\":\"{hash}\"}}"))},_=>panic!("wrong scoped completion")}
  let mut handler=NativePageRead::new(scope,3,1,hash.clone()).unwrap();let effect=semio_framework::kernel::Effect::BlobLoad{req:semio_framework::kernel::RequestId(18),hash:hash.clone()};match handler.handle(&scope,effect,&store,&|s|*s==scope,&||false).unwrap(){semio_framework::kernel::Event::Completed{req,result:semio_framework::kernel::RequestOutcome::Ok(bytes)}=>{assert_eq!(req.0,18);assert_eq!(bytes,data)},_=>panic!("wrong scoped read completion")}
  let mut source=store.open_blob_page_source(&hash,&||false).unwrap().unwrap();let mut result=vec![0;data.len()];let mut offset=0;while offset<result.len(){offset+=source.read_next(&mut result[offset..],&||false).unwrap()}assert_eq!(result,data);
  let mut chain=NativePagePublication::new(scope,65481).unwrap();let tail=page(1,2,65481,[0;32],b"z");let(_,tail_hash)=chain.put(&scope,&tail,&store,&|s|*s==scope,&||false).await.unwrap();let mut next=[0;32];for(i,pair)in tail_hash.as_bytes().chunks_exact(2).enumerate(){next[i]=u8::from_str_radix(std::str::from_utf8(pair).unwrap(),16).unwrap()}
  let bad=page(0,2,65481,[0;32],&vec![7;65480]);assert!(chain.put(&scope,&bad,&store,&|s|*s==scope,&||false).await.is_err());let good=page(0,2,65481,next,&vec![7;65480]);chain.put(&scope,&good,&store,&|s|*s==scope,&||false).await.unwrap();assert!(chain.complete());drop(source);std::fs::remove_dir_all(folder).unwrap();
 });
}

#[test]
fn bounded_io_worker_returns_exact_completion(){
 let folder=std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").unwrap()).join(format!("scope-worker-{}",std::process::id()));std::fs::create_dir_all(&folder).unwrap();
 let store=std::sync::Arc::new(FolderEventLogStorage::new(folder.clone()));let state=std::sync::Arc::new(std::sync::Mutex::new(None));let scope=OriginalPageScope{actor:17,activation:3,instance:8,operation:7311,generation:9};
 let pool=semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch,1));let(sender,receiver)=std::sync::mpsc::sync_channel(1);
 let effect=semio_framework::kernel::Effect::BlobWrite{req:semio_framework::kernel::RequestId(44),media_type:semio_framework::MediaType{class:semio_framework::MediaClass::Data,form:semio_framework::MediaForm::Value},bytes:page(0,1,3,[0;32],b"abc")};
 assert!(scope::submit_page_write(&pool,store,state,scope,effect,std::sync::Arc::new(move|offered|*offered==scope),std::sync::Arc::new(||false),move|result|{sender.send(result).unwrap()}).is_ok());
 match receiver.recv_timeout(std::time::Duration::from_secs(5)).unwrap().unwrap(){semio_framework::kernel::Event::Completed{req,..}=>assert_eq!(req.0,44),_=>panic!("wrong worker completion")};drop(pool);std::fs::remove_dir_all(folder).unwrap();
}

#[test]
fn asynchronous_folder_handler_returns_correlated_receipt(){
 semio_framework_async::block_on(async {
  let folder=std::path::PathBuf::from(std::env::var("SEMIO_TEST_ARTIFACT_DIR").unwrap()).join(format!("scope-handler-{}",std::process::id()));std::fs::create_dir_all(&folder).unwrap();
  let store=std::sync::Arc::new(FolderEventLogStorage::new(folder.clone()));let state=std::sync::Arc::new(std::sync::Mutex::new(None));let scope=OriginalPageScope{actor:17,activation:3,instance:8,operation:7311,generation:9};
  let pool=semio_framework_async::WorkerPool::new(semio_framework_async::WorkerPoolConfig::new(semio_framework_async::ProcessKind::HeadlessBatch,1));let effect=semio_framework::kernel::Effect::BlobWrite{req:semio_framework::kernel::RequestId(45),media_type:semio_framework::MediaType{class:semio_framework::MediaClass::Data,form:semio_framework::MediaForm::Value},bytes:page(0,1,3,[0;32],b"abc")};
  let cancelled=semio_framework_async::CancelToken::root_now();cancelled.cancel_now();assert!(folder_handler::handle(pool.clone(),store.clone(),state.clone(),scope,effect.clone(),cancelled).await.is_err());assert!(state.lock().unwrap().is_none());
  let answer=folder_handler::handle(pool.clone(),store.clone(),state,scope,effect,semio_framework_async::CancelToken::root_now()).await.unwrap();match answer{semio_framework::kernel::Event::Completed{req,..}=>assert_eq!(req.0,45),_=>panic!("wrong asynchronous completion")};
  let hash=env!("SCOPED_PAGE_ORACLE").to_owned();let reader=std::sync::Arc::new(std::sync::Mutex::new(NativePageRead::new(scope,3,1,hash.clone()).unwrap()));let(send,receive)=std::sync::mpsc::sync_channel(1);let effect=semio_framework::kernel::Effect::BlobLoad{req:semio_framework::kernel::RequestId(46),hash};
  assert!(scope::submit_page_read(&pool,store,reader,scope,effect,std::sync::Arc::new(move|offered|*offered==scope),std::sync::Arc::new(||false),move|result|{send.send(result).unwrap()}).is_ok());match receive.recv_timeout(std::time::Duration::from_secs(5)).unwrap().unwrap(){semio_framework::kernel::Event::Completed{req,result:semio_framework::kernel::RequestOutcome::Ok(bytes)}=>{assert_eq!(req.0,46);assert_eq!(&bytes[56..],b"abc")},_=>panic!("wrong native read completion")};drop(pool);std::fs::remove_dir_all(folder).unwrap();
 });
}

#[test]
fn unbound_native_document_uses_existing_local_documents_store(){
 semio_framework_async::block_on(async {
  let base=std::path::PathBuf::from(std::env::var_os("S_DATA_DIR").unwrap());let folder=native_local_documents().unwrap();assert_eq!(folder,base.join("documents"));
  let store=FolderEventLogStorage::new(folder);let scope=OriginalPageScope{actor:17,activation:3,instance:8,operation:7311,generation:9};let mut writer=NativePagePublication::new(scope,3).unwrap();let bytes=page(0,1,3,[0;32],b"abc");let(_,hash)=writer.put(&scope,&bytes,&store,&|s|*s==scope,&||false).await.unwrap();assert_eq!(hash,env!("SCOPED_PAGE_ORACLE"));assert!(store.open_blob_page_source(&hash,&||false).unwrap().is_some());std::fs::remove_dir_all(base).unwrap();
 });
}
