//! 🧪️ Actual Store authority qualifies the exact original link and rejects stale roots.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{RetainedCloneGrant, retirement::controlled::ControlledRetirement};
use semio_os_kernel as store;
use std::sync::Arc;
use semio_s_artifact_layout_layout_export_sources::asset_source::{PackageAssetProvider, PackageAssetRead, PackageAssetRequest, coordinator::{AssetSourceIdentity, PackageAssetCoordinator, RetainedPackageAssetProvider}};

struct Provider;
impl PackageAssetProvider for Provider {
 type Bytes=Vec<u8>;
 fn read<'a>(&'a self,_:&PackageAssetRequest<'_>,_:&mut semio_framework_job::StepContext<'_>)->Result<PackageAssetRead<'a,Vec<u8>>,semio_framework_job::OriginalTurnFailure>{Ok(PackageAssetRead::Pending)}
}
impl RetainedPackageAssetProvider for Provider {
 fn retained_provider_identity(&self)->u64{42}
 fn borrow_retained<'a>(&'a self,_:&PackageAssetRequest<'_>,_:AssetSourceIdentity)->Result<semio_framework_value::retained_clone::RetainedCloneRef<'a,Vec<u8>>,ValueError>{Err(ValueError::invariant("fixture has no admitted asset"))}
}

fn stock()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:1<<20,maximum_copy_bytes:1<<26,maximum_capacity_bytes:1<<26,maximum_release_bytes:1<<26,maximum_depth:128}}
fn grant()->RetainedCloneGrant{RetainedCloneGrant{maximum_items:32,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:64}}

#[test]
fn store_authority_controls_link_qualification() {
 let law:serde_json::Value=serde_json::from_str(include_str!("asset-source.json")).unwrap();
 let registry=store::SnapshotReadRegistryHandle::new();
 let generation=law["generation"].as_u64().unwrap();let revision=[law["revisionByte"].as_u64().unwrap() as u8;32];assert!(registry.publish_authority(generation,revision));
 let mut snapshot=semio_s_artifact_layout_layout_model::snapshot::empty_layout_snapshot();
 snapshot.links.push(ImageLink{id:"original".into(),path:"image.png".into(),hash:format!("blake3:{}","a".repeat(64)),width:1,height:1,dpi:72,color_profile:None,state:Some("ready".into()),proxy_data_url:None,artifact_kind:String::new(),artifact_ref:String::new()});
 let root=Arc::new(snapshot);let lease=registry.try_issue(Arc::clone(&root)).unwrap_or_else(|_|panic!("actual Store lease"));
 let mut staging=store::os_store::snapshot_read::SnapshotReadSourceStaging::default();staging.begin(store::os_store::snapshot_read::SnapshotRead::new_captured(Arc::clone(&root),lease,generation,revision)).unwrap_or_else(|_|panic!("actual Store admission"));
 let mut caller=OriginalJobFixtureCaller::admit(OperationId(904),Generation(1),stock(),semio_framework_job::default_now_us,u64::MAX,1<<20);caller.retain_dispatch().unwrap();
 let mut parent=None;for _ in 0..10000{if staging.terminal_is_empty(){break}caller.turn(grant(),|cx|{let g=cx.retained_grant();if let Some((step,work))=cx.with_original_source_effect(g,|_,effect|staging.step(&mut parent,effect))?{cx.consume_work(work);let step=step.result?;cx.consume_retained(step.progress())?;}Ok(())}).unwrap();}
 assert!(staging.terminal_is_empty());let parent=parent.expect("actual Store source");let foreign=semio_s_artifact_layout_layout_model::snapshot::empty_layout_snapshot();
 for row in law["cases"].as_array().unwrap(){
  let operation=AppOperationContext{app_instance_id:4,parent_document_id:"original-layout".into(),operation_id:904,generation:row["generation"].as_u64().unwrap(),canonical_base_revision:[row["revisionByte"].as_u64().unwrap() as u8;32],retained:grant(),authoring_seed:"fixture".into()};
  let snapshot=if row["sameSnapshot"].as_bool().unwrap(){root.as_ref()}else{&foreign};let index=row["index"].as_u64().unwrap() as usize;
  let accepted=caller.turn(grant(),|cx|cx.with_original_work_loan(1,u64::MAX,|cx|{let g=cx.retained_grant();let Some((result,work))=cx.with_original_source_effect(g,|_,effect|{assert!(effect.performed(1).unwrap());original_link(&parent,snapshot,&operation,index).map(|link|link.is_some())})?else{return Ok(false)};cx.consume_work(work);Ok(result?)}));
  assert_eq!(accepted.is_ok(),row["accepted"].as_bool().unwrap(),"{}: {:?}",row["name"],accepted.as_ref().err());
  if row["name"]=="original"{assert!(accepted.unwrap())}else if row["name"]=="past-end"{assert!(!accepted.unwrap())}
 }
 let operation=AppOperationContext{app_instance_id:4,parent_document_id:"original-layout".into(),operation_id:904,generation,canonical_base_revision:revision,retained:grant(),authoring_seed:"fixture".into()};
 let picker = picker_original(&parent, &root, &operation, 0).unwrap();
 assert_eq!(picker.link, law["pickerLink"].as_str().unwrap());
 assert_eq!(picker.hash, [law["pickerHashByte"].as_u64().unwrap() as u8; 32]);
 assert!(picker_original(&parent, &root, &operation, 1).is_err());
 let mut foreign_operation=operation.clone();foreign_operation.generation+=1;
 assert!(picker_original(&parent, &root, &foreign_operation, 0).is_err());
 let provider=Provider;let mut coordinator=PackageAssetCoordinator::<1>::new(parent.try_borrow().unwrap(),&provider,revision,OperationId(904),Generation(1)).unwrap();
 let turn=coordinator.with_authority(&parent,&provider,&operation).unwrap();assert!(turn.validate_current().is_ok());
 assert!(registry.publish_authority(generation+1,revision));
 assert_eq!(turn.validate_current().is_ok(),law["afterPublication"].as_bool().unwrap());drop(turn);
 assert!(coordinator.with_authority(&parent,&provider,&operation).is_err());
 assert!(original_link(&parent,&root,&operation,0).is_err());
 for _ in 0..10000{if coordinator.terminal_is_empty(){break}caller.turn(grant(),|cx|cx.with_original_retirement(|cx|coordinator.close(cx))).unwrap();}assert!(coordinator.terminal_is_empty());
 drop(root);let mut slot=Some(store::os_store::snapshot_read::SnapshotReadRegistryAliasRetirement::new(registry));for _ in 0..10000{if slot.is_none(){break}caller.turn(grant(),|cx|{let demand=store::os_store::snapshot_read::snapshot_registry_alias_demands(&slot)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|store::os_store::snapshot_read::snapshot_registry_alias_close_step(&mut slot,effect))?;Ok(())}).unwrap();}assert!(slot.is_none());
 let mut close=ControlledRetirement::retain(parent);for _ in 0..10000{if close.terminal_is_empty(){break}caller.turn(grant(),|cx|{let demand=close.next_demand(cx.retained_grant().maximum_copy_bytes)?;semio_framework_job::close_original_effect_step(cx,demand,|effect|close.step(effect.grant().maximum_copy_bytes,effect))?;Ok(())}).unwrap();}assert!(close.terminal_is_empty());caller.retire(grant());
}

