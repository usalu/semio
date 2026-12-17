//! 🧪️ The borrowed scene record projects a URI without copying it into the original value.
use super::*;

struct FixtureText(String);
impl Utf8Text for FixtureText{
 fn text_bytes(&self)->usize{self.0.len()}
 fn text_chunk_count(&self)->usize{usize::from(!self.0.is_empty())}
 fn text_chunk(&self,index:usize)->Option<&str>{(index==0&&!self.0.is_empty()).then_some(self.0.as_str())}
}

#[test]
fn image_record_projection_matches_independent_json_for_small_grants(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("🔣️.json")).unwrap();
 let image=&fixture["record"]["image"];
 let record=DslValue::object([
  ("id".into(),DslValue::String(fixture["record"]["id"].as_str().unwrap().into())),
  ("image".into(),DslValue::object([
   ("assetId".into(),DslValue::String(image["assetId"].as_str().unwrap().into())),
   ("width".into(),DslValue::float(image["width"].as_f64().unwrap())),
   ("height".into(),DslValue::float(image["height"].as_f64().unwrap())),
  ])),
  ("opacity".into(),DslValue::float(1.0)),
  ("visible".into(),DslValue::Bool(true)),
 ]);
 let DslValue::Object(fields)=&record else{panic!("record")};
 let image_at=fields.iter().position(|(key,_)|key=="image").unwrap();
 let DslValue::Object(image_fields)=&fields[image_at].1 else{panic!("image")};
 let asset_at=image_fields.iter().position(|(key,_)|key=="assetId").unwrap();
 let uri=FixtureText("data:image/png;base64,AA==".into());
 let source=ImageSource{record:&record,uri:&uri,image:image_at,asset_id:asset_at};
 let mut expected=fixture["record"].clone();
 let image=expected["image"].as_object_mut().unwrap();
 image.remove("assetId");image.insert("src".into(),serde_json::Value::String(uri.0.clone()));
 for quantum in fixture["quantums"].as_array().unwrap(){
  let mut writer=JsonBorrowedWriteCursor::new();let mut accepted=|_|true;
  let mut control=NativeEncodeControl::new_retained(&mut accepted);let mut output=None;
  for _ in 0..100000{
   let demand=writer.normal_step_demands(&source).unwrap();
   let grant=RetainedCloneGrant{maximum_items:1,maximum_copy_bytes:demand.copy_bytes.max(4096),maximum_capacity_bytes:demand.capacity_bytes,maximum_release_bytes:demand.release_bytes,maximum_depth:demand.depth};
   if let Some(value)=writer.step(&source,quantum.as_u64().unwrap() as usize,&mut control,grant).unwrap(){output=Some(value);break}
  }
  let output=output.expect("complete image record");let parsed:serde_json::Value=serde_json::from_str(&output).unwrap();
  assert_eq!(parsed,expected);assert!(matches!(&record,DslValue::Object(_)));
 }
}
