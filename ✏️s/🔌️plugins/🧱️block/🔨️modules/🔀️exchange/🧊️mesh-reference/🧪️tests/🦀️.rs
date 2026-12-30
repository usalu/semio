use super::*;

#[test]
fn only_canonical_stored_references_under_a_mesh_name_publish() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("🔣️stored-meshes.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let existing: Vec<&str> = row["existing"].as_array().unwrap().iter().map(|value| value.as_str().unwrap()).collect();
        let payload = row["payload"].as_str().unwrap();
        let picked = picked_mesh(row["name"].as_str().unwrap(), payload, &existing);
        if !row["valid"].as_bool().unwrap() {
            assert!(picked.is_err(), "{row}");
            continue;
        }
        let representation = picked.unwrap();
        assert_eq!(representation.id, row["id"].as_str().unwrap(), "{row}");
        assert_eq!(representation.name, row["label"].as_str().unwrap(), "{row}");
        assert_eq!(representation.mesh_url.as_deref(), Some(payload), "{row}");
    }
}

#[test]
fn inline_mesh_uses_the_existing_geometry_importer() {
    let payload = "data:text/plain;base64,diAwIDAgMAp2IDEgMCAwCnYgMCAxIDAKZiAxIDIgMwo=";
    let representation = picked_mesh("triangle.obj", payload, &[]).unwrap();
    assert_eq!(representation.name, "triangle");
    assert!(representation.mesh_url.unwrap().starts_with("data:model/gltf-binary;base64,"));
    assert_eq!(picked_mesh("document.json", payload, &[]).err(), Some(Refusal::MeshUnsupported));
}

#[test]
fn normalized_glb_uses_its_content_with_each_original_mesh_name() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🔣️normalized-glb.json")).unwrap();
    for name in fixture["names"].as_array().unwrap() {
        let representation = picked_mesh(name.as_str().unwrap(), fixture["payload"].as_str().unwrap(), &[]).unwrap();
        assert_eq!(representation.name, "triangle");
        assert!(representation.mesh_url.unwrap().starts_with("data:model/gltf-binary;base64,"));
    }
}

#[test]
fn inline_obj_with_external_material_refuses_before_representation() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/obj-material.json")).unwrap();
    let obj = fixture["obj"].as_str().unwrap();
    assert_eq!(part_representation("material.obj", obj.as_bytes(), &[]).err(), Some(Refusal::MeshNeedsFile));
    let later_comment = format!("{obj}mtllib # no second library\n");
    assert_eq!(part_representation("material.obj", later_comment.as_bytes(), &[]).err(), Some(Refusal::MeshNeedsFile));
    let comment_only = obj.replace("mtllib surface.mtl", "# mtllib surface.mtl");
    assert!(part_representation("material.obj", comment_only.as_bytes(), &[]).is_ok());
}

#[test]
fn obj_logical_line_boundary_matches_browser() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🛠️ShellHelpers/🧊️model-file/🧪️tests/🧫️fixtures/obj-logical-lines.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let picked = part_representation("logical-line.obj", row["text"].as_str().unwrap().as_bytes(), &[]);
        match row["statement"].as_str() {
            Some("malformed") => assert_eq!(picked.err(), Some(Refusal::MeshDamaged), "{row}"),
            Some("external:surface.mtl") => assert_eq!(picked.err(), Some(Refusal::MeshNeedsFile), "{row}"),
            None => assert!(picked.is_ok(), "{row}"),
            _ => panic!("unexpected fixture {row}"),
        }
    }
}
