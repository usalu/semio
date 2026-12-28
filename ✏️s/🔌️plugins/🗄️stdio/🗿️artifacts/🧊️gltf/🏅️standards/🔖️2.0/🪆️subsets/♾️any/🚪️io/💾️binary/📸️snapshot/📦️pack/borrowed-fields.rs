//! 🫳️ Borrowed views for glTF fields whose Pack carriers differ from their physical owners.
use super::{GltfCameraProjection,GltfImage,GltfJson,GltfMorphTarget,GltfPrimitive,GltfTexture};
use semio_framework_dsl_record::{DslField,native_encoding::{FieldProjectionView as V,projection_path_error}};
use semio_framework_value::ValueError;

fn attributes<'a>(values:&'a[(String,usize)],path:&[usize])->Result<V<'a>,ValueError>{
 match path{
  []=>Ok(V::List(values.len())),
  [index] if *index<values.len()=>Ok(V::Record(&[0,1])),
  [index,0,rest @ ..]=>DslField::projection_view(&values.get(*index).ok_or_else(projection_path_error)?.0,rest),
  [index,1,rest @ ..]=>DslField::projection_view(&values.get(*index).ok_or_else(projection_path_error)?.1,rest),
  _=>Err(projection_path_error()),
 }
}
fn optional<'a,T:DslField>(value:&'a Option<T>,path:&[usize])->Result<V<'a>,ValueError>{
 match value{Some(value)=>DslField::projection_view(value,path),None if path.is_empty()=>Ok(V::Absent),None=>Err(projection_path_error())}
}
/// 🎭️ Borrows the virtual Target and Attribute records of a morph target.
pub(super) fn morph<'a>(value:&'a GltfMorphTarget,path:&[usize])->Result<V<'a>,ValueError>{
 match path{[]=>Ok(V::Record(&[0])),[0,rest @ ..]=>attributes(&value.0,rest),_=>Err(projection_path_error())}
}
/// 🔺️ Borrows every declared Primitive field and its original ordered attributes.
pub(super) fn primitive<'a>(value:&'a GltfPrimitive,path:&[usize])->Result<V<'a>,ValueError>{
 let Some((&field,tail))=path.split_first()else{return Ok(V::Record(&[0,1,2,3,4,5,6]))};
 match field{
  0=>attributes(&value.attributes,tail),
  1=>optional(&value.indices,tail),
  2=>optional(&value.material,tail),
  3=>optional(&value.mode,tail),
  4=>DslField::projection_view(&value.targets,tail),
  5=>optional(&value.extensions,tail),
  6=>optional(&value.extras,tail),
  _=>Err(projection_path_error()),
 }
}

fn absent<'a>(path:&[usize])->Result<V<'a>,ValueError>{if path.is_empty(){Ok(V::Absent)}else{Err(projection_path_error())}}
fn kind<'a>(path:&[usize],ordinal:u32)->Result<V<'a>,ValueError>{if path.is_empty(){Ok(V::Enum(ordinal))}else{Err(projection_path_error())}}
/// 📷️ Borrows the active camera payload and its authored projection discriminator.
pub(super) fn camera<'a>(value:&'a GltfCameraProjection,path:&[usize])->Result<V<'a>,ValueError>{
 let Some((&field,tail))=path.split_first()else{return Ok(V::Record(&[0,1,2]))};
 match(value,field){
  (GltfCameraProjection::Perspective(_),0)=>kind(tail,0),
  (GltfCameraProjection::Orthographic(_),0)=>kind(tail,1),
  (GltfCameraProjection::Perspective(value),1)=>DslField::projection_view(value,tail),
  (GltfCameraProjection::Orthographic(value),2)=>DslField::projection_view(value,tail),
  (GltfCameraProjection::Perspective(_),2)|(GltfCameraProjection::Orthographic(_),1)=>absent(tail),
  _=>Err(projection_path_error()),
 }
}
/// 🖼️ Borrows an image and its synthetic Pack discriminator.
pub(super) fn image<'a>(value:&'a GltfImage,path:&[usize])->Result<V<'a>,ValueError>{
 let Some((&field,tail))=path.split_first()else{return Ok(V::Record(&[0,1,2,3,4,5,6]))};
 match field{0=>kind(tail,0),1=>optional(&value.uri,tail),2=>optional(&value.mime_type,tail),3=>optional(&value.buffer_view,tail),4=>optional(&value.name,tail),5=>optional(&value.extensions,tail),6=>optional(&value.extras,tail),_=>Err(projection_path_error())}
}
/// 🧵️ Borrows a texture and its synthetic Pack discriminator.
pub(super) fn texture<'a>(value:&'a GltfTexture,path:&[usize])->Result<V<'a>,ValueError>{
 let Some((&field,tail))=path.split_first()else{return Ok(V::Record(&[0,1,2,3,4,5]))};
 match field{0=>kind(tail,0),1=>optional(&value.sampler,tail),2=>optional(&value.source,tail),3=>optional(&value.name,tail),4=>optional(&value.extensions,tail),5=>optional(&value.extras,tail),_=>Err(projection_path_error())}
}

/// 🧩️ Borrows a single-node JSON carrier; larger trees require an incrementally funded index.
pub(super) fn json<'a>(value:&'a GltfJson,path:&[usize])->Result<V<'a>,ValueError>{
 if matches!(value,GltfJson::Array(values) if !values.is_empty())||matches!(value,GltfJson::Object(values) if !values.is_empty()){
  return Err(ValueError::literal(semio_framework_value::ValueRefusalKind::UnsupportedOwner,"borrowed glTF JSON trees require an incremental node index"));
 }
 match path{
  []=>Ok(V::Record(&[0])),
  [0]=>Ok(V::List(1)),
  [0,0]=>Ok(V::Record(&[0,1,2,3,4,5])),
  [0,0,0]=>Ok(V::Enum(match value{GltfJson::Null=>0,GltfJson::Bool(_)=>1,GltfJson::Number(_)=>2,GltfJson::String(_)=>3,GltfJson::Array(_)=>4,GltfJson::Object(_)=>5})),
  [0,0,1]=>Ok(match value{GltfJson::Bool(value)=>V::Bool(*value),_=>V::Absent}),
  [0,0,2]=>Ok(match value{GltfJson::Number(value)=>V::Float(*value),_=>V::Absent}),
  [0,0,3]=>Ok(match value{GltfJson::String(value)=>V::Text(value),_=>V::Absent}),
  [0,0,4]|[0,0,5]=>Ok(V::List(0)),
  _=>Err(projection_path_error()),
 }
}
