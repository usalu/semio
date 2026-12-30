use semio_s_artifact_stdio_contract::carrier::laws;

const TEXT: &[u8] = include_bytes!("../../🏅️standards/🔖️2.0/🪆️subsets/♾️any/📚️examples/🎬️demo/🖼️assets/🔺️example/🧊️.gltf");
const GLB: &[u8] = include_bytes!("../../../🏗️ifc/🏅️standards/🔖️4x3/🪆️subsets/✳️any/🚪️io/🧪️tests/gltf-samples/BoxInterleaved.glb");

fn document(bytes: &[u8]) -> serde_json::Value {
    let json = if bytes.starts_with(b"glTF") { &bytes[20..20 + u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize] } else { bytes };
    serde_json::from_slice(json).unwrap()
}

fn binary_chunk(bytes: &[u8]) -> &[u8] {
    let start = 20 + u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    &bytes[start + 8..start + 8 + u32::from_le_bytes(bytes[start..start + 4].try_into().unwrap()) as usize]
}

/// ⚖️ The value glTF gives `value`: one number type, and `byteOffset` 0 when it is absent.
fn meaning(value: &serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::Number(number) => number.as_f64().unwrap().into(),
        serde_json::Value::Array(items) => items.iter().map(meaning).collect(),
        serde_json::Value::Object(fields) => fields.iter().filter(|(key, field)| key.as_str() != "byteOffset" || field.as_u64() != Some(0)).map(|(key, field)| (key.clone(), meaning(field))).collect::<serde_json::Map<_, _>>().into(),
        other => other.clone(),
    }
}

fn accessors_and_meshes(bytes: &[u8]) -> (serde_json::Value, serde_json::Value) {
    let document = document(bytes);
    (meaning(&document["accessors"]), meaning(&document["meshes"]))
}

#[test]
fn a_real_gltf_file_travels_through_both_carrier_edges() {
    let written = laws::round_trip::<crate::GltfTextCarrier>(TEXT, &[0, 1, TEXT.len() / 2, TEXT.len() - 3]);
    assert_eq!(accessors_and_meshes(&written), accessors_and_meshes(TEXT));
}

#[test]
fn a_real_glb_file_travels_through_both_carrier_edges() {
    let written = laws::round_trip::<crate::GlbCarrier>(GLB, &[0, 4, 12, 20, GLB.len() / 2, GLB.len() - 1]);
    assert_eq!(accessors_and_meshes(&written), accessors_and_meshes(GLB));
    assert_eq!(binary_chunk(&written), binary_chunk(GLB));
}