#[test]
fn ready_picker_original_requires_an_exact_binary_address() {
 let rows: Vec<serde_json::Value> = serde_json::from_str(include_str!("picker-source-cases.json")).unwrap();
 for row in rows {
  let mut link=ImageLink{id:"original".into(),path:"image.png".into(),hash:format!("blake3:{}","a".repeat(64)),width:1,height:1,dpi:72,color_profile:None,state:Some("ready".into()),proxy_data_url:None,artifact_kind:String::new(),artifact_ref:String::new()};
  match row["change"].as_str().unwrap() {
   "none"=>{},
   "missingPrefix"=>link.hash="a".repeat(64),
   "uppercase"=>link.hash=format!("blake3:{}","A".repeat(64)),
   "shortHash"=>link.hash=format!("blake3:{}","a".repeat(63)),
   "invalidHex"=>link.hash=format!("blake3:{}g","a".repeat(63)),
   "missingId"=>link.id.clear(),
   "tooLongId"=>link.id="a".repeat(257),
   "missing"=>link.state=Some("missing".into()),
   "proxy"=>link.proxy_data_url=Some("data:image/png;base64,AA==".into()),
   "foreignKind"=>link.artifact_kind="foreign".into(),
   "foreignRef"=>link.artifact_ref="foreign".into(),
   _=>panic!("unknown picker case"),
  }
  let result=qualify_picker_link(&link);
  assert_eq!(result.is_ok(),row["accepted"].as_bool().unwrap(),"{row}");
  if let Ok(picker)=result{assert_eq!(picker.link,"original");assert_eq!(picker.hash,[0xaa;32]);}
 }
}
