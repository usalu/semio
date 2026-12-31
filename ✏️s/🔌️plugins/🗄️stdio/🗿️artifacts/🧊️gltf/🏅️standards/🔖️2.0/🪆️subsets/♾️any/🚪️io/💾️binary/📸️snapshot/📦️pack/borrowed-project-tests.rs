//! 🧪️ Borrowed snapshot and resolved buffers follow the portable Pack field contract.
use super::*;
use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfJson,GltfSourceForm};
use FieldProjectionView as V;

#[test]fn snapshot_projects_original_headers_and_buffer_elements_without_mirrors(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("borrowed-project.json")).unwrap();
 let mut snapshot=GltfSnapshot::default();
 snapshot.schema=fixture["schema"].as_str().unwrap().into();
 snapshot.buffers=fixture["buffers"].as_array().unwrap().iter().map(|row|row.as_array().unwrap().iter().map(|byte|u8::try_from(byte.as_u64().unwrap()).unwrap()).collect()).collect();
 snapshot.omitted_opaque_glb_chunks=fixture["omittedOpaqueGlbChunks"].as_bool().unwrap();
 snapshot.source_form=match fixture["sourceForm"].as_str().unwrap(){"glb"=>GltfSourceForm::Glb,"json"=>GltfSourceForm::Json,_=>panic!("fixture source form")};
 let source=SnapshotSource(&snapshot);
 assert_eq!(source.projection_identity(),&snapshot as *const GltfSnapshot as usize);
 let V::Record(fields)=source.projection_view(&[]).unwrap() else{panic!("snapshot record")};assert_eq!(fields,&[0,1,2,3,4]);
 assert_eq!(SnapshotSource::record_spec().fields.iter().map(|field|field.id).collect::<Vec<_>>(),vec![0,1,2,3,4]);
 let V::Text(schema)=source.projection_view(&[0]).unwrap() else{panic!("schema text")};assert_eq!(schema,fixture["schema"].as_str().unwrap());assert_eq!(schema.as_ptr(),snapshot.schema.as_ptr());
 let V::Text(version)=source.projection_view(&[1,0,0]).unwrap() else{panic!("asset version")};assert_eq!(version,fixture["assetVersion"].as_str().unwrap());assert_eq!(version.as_ptr(),snapshot.document.asset.version.as_ptr());
 assert!(matches!(source.projection_view(&[2]).unwrap(),V::List(count) if count==snapshot.buffers.len()));
 for(index,buffer)in snapshot.buffers.iter().enumerate(){
  assert!(matches!(source.projection_view(&[2,index]).unwrap(),V::Record(&[0])));
  let V::Bytes(bytes)=source.projection_view(&[2,index,0]).unwrap() else{panic!("buffer octets")};assert_eq!(bytes,buffer.as_slice());assert_eq!(bytes.as_ptr(),buffer.as_ptr());
  assert!(source.projection_view(&[2,index,0,0]).is_err());
 }
 assert!(matches!(source.projection_view(&[3]).unwrap(),V::Enum(1)));
 assert!(source.projection_view(&[2,snapshot.buffers.len()]).is_err());
 assert!(source.projection_view(&[2,0,1]).is_err());
 assert!(source.projection_view(&[0,0]).is_err());
 drop(source);snapshot.document.asset.extras=Some(GltfJson::Object(vec![("key".into(),GltfJson::Null)]));
 assert!(SnapshotSource(&snapshot).projection_view(&[1,0,5]).is_err());
}

