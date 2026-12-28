use super::*;

#[test]
fn stored_mesh_requires_evidence_of_the_exact_normalized_original() {
    use semio_framework_io_base64::base64_standard_decode;
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️normalized-glb.json")).unwrap();
    let file = base64_standard_decode(fixture["payload"].as_str().unwrap().split_once(',').unwrap().1).unwrap();
    let expected = fixture["reference"].as_str().unwrap();
    let mut verification = MeshRootVerification::start(&file, expected).unwrap();
    let verified = loop { if let Some(verified) = verification.step().unwrap() { break verified; } };
    let representation = mesh_representation("chair.obj", expected, &[], Some(&verified)).unwrap();
    assert_eq!(representation.mesh_url.as_deref(), Some(expected));
    assert!(mesh_representation("chair.obj", expected, &[], None).is_err());
    let other = format!("semio-blob:{}:{}b", "b".repeat(64), file.len());
    assert!(mesh_representation("chair.obj", &other, &[], Some(&verified)).is_err());

    let mut other_bytes = file.clone();
    let last = other_bytes.last_mut().unwrap();
    *last ^= 1;
    let mut wrong = MeshRootVerification::start(&other_bytes, expected).unwrap();
    loop {
        match wrong.step() {
            Ok(None) => {}
            Err(Refusal::Unreadable) => break,
            _ => panic!("a different original must not be verified"),
        }
    }
}

#[test]
fn large_glb_uses_bounded_tree_steps_and_checks_framing() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️normalized-glb.json")).unwrap();
    let mut file = semio_framework_io_base64::base64_standard_decode(fixture["payload"].as_str().unwrap().split_once(',').unwrap().1).unwrap();
    let payload_bytes = fixture["large"]["payloadBytes"].as_u64().unwrap() as usize;
    let size = (file.len() + 8 + payload_bytes) as u32;
    file[8..12].copy_from_slice(&size.to_le_bytes());
    file.extend((payload_bytes as u32).to_le_bytes());
    file.extend(*b"XTRA");
    file.extend((0..payload_bytes).map(|index| (index % 251) as u8));

    let claim = fixture["large"]["reference"].as_str().unwrap();
    let mut verification = MeshRootVerification::start(&file, claim).unwrap();
    for _ in 0..file.len().div_ceil(BYTE_CHUNK_BYTES) + 2 {
        assert!(verification.step().unwrap().is_none());
    }
    assert!(verification.step().unwrap().is_some());
    assert!(verification.step().is_err());

    file[16..20].copy_from_slice(b"BIN\0");
    let mut bad = MeshRootVerification::start(&file, claim).unwrap();
    assert!(matches!(bad.step(), Err(Refusal::Unreadable)));
}

#[test]
fn unauthenticated_stored_references_and_other_formats_are_refused() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️stored-meshes.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let existing: Vec<&str> = row["existing"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
        let payload = row["payload"].as_str().unwrap();
        assert!(mesh_representation(row["name"].as_str().unwrap(), payload, &existing, None).is_err());
    }
}

#[test]
fn inline_mesh_uses_the_existing_geometry_importer() {
    let payload = "data:text/plain;base64,diAwIDAgMAp2IDEgMCAwCnYgMCAxIDAKZiAxIDIgMwo=";
    let representation = mesh_representation("triangle.obj", payload, &[], None).unwrap();
    assert_eq!(representation.name, "triangle");
    assert!(representation.mesh_url.unwrap().starts_with("data:model/gltf-binary;base64,"));
    assert!(mesh_representation("document.json", payload, &[], None).is_err());
}

#[test]
fn normalized_glb_uses_its_content_with_each_original_mesh_name() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️normalized-glb.json")).unwrap();
    for name in fixture["names"].as_array().unwrap() {
        let representation = mesh_representation(name.as_str().unwrap(), fixture["payload"].as_str().unwrap(), &[], None).unwrap();
        assert_eq!(representation.name, "triangle");
        assert!(representation.mesh_url.unwrap().starts_with("data:model/gltf-binary;base64,"));
    }
}
