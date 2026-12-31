//! 🧪️ Original snapshots are checked incrementally against the shipped import predicate.
use super::*;
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::artifact_app_laws::OriginalWorkFixture;
use semio_s_artifact_stdio_gltf_model::standards::v2_0::subsets::any::{
 io::export::is_absent_required_meshopt_fallback,
 schema::{snapshot::{GltfBuffer,GltfDocument,GltfSourceForm},snapshot_root::STDIO_GLTF_DOCUMENT_SCHEMA},
};
fn snapshot(case:&serde_json::Value)->GltfSnapshot{
 let mut document=GltfDocument::default();document.extensions_required=case["required"].as_array().unwrap().iter().map(|x|x.as_str().unwrap().to_owned()).collect();
 document.buffers=case["buffers"].as_array().unwrap().iter().map(|row|{
  let extensions=row["pairs"].as_array().map(|pairs|GltfJson::Object(pairs.iter().map(|pair|{
   let key=pair[0].as_str().unwrap().to_owned();let value=match pair[1].as_array(){Some(fields)=>GltfJson::Object(fields.iter().map(|field|{let value=field[1].as_bool().map(GltfJson::Bool).unwrap_or(GltfJson::Null);(field[0].as_str().unwrap().to_owned(),value)}).collect()),None=>GltfJson::Null};(key,value)
  }).collect()));
  GltfBuffer{byte_length:row["length"].as_u64().unwrap() as usize,uri:row["uri"].as_str().map(str::to_owned),name:None,extensions,extras:None}
 }).collect();
 GltfSnapshot{schema:STDIO_GLTF_DOCUMENT_SCHEMA.into(),document,buffers:case["rows"].as_array().unwrap().iter().map(|n|vec![0;n.as_u64().unwrap() as usize]).collect(),source_form:GltfSourceForm::Json, omitted_opaque_glb_chunks: false }
}
fn oracle(snapshot:&GltfSnapshot)->Option<MissingBuffer>{snapshot.document.buffers.iter().enumerate().find_map(|(i,b)|{
 (snapshot.buffers.get(i).is_none_or(|bytes|bytes.len()<b.byte_length)&&!is_absent_required_meshopt_fallback(snapshot,i)).then_some(MissingBuffer{ordinal:i,external:b.uri.is_some()})
})}
#[test]
fn exact_bounded_rows_match_shipped_placeholder_policy_and_cancel(){
 let law:serde_json::Value=serde_json::from_str(include_str!("snapshot-complete.json")).unwrap();
 for case in law["cases"].as_array().unwrap(){for cut in [Some(0),Some(1),Some(7),None]{
  let original=snapshot(case);let expected=oracle(&original);let mut caller=OriginalWorkFixture::new();let grant=OriginalWorkFixture::stock();let mut check=SnapshotComplete::default();let mut result=CompleteStep::Pending;
  for turn in 0..100_000{if cut==Some(turn)||result!=CompleteStep::Pending{break}caller.work_turn(RetainedCloneGrant::default(),4096,|cx|{assert_eq!(check.advance(&original,cx)?,CompleteStep::Pending);Ok(())}).unwrap();result=caller.work_turn(grant,4096,|cx|check.advance(&original,cx)).unwrap();assert!(turn<99_999)}
  if cut.is_none(){match expected{None=>assert_eq!(result,CompleteStep::Ready),Some(missing)=>assert_eq!(result,CompleteStep::Missing(missing))};let encoded=case["result"].as_str().unwrap();match result{CompleteStep::Ready=>assert_eq!(encoded,"ready"),CompleteStep::Missing(m)=>{assert_eq!(m.ordinal,case["ordinal"].as_u64().unwrap() as usize);assert_eq!(encoded,if m.external{"external"}else{"binary"})},_=>panic!("incomplete check")}}
  else{caller.cancel().cancel_now();caller.turn(grant,|cx|{assert!(!check.accepted(&original,cx));Ok(())}).unwrap()}
  for _ in 0..10_000{if check.empty(){break}caller.turn(grant,|cx|{check.close(cx)?;Ok(())}).unwrap()}assert!(check.empty());
  if cut.is_none()&&expected.is_none(){let other=snapshot(case);caller.work_turn(grant,4096,|cx|{assert!(check.accepted(&original,cx));assert!(!check.accepted(&other,cx));Ok(())}).unwrap();caller.retire_owned(other,grant);}
  caller.retire_owned(original,grant);caller.finish();
 }}
}