pub(super) fn materialize_for_test(source:&impl FieldProjectionSource,path:&mut Vec<usize>)->semio_framework_dsl_record::FieldValue{
 use semio_framework_dsl_record::{FieldValue as F,RecordValue};
 match source.projection_view(path).unwrap(){
  V::Absent=>F::Absent,V::Bytes(value)=>F::Bytes64(semio_framework_dsl_record::RecordBytes::try_from_slice(value).unwrap()),V::Bool(value)=>F::Bool(value),V::Int(value)=>F::Int(value),V::UInt(value)=>F::UInt(value),V::Float(value)=>F::Float(value),V::Enum(value)=>F::Enum(value),V::Text(value)=>F::Text(value.to_owned()),
  V::List(count)=>F::List((0..count).map(|index|{path.push(index);let value=materialize_for_test(source,path);path.pop();value}).collect()),
  V::Tuple(count)=>F::Tuple((0..count).map(|index|{path.push(index);let value=materialize_for_test(source,path);path.pop();value}).collect()),
  V::Record(fields)=>F::Record(RecordValue{fields:fields.iter().enumerate().map(|(index,id)|{path.push(index);let value=materialize_for_test(source,path);path.pop();(*id,value)}).collect()}),
  _=>panic!("fixture contains a non-record Pack carrier"),
 }
}

#[test]fn mesh_and_morph_carriers_borrow_ordered_original_entries(){
 use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfMesh,GltfMorphTarget,GltfPrimitive};
 use crate::standards::v2_0::subsets::any::io::binary::snapshot::owned_pack::{Primitive,Target};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("borrowed-mesh.json")).unwrap();
 let entries=|rows:&serde_json::Value|rows.as_array().unwrap().iter().map(|row|(row[0].as_str().unwrap().to_owned(),usize::try_from(row[1].as_u64().unwrap()).unwrap())).collect::<Vec<_>>();
 let mut snapshot=GltfSnapshot::default();
 let primitive=GltfPrimitive{attributes:entries(&fixture["attributes"]),indices:Some(fixture["indices"].as_u64().unwrap() as usize),material:Some(fixture["material"].as_u64().unwrap() as usize),mode:Some(fixture["mode"].as_u64().unwrap()),targets:fixture["targets"].as_array().unwrap().iter().map(|row|GltfMorphTarget(entries(row))).collect(),..Default::default()};
 snapshot.document.meshes.push(GltfMesh{primitives:vec![primitive],..Default::default()});
 let source=SnapshotSource(&snapshot);let primitive=&snapshot.document.meshes[0].primitives[0];
 assert!(matches!(source.projection_view(&[1,4,0,0,0]).unwrap(),V::Record(&[0,1,2,3,4,5,6])));
 assert_eq!(Primitive::RECORD.fields.iter().map(|field|field.id).collect::<Vec<_>>(),vec![0,1,2,3,4,5,6]);
 assert_eq!(Target::RECORD.fields.iter().map(|field|field.id).collect::<Vec<_>>(),vec![0]);
 assert!(matches!(source.projection_view(&[1,4,0,0,0,0]).unwrap(),V::List(count) if count==primitive.attributes.len()));
 for(index,(name,accessor))in primitive.attributes.iter().enumerate(){
  assert!(matches!(source.projection_view(&[1,4,0,0,0,0,index]).unwrap(),V::Record(&[0,1])));
  let V::Text(text)=source.projection_view(&[1,4,0,0,0,0,index,0]).unwrap() else{panic!("attribute semantic")};assert_eq!(text,name.as_str());assert_eq!(text.as_ptr(),name.as_ptr());
  assert!(matches!(source.projection_view(&[1,4,0,0,0,0,index,1]).unwrap(),V::UInt(value) if value==*accessor as u64));
 }
 assert!(matches!(source.projection_view(&[1,4,0,0,0,1]).unwrap(),V::UInt(12)));
 assert!(matches!(source.projection_view(&[1,4,0,0,0,2]).unwrap(),V::UInt(2)));
 assert!(matches!(source.projection_view(&[1,4,0,0,0,3]).unwrap(),V::UInt(4)));
 assert!(matches!(source.projection_view(&[1,4,0,0,0,4]).unwrap(),V::List(1)));
 assert!(matches!(source.projection_view(&[1,4,0,0,0,4,0]).unwrap(),V::Record(&[0])));
 for(index,(name,accessor))in primitive.targets[0].0.iter().enumerate(){
  let V::Text(text)=source.projection_view(&[1,4,0,0,0,4,0,0,index,0]).unwrap() else{panic!("morph semantic")};assert_eq!(text,name.as_str());assert_eq!(text.as_ptr(),name.as_ptr());
  assert!(matches!(source.projection_view(&[1,4,0,0,0,4,0,0,index,1]).unwrap(),V::UInt(value) if value==*accessor as u64));
 }
 assert!(matches!(source.projection_view(&[1,4,0,0,0,5]).unwrap(),V::Absent));
 assert!(matches!(source.projection_view(&[1,4,0,0,0,6]).unwrap(),V::Absent));
 assert!(source.projection_view(&[1,4,0,0,0,0,primitive.attributes.len()]).is_err());
 let semio_framework_dsl_record::FieldValue::Record(projected)=materialize_for_test(&source,&mut Vec::new()) else{panic!("snapshot record")};
 let reference=super::Snapshot{schema:snapshot.schema.clone(),document:snapshot.document.clone(),buffers:snapshot.buffers.iter().map(|bytes|super::super::ResolvedBuffer{bytes:bytes.clone()}).collect(),source_form:snapshot.source_form,omitted_opaque_glb_chunks:snapshot.omitted_opaque_glb_chunks};
 let expected=reference.__dsl_to_record();assert_eq!(projected,expected);
 let projected_bytes=store::pack_rt::encode_document(&super::Snapshot::__dsl_spec(),&projected,&Default::default()).unwrap();
 let expected_bytes=store::pack_rt::encode_document(&super::Snapshot::__dsl_spec(),&expected,&Default::default()).unwrap();
 assert_eq!(projected_bytes,expected_bytes);
}

