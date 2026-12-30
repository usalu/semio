//! 📎️ Scoped exact-box GLB attachment intake; preview meshes do not establish topology.
use super::*;
use semio_framework_mesh_engine::io::binary::glb_document::GlbAttachmentLocator;
use semio_framework_pack_json::{JsonMemberPolicy,Value};

fn objects<'a>(v:&'a Value,key:&str)->Option<&'a [Value]> {Some(v.get(key)?.as_array()?.as_slice())}
fn permitted(v:&Value,keys:&[&str])->bool {v.as_object().is_some_and(|o|o.iter().all(|(k,_)|keys.contains(&k)))}
fn zero(v:Option<&Value>)->bool {v.and_then(Value::as_u64)==Some(0)}

/// 📎️ Borrows a versioned exchange attachment only from a single untransformed GLB scene root.
pub fn exact_box_glb_payload(bytes:&[u8])->Result<&[u8],DecodeError> {
    if bytes.len()>1024*1024 {return Err(DecodeError::Size)}
    let mut locator=GlbAttachmentLocator::new(bytes.len()).map_err(|_|DecodeError::Json)?;
    while let Some(range)=locator.next_header() {let header=bytes.get(range).ok_or(DecodeError::Json)?;locator.accept_header(header).map_err(|_|DecodeError::Json)?;}
    let metadata=&bytes[locator.metadata_range().map_err(|_|DecodeError::Json)?];
    let text=std::str::from_utf8(metadata).map_err(|_|DecodeError::Json)?;
    let doc=semio_framework_pack_json::parse(text,JsonMemberPolicy::Reject).map_err(|_|DecodeError::Json)?;
    let asset=doc.get("asset").ok_or(DecodeError::Shape)?;
    if !permitted(asset,&["version","generator","copyright"]) || asset.get("version").and_then(Value::as_str)!=Some("2.0") || !zero(doc.get("scene")) {return Err(DecodeError::Unsupported)}
    if ["animations","skins","cameras","extras"].iter().any(|k|doc.get(k).is_some()) {return Err(DecodeError::Unsupported)}
    let extensions=doc.get("extensions").ok_or(DecodeError::Shape)?;
    if !permitted(extensions,&["SEMIO_brep"]) || extensions.get("SEMIO_brep").is_none_or(|v|!permitted(v,&["bufferView"])) {return Err(DecodeError::Unsupported)}
    let used=objects(&doc,"extensionsUsed").ok_or(DecodeError::Shape)?;
    if used.len()!=1 || used[0].as_str()!=Some("SEMIO_brep") || doc.get("extensionsRequired").is_some() {return Err(DecodeError::Unsupported)}
    let buffers=objects(&doc,"buffers").ok_or(DecodeError::Shape)?;
    if buffers.len()!=1 || buffers[0].get("uri").is_some() {return Err(DecodeError::Unsupported)}
    let scenes=objects(&doc,"scenes").ok_or(DecodeError::Shape)?;
    let nodes=objects(&doc,"nodes").ok_or(DecodeError::Shape)?;
    let meshes=objects(&doc,"meshes").ok_or(DecodeError::Shape)?;
    if scenes.len()!=1 || nodes.len()!=1 || meshes.len()!=1 || !permitted(&scenes[0],&["nodes","name"]) || !permitted(&nodes[0],&["mesh","name"]) || !permitted(&meshes[0],&["primitives","name"]) {return Err(DecodeError::Unsupported)}
    let roots=objects(&scenes[0],"nodes").ok_or(DecodeError::Shape)?;
    if roots.len()!=1 || !zero(roots.first()) || !zero(nodes[0].get("mesh")) {return Err(DecodeError::Unsupported)}
    let primitives=objects(&meshes[0],"primitives").ok_or(DecodeError::Shape)?;
    if primitives.is_empty() || primitives.iter().any(|p|!permitted(p,&["attributes","indices","material","mode"]) || p.get("mode").is_some_and(|m|m.as_u64()!=Some(4))) {return Err(DecodeError::Unsupported)}
    let range=locator.locate(metadata,"SEMIO_brep",262144).map_err(|_|DecodeError::Json)?.ok_or(DecodeError::Unsupported)?;
    bytes.get(range).ok_or(DecodeError::Json)
}
