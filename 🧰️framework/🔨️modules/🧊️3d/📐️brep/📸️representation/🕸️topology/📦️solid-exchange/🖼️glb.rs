//! 📎️ Exact box attachment extraction from one untransformed GLB scene.

use super::ExchangeError;
use semio_framework_mesh_engine::io::binary::glb_document::GlbAttachmentLocator;
use semio_framework_pack_json::{self as json, Value};

fn one(value: Option<&Value>) -> Result<&Value, ExchangeError> {
    let list = value.and_then(Value::as_array).ok_or(ExchangeError)?;
    if list.len() != 1 { return Err(ExchangeError); }
    Ok(&list[0])
}

fn identity(value: Option<&Value>, expected: &[f64]) -> bool {
    value.is_none_or(|value| value.as_array().is_some_and(|values| values.len() == expected.len() && values.iter().zip(expected).all(|(value, expected)| value.as_f64() == Some(*expected))))
}

/// 📎️ Borrows the exact attachment only from a single untransformed GLB scene.
pub fn exact_box_glb_payload(bytes: &[u8]) -> Result<&[u8], ExchangeError> {
    let mut locator = GlbAttachmentLocator::new(bytes.len()).map_err(|_| ExchangeError)?;
    while let Some(range) = locator.next_header() { locator.accept_header(bytes.get(range).ok_or(ExchangeError)?).map_err(|_| ExchangeError)?; }
    let metadata = bytes.get(locator.metadata_range().map_err(|_| ExchangeError)?).ok_or(ExchangeError)?;
    let text = std::str::from_utf8(metadata).map_err(|_| ExchangeError)?;
    let document = json::parse(text, json::JsonMemberPolicy::Reject).map_err(|_| ExchangeError)?;
    if document.get("asset").and_then(|asset| asset.get("version")).and_then(Value::as_str) != Some("2.0")
        || document.get("scene").is_some_and(|scene| scene.as_u64() != Some(0))
        || document.get("animations").is_some_and(|animations| !animations.as_array().is_some_and(Vec::is_empty))
        || document.get("skins").is_some_and(|skins| !skins.as_array().is_some_and(Vec::is_empty)) { return Err(ExchangeError); }
    let scene = one(document.get("scenes"))?;
    if one(scene.get("nodes"))?.as_u64() != Some(0) { return Err(ExchangeError); }
    let node = one(document.get("nodes"))?;
    if node.get("mesh").and_then(Value::as_u64) != Some(0) || node.get("skin").is_some() || node.get("weights").is_some()
        || node.get("extensions").is_some() || node.get("children").is_some_and(|children| !children.as_array().is_some_and(Vec::is_empty))
        || node.get("matrix").is_some() && (node.get("translation").is_some() || node.get("rotation").is_some() || node.get("scale").is_some())
        || !identity(node.get("translation"), &[0.0, 0.0, 0.0]) || !identity(node.get("scale"), &[1.0, 1.0, 1.0])
        || !identity(node.get("rotation"), &[0.0, 0.0, 0.0, 1.0]) && !identity(node.get("rotation"), &[0.0, 0.0, 0.0, -1.0])
        || !identity(node.get("matrix"), &[1.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0,1.0]) { return Err(ExchangeError); }
    let mesh = one(document.get("meshes"))?;
    let primitive = one(mesh.get("primitives"))?;
    if mesh.get("weights").is_some() || primitive.get("targets").is_some() || primitive.get("mode").is_some_and(|mode| mode.as_u64() != Some(4)) || one(document.get("buffers"))?.get("uri").is_some() { return Err(ExchangeError); }
    let position = primitive.get("attributes").and_then(|attributes| attributes.get("POSITION")).and_then(Value::as_u64).and_then(|index| usize::try_from(index).ok()).ok_or(ExchangeError)?;
    let accessor = document.get("accessors").and_then(Value::as_array).and_then(|accessors| accessors.get(position)).ok_or(ExchangeError)?;
    if accessor.get("type").and_then(Value::as_str) != Some("VEC3") || !accessor.get("count").and_then(Value::as_u64).is_some_and(|count| count > 0) { return Err(ExchangeError); }
    let range = locator.locate(metadata, "SEMIO_brep", bytes.len()).map_err(|_| ExchangeError)?.ok_or(ExchangeError)?;
    bytes.get(range).ok_or(ExchangeError)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    const PAYLOAD: &[u8] = include_bytes!("../🧬️schema/solid-exchange/unit-cube.json");
    fn document() -> Value {
        json!({"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],"meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"accessors":[{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[0,0,0]}],"buffers":[{"byteLength":36+PAYLOAD.len()}],"bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":PAYLOAD.len()}],"extensionsUsed":["SEMIO_brep"],"extensions":{"SEMIO_brep":{"bufferView":1}}})
    }
    fn container(doc: &Value) -> Vec<u8> {
        let mut metadata=serde_json::to_vec(doc).unwrap(); while metadata.len()%4!=0 { metadata.push(b' '); }
        let mut binary=vec![0;36]; binary.extend_from_slice(PAYLOAD); while binary.len()%4!=0 { binary.push(0); }
        let size=12+8+metadata.len()+8+binary.len(); let mut out=Vec::new();
        out.extend_from_slice(b"glTF"); out.extend_from_slice(&2u32.to_le_bytes()); out.extend_from_slice(&(size as u32).to_le_bytes());
        out.extend_from_slice(&(metadata.len() as u32).to_le_bytes()); out.extend_from_slice(b"JSON"); out.extend_from_slice(&metadata);
        out.extend_from_slice(&(binary.len() as u32).to_le_bytes()); out.extend_from_slice(b"BIN\0"); out.extend_from_slice(&binary); out
    }
    #[test]
    fn exact_attachment_requires_one_untransformed_scene() {
        let good=container(&document()); assert_eq!(exact_box_glb_payload(&good).unwrap(), PAYLOAD);
        let mut identity=document(); identity["nodes"][0]["translation"]=json!([0,0,0]); identity["nodes"][0]["rotation"]=json!([0,0,0,1]); identity["nodes"][0]["scale"]=json!([1,1,1]); assert_eq!(exact_box_glb_payload(&container(&identity)).unwrap(), PAYLOAD);
        for (field,value) in [("translation",json!([1,0,0])),("scale",json!([1,2,1])),("rotation",json!([0,0,1,0])),("matrix",json!([1,0,0,0,0,1,0,0,0,0,1,0,1,0,0,1])),("children",json!([0])),("skin",json!(0))] { let mut bad=document(); bad["nodes"][0][field]=value; assert!(exact_box_glb_payload(&container(&bad)).is_err(),"{field}"); }
        let mut bad=document(); bad["nodes"].as_array_mut().unwrap().push(json!({"mesh":0})); assert!(exact_box_glb_payload(&container(&bad)).is_err());
        let mut bad=document(); bad["animations"]=json!([{}]); assert!(exact_box_glb_payload(&container(&bad)).is_err());
        let mut bad=document(); bad["meshes"][0]["primitives"][0]["attributes"]=json!({}); assert!(exact_box_glb_payload(&container(&bad)).is_err());
        let mut bad=document(); bad["bufferViews"][1]["byteLength"]=json!(u32::MAX); assert!(exact_box_glb_payload(&container(&bad)).is_err());
        for n in [0,4,11,19,good.len()-1] { assert!(exact_box_glb_payload(&good[..n]).is_err()); }
        let mut trailing=good; trailing.push(0); assert!(exact_box_glb_payload(&trailing).is_err());
    }
}