#[test]fn image_texture_and_camera_carriers_borrow_original_metadata(){
 use crate::standards::v2_0::subsets::any::schema::snapshot::{GltfCamera,GltfCameraProjection,GltfImage,GltfOrthographic,GltfPerspective,GltfTexture};
 use crate::standards::v2_0::subsets::any::io::binary::snapshot::owned_pack::{Image,Projection,Texture};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("borrowed-metadata.json")).unwrap();let mut snapshot=GltfSnapshot::default();
 snapshot.document.images.push(GltfImage{uri:Some(fixture["imageUri"].as_str().unwrap().into()),name:Some(fixture["imageName"].as_str().unwrap().into()),..Default::default()});
 snapshot.document.textures.push(GltfTexture{sampler:Some(fixture["sampler"].as_u64().unwrap() as usize),source:Some(fixture["textureSource"].as_u64().unwrap() as usize),name:Some(fixture["textureName"].as_str().unwrap().into()),..Default::default()});
 snapshot.document.cameras.push(GltfCamera{projection:GltfCameraProjection::Perspective(GltfPerspective{aspect_ratio:None,yfov:fixture["yfov"].as_f64().unwrap(),zfar:None,znear:fixture["znear"].as_f64().unwrap(),extensions:None,extras:None}),name:None,extensions:None,extras:None});
 snapshot.document.cameras.push(GltfCamera{projection:GltfCameraProjection::Orthographic(GltfOrthographic{xmag:fixture["xmag"].as_f64().unwrap(),ymag:fixture["ymag"].as_f64().unwrap(),zfar:fixture["zfar"].as_f64().unwrap(),znear:fixture["znear"].as_f64().unwrap(),extensions:None,extras:None}),name:None,extensions:None,extras:None});
 let source=SnapshotSource(&snapshot);
 assert_eq!(Image::RECORD.fields.iter().map(|field|field.id).collect::<Vec<_>>(),vec![0,1,2,3,4,5,6]);
 assert_eq!(Texture::RECORD.fields.iter().map(|field|field.id).collect::<Vec<_>>(),vec![0,1,2,3,4,5]);
 assert_eq!(Projection::RECORD.fields.iter().map(|field|field.id).collect::<Vec<_>>(),vec![0,1,2]);
 assert!(matches!(source.projection_view(&[1,10,0]).unwrap(),V::Record(&[0,1,2,3,4,5,6])));
 assert!(matches!(source.projection_view(&[1,10,0,0]).unwrap(),V::Enum(0)));
 let V::Text(uri)=source.projection_view(&[1,10,0,1]).unwrap() else{panic!("image uri")};assert_eq!(uri,fixture["imageUri"].as_str().unwrap());assert_eq!(uri.as_ptr(),snapshot.document.images[0].uri.as_ref().unwrap().as_ptr());
 assert!(matches!(source.projection_view(&[1,9,0]).unwrap(),V::Record(&[0,1,2,3,4,5])));
 assert!(matches!(source.projection_view(&[1,9,0,0]).unwrap(),V::Enum(0)));
 assert!(matches!(source.projection_view(&[1,9,0,1]).unwrap(),V::UInt(2)));
 assert!(matches!(source.projection_view(&[1,9,0,2]).unwrap(),V::UInt(3)));
 assert!(matches!(source.projection_view(&[1,14,0,0]).unwrap(),V::Record(&[0,1,2])));
 assert!(matches!(source.projection_view(&[1,14,0,0,0]).unwrap(),V::Enum(0)));
 assert!(matches!(source.projection_view(&[1,14,0,0,1,1]).unwrap(),V::Float(value) if value==fixture["yfov"].as_f64().unwrap()));
 assert!(matches!(source.projection_view(&[1,14,0,0,2]).unwrap(),V::Absent));
 assert!(matches!(source.projection_view(&[1,14,1,0,0]).unwrap(),V::Enum(1)));
 assert!(matches!(source.projection_view(&[1,14,1,0,1]).unwrap(),V::Absent));
 assert!(matches!(source.projection_view(&[1,14,1,0,2,0]).unwrap(),V::Float(value) if value==fixture["xmag"].as_f64().unwrap()));
 assert!(source.projection_view(&[1,14,0,0,2,0]).is_err());
 let reference=super::Snapshot{schema:snapshot.schema.clone(),document:snapshot.document.clone(),buffers:Vec::new(),source_form:snapshot.source_form,omitted_opaque_glb_chunks:snapshot.omitted_opaque_glb_chunks};
 assert_eq!(materialize_for_test(&source,&mut Vec::new()),DslField::to_value(&reference));
}

