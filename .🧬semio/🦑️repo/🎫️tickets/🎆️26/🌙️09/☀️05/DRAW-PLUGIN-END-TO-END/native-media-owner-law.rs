#[cfg(test)]
mod laws {
 use super::*;
 use semio_framework::kernel::OriginalMediaWireAck;
 use std::{cell::RefCell,rc::Rc};
 #[test]
 fn complete_turn_retries_keep_exact_loan_and_sequence(){
  semio_framework_async::block_on(async {
   let law:serde_json::Value=serde_json::from_str(include_str!(env!("NATIVE_MEDIA_OWNER_LAW"))).unwrap();
   let loan=OriginalMediaWireLoan{operation_id:"00000000000000a1".into(),generation:"0000000000000009".into(),instance_id:7,document_id:"doc".into(),base_revision:"a".repeat(64)};
   let request=NativeOriginalMediaRequest{loan:loan.clone(),maximum:32,generation:9};let transfer=NativeOriginalMediaTransfer{request:&request,sequence:31,extent:3};
   let seen=Rc::new(RefCell::new(Vec::new()));let events=seen.clone();let loan2=loan.clone();let mut turn=0;
   let mut cross=move |event,owner:Option<NativeOriginalMediaEffectOwner>,_closing|{turn+=1;let observed=events.clone();let loan=loan2.clone();let count=turn;async move{observed.borrow_mut().push((matches!(event,Event::Wake),owner));if count==1{Ok(CommandIngressStatus::OriginalMediaAck(OriginalMediaWireAck{loan,owner:31,seq:31,kind:ORIGINAL_MEDIA_COMMAND_KIND,extent:3,phase:Phase::Complete,page_index:None,result:Receipt::Pending}))}else{Ok(CommandIngressStatus::OriginalMediaAck(OriginalMediaWireAck{loan,owner:31,seq:31,kind:ORIGINAL_MEDIA_COMMAND_KIND,extent:3,phase:Phase::Complete,page_index:None,result:Receipt::Accepted}))}}};
   transfer.cross(Crossing::Complete,&mut cross,&||true).await.unwrap();let rows=seen.borrow();assert_eq!(rows.len(),2);assert!(!rows[0].0&&rows[1].0);for(_,owner)in rows.iter(){let owner=owner.as_ref().unwrap();assert_eq!(owner.loan(),&loan);assert_eq!(owner.sequence(),law["sequence"].as_u64().unwrap());assert_eq!(owner.loan().operation_id,law["operation"].as_str().unwrap());assert_eq!(owner.loan().generation,law["generation"].as_str().unwrap());assert_eq!(u64::from(owner.loan().instance_id),law["instance"].as_u64().unwrap())}
  });
 }
 #[test]
 fn begin_has_no_completion_owner_and_stale_owner_never_crosses(){
  semio_framework_async::block_on(async {
   let loan=OriginalMediaWireLoan{operation_id:"00000000000000a1".into(),generation:"0000000000000009".into(),instance_id:7,document_id:"doc".into(),base_revision:"a".repeat(64)};
   let request=NativeOriginalMediaRequest{loan:loan.clone(),maximum:32,generation:9};let transfer=NativeOriginalMediaTransfer{request:&request,sequence:31,extent:3};let seen=Rc::new(RefCell::new(0));let calls=seen.clone();
   let mut cross=move |_,owner:Option<NativeOriginalMediaEffectOwner>,_closing|{assert!(owner.is_none());*calls.borrow_mut()+=1;let loan=loan.clone();async move{Ok(CommandIngressStatus::OriginalMediaAck(OriginalMediaWireAck{loan,owner:31,seq:31,kind:ORIGINAL_MEDIA_COMMAND_KIND,extent:3,phase:Phase::Begin,page_index:None,result:Receipt::Accepted}))}};
   transfer.cross(Crossing::Begin("x.png","image/png"),&mut cross,&||true).await.unwrap();assert_eq!(*seen.borrow(),1);assert!(transfer.cross(Crossing::Complete,&mut cross,&||false).await.is_err());assert_eq!(*seen.borrow(),1);
  });
 }
 #[test]
 fn completion_must_match_exact_scoped_blob_request(){
  use semio_framework::{MediaClass,MediaForm,MediaType,kernel::{Effect,Event,RequestId,RequestOutcome}};
  let loan=OriginalMediaWireLoan{operation_id:"00000000000000a1".into(),generation:"0000000000000009".into(),instance_id:7,document_id:"doc".into(),base_revision:"a".repeat(64)};
  let owner=NativeOriginalMediaEffectOwner{loan,sequence:31};let media=MediaType{class:MediaClass::Data,form:MediaForm::Value};
  let write=||Effect::BlobWrite{req:RequestId(23),media_type:media,bytes:vec![0;56]};
  assert!(blob_write_request(None,&[write()]).is_err());assert!(blob_write_request(Some(&owner),&[write(),write()]).is_err());
  let expected=blob_write_request(Some(&owner),&[write()]).unwrap();let reply=|id,size|Event::Completed{req:RequestId(id),result:RequestOutcome::Ok(vec![0;size])};
  assert!(validate_blob_completion(expected,&reply(23,128)).is_ok());assert!(validate_blob_completion(expected,&reply(24,1)).is_err());assert!(validate_blob_completion(expected,&reply(23,129)).is_err());assert!(validate_blob_completion(None,&reply(23,1)).is_err());
  let mut cancelled=vec![write()];discard_cancelled_blob_effects(&mut cancelled).unwrap();assert!(cancelled.is_empty());let mut too_many=vec![write(),write()];assert!(discard_cancelled_blob_effects(&mut too_many).is_err());assert_eq!(too_many.len(),2);
 }
 #[test]
 fn cancellation_retries_keep_closing_authority(){
  semio_framework_async::block_on(async {
   let loan=OriginalMediaWireLoan{operation_id:"00000000000000a1".into(),generation:"0000000000000009".into(),instance_id:7,document_id:"doc".into(),base_revision:"a".repeat(64)};
   let request=NativeOriginalMediaRequest{loan:loan.clone(),maximum:32,generation:9};let transfer=NativeOriginalMediaTransfer{request:&request,sequence:31,extent:3};let mut turns=0;
   let mut cross=move |_,owner:Option<NativeOriginalMediaEffectOwner>,closing|{assert!(closing&&owner.is_none());turns+=1;let loan=loan.clone();let result=if turns==1{Receipt::Pending}else{Receipt::Accepted};async move{Ok(CommandIngressStatus::OriginalMediaAck(OriginalMediaWireAck{loan,owner:31,seq:31,kind:ORIGINAL_MEDIA_COMMAND_KIND,extent:3,phase:Phase::Cancel,page_index:None,result}))}};
   transfer.cross(Crossing::Cancel,&mut cross,&||true).await.unwrap();
  });
 }
}
