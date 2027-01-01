//! 📎️ Scoped exact-box GLB attachment intake; preview meshes do not establish topology.
use super::*;
use semio_framework_mesh_engine::io::binary::glb_document::GlbAttachmentLocator;
use semio_framework_pack_json::{JsonMemberPolicy,Value};

fn objects<'a>(v:&'a Value,key:&str)->Option<&'a [Value]> {Some(v.get(key)?.as_array()?.as_slice())}
fn permitted(v:&Value,keys:&[&str])->bool {v.as_object().is_some_and(|o|o.iter().all(|(k,_)|keys.contains(&k)))}
fn zero(v:Option<&Value>)->bool {v.and_then(Value::as_u64)==Some(0)}
fn source_carrier(bytes:&[u8])->bool {
    if bytes.len()<13 || &bytes[..4]!=b"SBRP" || bytes[4]!=1 || ![1,2].contains(&bytes[5]) || ![1,2].contains(&bytes[6]) {return false}
    let id_len=u16::from_le_bytes([bytes[7],bytes[8]]) as usize;
    let pack_len=u32::from_le_bytes([bytes[9],bytes[10],bytes[11],bytes[12]]) as usize;
    if id_len==0 || id_len>1024 || pack_len==0 || pack_len>4*1024*1024 || 13+id_len+pack_len!=bytes.len() {return false}
    std::str::from_utf8(&bytes[13..13+id_len]).is_ok_and(|id|!id.trim().is_empty() && id.chars().count()<=256)
}
fn plain_view(doc:&Value,extension:&Value)->bool {
    extension.get("bufferView").and_then(Value::as_u64).and_then(|i|usize::try_from(i).ok())
        .and_then(|i|objects(doc,"bufferViews")?.get(i)).is_some_and(|v|v.get("extensions").is_none())
}

/// 📎️ Borrows bounded topology from a single untransformed GLB scene root; a companion source must be a disjoint SBRP carrier.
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
    if !permitted(extensions,&["SEMIO_brep","SEMIO_brep_topology"]) {return Err(DecodeError::Unsupported)}
    let source=extensions.get("SEMIO_brep");
    let topology=extensions.get("SEMIO_brep_topology");
    if source.is_none() && topology.is_none() {return Err(DecodeError::Unsupported)}
    if [source,topology].into_iter().flatten().any(|v|!permitted(v,&["bufferView"]) || !plain_view(&doc,v)) {return Err(DecodeError::Unsupported)}
    let used=objects(&doc,"extensionsUsed").ok_or(DecodeError::Shape)?;
    if used.len()!=source.is_some() as usize+topology.is_some() as usize || used.iter().any(|v|match v.as_str() {Some("SEMIO_brep")=>source.is_none(),Some("SEMIO_brep_topology")=>topology.is_none(),_=>true}) || (used.len()==2 && used[0].as_str()==used[1].as_str()) || doc.get("extensionsRequired").is_some() {return Err(DecodeError::Unsupported)}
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
    let name=if topology.is_some() {"SEMIO_brep_topology"} else {"SEMIO_brep"};
    let range=locator.locate(metadata,name,262144).map_err(|_|DecodeError::Json)?.ok_or(DecodeError::Unsupported)?;
    if topology.is_some() && source.is_some() {
        let carrier=locator.locate(metadata,"SEMIO_brep",4*1024*1024+1037).map_err(|_|DecodeError::Json)?.ok_or(DecodeError::Unsupported)?;
        if carrier.start<range.end && range.start<carrier.end || !source_carrier(bytes.get(carrier).ok_or(DecodeError::Json)?) {return Err(DecodeError::Unsupported)}
    }
    bytes.get(range).ok_or(DecodeError::Json)
}

/// 🛡️ Admits topology only when no unverified native source carrier accompanies it.
pub fn unaccompanied_exact_glb_payload(bytes: &[u8]) -> Result<&[u8], DecodeError> {
    let payload = exact_box_glb_payload(bytes)?;
    let source = semio_framework_mesh_engine::io::binary::glb_document::embedded_attachment(bytes, "SEMIO_brep", 4 * 1024 * 1024 + 1037)
        .map_err(|_| DecodeError::Json)?;
    if source.is_some_and(|source| source.starts_with(b"SBRP")) { return Err(DecodeError::Unsupported); }
    Ok(payload)
}