#[test]fn single_node_metadata_matches_the_authored_json_carrier(){
 let fixture:serde_json::Value=serde_json::from_str(include_str!("borrowed-json.json")).unwrap();
 for input in fixture["values"].as_array().unwrap(){
  let value=match input{serde_json::Value::Null=>GltfJson::Null,serde_json::Value::Bool(value)=>GltfJson::Bool(*value),serde_json::Value::Number(value)=>GltfJson::Number(value.as_f64().unwrap()),serde_json::Value::String(value)=>GltfJson::String(value.clone()),serde_json::Value::Array(values) if values.is_empty()=>GltfJson::Array(Vec::new()),serde_json::Value::Object(values) if values.is_empty()=>GltfJson::Object(Vec::new()),_=>panic!("fixture node")};
  assert_eq!(materialize_for_test(&value,&mut Vec::new()),DslField::to_value(&value));
  if let GltfJson::String(original)=&value{let V::Text(text)=DslField::projection_view(&value,&[0,0,3]).unwrap() else{panic!("metadata text")};assert_eq!(text.as_ptr(),original.as_ptr());}
 }
 for input in fixture["nested"].as_array().unwrap(){
  let value=if input.is_array(){GltfJson::Array(vec![GltfJson::Null])}else{GltfJson::Object(vec![("key".into(),GltfJson::Null)])};
  assert!(DslField::projection_view(&value,&[]).is_err());
 }
}
