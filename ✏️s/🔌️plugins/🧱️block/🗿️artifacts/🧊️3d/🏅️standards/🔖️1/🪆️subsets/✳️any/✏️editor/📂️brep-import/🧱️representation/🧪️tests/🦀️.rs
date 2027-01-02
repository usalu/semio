//! 🧪️ Keeps the original carrier recoverable through the real representation mutation and undo.

use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::RetainedCloneGrant;
use semio_plugin::{ArtifactEditor, EditorApp, authoring_law::{author_through_document_store, StoreAuthoringPhase}};
use semio_s_plugin_block_hubs::brep::{encode_source_carrier, parse_source_carrier, Frame, Unit};

#[semio_framework_async_macros::async_test]
async fn brep_data_url_survives_real_document_authoring_and_undo() {
    let law: serde_json::Value = serde_json::from_str(include_str!("🔣️.json")).unwrap();
    let pack = include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🖼️assets/🧊️solid/🎒️.pack.semio");
    let source_id = law["sourceId"].as_str().unwrap();
    let carrier = encode_source_carrier(source_id, Unit::Millimetre, Frame::ZUp, pack).unwrap();
    let mut glb = Some(attached_glb(&carrier));
    let grant = RetainedCloneGrant {
        maximum_items: 4096, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20,
        maximum_release_bytes: 1 << 20, maximum_depth: 128,
    };
    let maximum_turns = law["maximumTurns"].as_u64().unwrap();
    let mut caller = OriginalJobFixtureCaller::admit(
        OperationId(924), Generation(1), grant, semio_framework_job::default_now_us, u64::MAX, 1 << 24,
    );
    caller.retain_dispatch().unwrap();
    let mut data = GlbDataUrl::default();
    let mut representation = BrepRepresentation::default();
    let mut output = None;
    let base = <crate::Block3dPlayApp as ArtifactEditor>::reference_birth().unwrap()().unwrap();
    let mut local = base.clone();
    local.representations = law["priorIds"].as_array().unwrap().iter().map(|id| BlockRepresentation {
        id: id.as_str().unwrap().into(), name: "Previous".into(), mesh_url: None,
        tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new(),
    }).collect();
    for _ in 0..maximum_turns {
        if caller.turn(grant, |cx| data.step(&mut glb, cx)).unwrap() { break; }
    }
    let url = data.url().expect("BRep data URL completed").to_owned();
    assert!(url.starts_with(law["dataUrlPrefix"].as_str().unwrap()));
    for _ in 0..maximum_turns {
        if caller.turn(grant, |cx| representation.step(&local, source_id, &mut data, &mut output, cx)).unwrap() { break; }
    }
    let mutation = output.take().expect("funded BRep representation mutation");
    let candidate = <crate::Block3dPlayApp as ArtifactEditor>::original_picker_replacement_id("openImportBrep", &mutation).unwrap();
    assert_eq!(candidate, law["representationId"].as_str().unwrap());
    assert!(<crate::Block3dPlayApp as ArtifactEditor>::original_picker_replacement_id("importMesh", &mutation).is_none());
    let mut indexed = mutation.clone();
    let Block3dMutation::CreateRepresentation(create) = &mut indexed else { panic!("BRep must create one representation") };
    create.index = Some(0);
    assert!(<crate::Block3dPlayApp as ArtifactEditor>::original_picker_replacement_id("openImportBrep", &indexed).is_none());
    let mut missing_source = mutation.clone();
    let Block3dMutation::CreateRepresentation(create) = &mut missing_source else { panic!("BRep must create one representation") };
    create.representation.mesh_url = None;
    assert!(<crate::Block3dPlayApp as ArtifactEditor>::original_picker_replacement_id("openImportBrep", &missing_source).is_none());

    assert!(caller.turn(grant, |cx| representation.step(&local, source_id, &mut data, &mut output, cx)).is_err());

    for _ in 0..maximum_turns {
        if data.terminal_is_empty() { break; }
        caller.turn(grant, |cx| cx.with_original_retirement(|cx| data.close_step(cx).map(|_| ()))).unwrap();
    }
    assert!(representation.terminal_is_empty());
    assert!(data.terminal_is_empty());
    caller.retire(grant);

    let phases = author_through_document_store::<EditorApp<crate::Block3dPlayApp>>(mutation, |phase, snapshot| {
        if phase == StoreAuthoringPhase::Undone {
            assert_eq!(snapshot.representations, base.representations);
            return;
        }
        let row = snapshot.representations.last().unwrap();
        assert!(<crate::Block3dPlayApp as ArtifactEditor>::original_picker_replacement_present(snapshot, &row.id));
        assert!(!<crate::Block3dPlayApp as ArtifactEditor>::original_picker_replacement_present(snapshot, "foreign-id"));
        assert_eq!(row.id, law["representationId"].as_str().unwrap());
        assert_eq!(row.name, law["name"].as_str().unwrap());
        assert_eq!(row.mesh_url.as_deref(), Some(url.as_str()));
        let raw = semio_s_plugin_block_exchange::raw_bytes(row.mesh_url.as_deref().unwrap()).ok().unwrap();
        let recovered = parse_source_carrier(recover_attachment(&raw)).unwrap();
        assert_eq!(recovered.claimed_source_id, source_id);
        assert_eq!(recovered.pack, pack);
        let publication = crate::export_brep_source::export(snapshot, Some(&row.id), &[], "en-US").unwrap();
        let semio_s_plugin_block_exchange::Publication::Inline(effects) = publication else { panic!("expected an inline BRep download") };
        let [semio_framework::kernel::Effect::DownloadMediaExport { filename, data, encoding, .. }] = effects.as_slice() else {
            panic!("expected one exact-source download");
        };
        assert_eq!(filename, "Panel.sbrep");
        let downloaded = match encoding.as_deref() {
            Some("base64") => semio_s_plugin_block_exchange::raw_bytes(&format!("data:application/octet-stream;base64,{data}")).ok().unwrap(),
            Some("utf-8") => data.as_bytes().to_vec(),
            other => panic!("unexpected BRep download encoding {other:?}"),
        };
        assert_eq!(downloaded, carrier);

    }).await;
    assert_eq!((phases.forward_rows.len(), phases.inverse_rows.len()), (1, 1));
}


#[test]
fn exact_brep_export_rejects_malformed_attachment_ranges() {
    let contract: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../🗄️stdio/🌉️brep/🧊️brep/🧪️tests/🔣️source-export.json")).unwrap();
    let pack = include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🖼️assets/🧊️solid/🎒️.pack.semio");
    let carrier = encode_source_carrier("BRep", Unit::Millimetre, Frame::ZUp, pack).unwrap();
    for row in contract["cases"].as_array().unwrap() {
        let label = row["label"].as_str().unwrap();
        let mut bytes = attached_glb_with(&carrier, |metadata| match label {
            "noExtension" => { metadata.as_object_mut().unwrap().remove("extensions"); }
            "undeclared" => metadata["extensionsUsed"] = serde_json::json!([]),
            "foreignBuffer" => metadata["bufferViews"][0]["buffer"] = 1.into(),
            "externalBuffer" => metadata["buffers"][0]["uri"] = "elsewhere.bin".into(),
            "pastExtent" => metadata["bufferViews"][0]["byteLength"] = (carrier.len() + 1).into(),
            _ => {}
        });
        if label == "truncated" { bytes.pop(); }
        if label == "repeatedDataChunk" {
            let bin = 20 + u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
            bytes.extend_from_within(bin..);
            let length = bytes.len() as u32;
            bytes[8..12].copy_from_slice(&length.to_le_bytes());
        }
        let result = semio_s_plugin_block_hubs::brep::source_carrier_from_glb(&bytes);
        match row["expected"].as_str().unwrap() {
            "exact" => {
                let (exact, source) = result.unwrap().unwrap();
                assert_eq!(exact, carrier);
                assert_eq!(source.pack, pack);
            }
            "absent" => assert!(result.unwrap().is_none(), "{label}"),
            "invalid" => assert!(result.is_err(), "{label}"),
            _ => panic!("unknown expected source export for {label}"),
        }
    }
}

#[test]
fn brep_export_keeps_the_selected_second_original_exact() {
    use semio_framework::kernel::Effect;
    use semio_s_plugin_block_exchange::{DERIVED_GLB_DATA_URL_PREFIX, Publication, publication, raw_bytes};

    let pack = include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🖼️assets/🧊️solid/🎒️.pack.semio");
    let mut snapshot = <crate::Block3dPlayApp as ArtifactEditor>::reference_birth().unwrap()().unwrap();
    snapshot.representations.clear();
    let mut originals = Vec::new();
    for (id, name) in [("panel", "Panel"), ("second", "PanelSecond")] {
        let carrier = encode_source_carrier(name, Unit::Millimetre, Frame::ZUp, pack).unwrap();
        let Publication::Inline(effects) = publication("derived.glb".into(), "glb", &attached_glb(&carrier), None).unwrap() else { panic!("inline preview"); };
        let [Effect::DownloadMediaExport { data, encoding, .. }] = effects.as_slice() else { panic!("preview body"); };
        assert_eq!(encoding.as_deref(), Some("base64"));
        snapshot.representations.push(BlockRepresentation {
            id: id.into(), name: name.into(), mesh_url: Some(format!("{DERIVED_GLB_DATA_URL_PREFIX}{data}")),
            tags: Vec::new(), lod: None, description: String::new(), attributes: Vec::new(),
        });
        originals.push(carrier);
    }
    let Publication::Refused(message) = crate::export_brep_source::export(&snapshot, None, &[], "en-US").unwrap() else { panic!("ambiguous originals refused"); };
    assert_eq!(message, "Select one representation with an original Semio BRep source to export.");
    let selected = vec!["surface:second".into()];
    let Publication::Inline(effects) = crate::export_brep_source::export(&snapshot, Some("panel"), &selected, "en-US").unwrap() else { panic!("selected original"); };
    let [Effect::DownloadMediaExport { filename, data, encoding, .. }] = effects.as_slice() else { panic!("exact source download"); };
    assert_eq!(filename, "PanelSecond.sbrep");
    assert_eq!(encoding.as_deref(), Some("base64"));
    let recovered = raw_bytes(&format!("data:application/octet-stream;base64,{data}")).unwrap();
    assert_eq!(recovered, originals[1]);
}

#[test]
fn brep_export_keeps_original_from_a_larger_imported_mesh() {
    use semio_framework::kernel::Effect;
    use semio_s_plugin_block_exchange::{DERIVED_GLB_MAXIMUM_BYTES, Publication, part_representation, raw_bytes};

    let law: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../🧪️tests/🧫️fixtures/🧊️brep-imported-mesh/🔣️.json")).unwrap();
    let pack = include_bytes!("../../../../../../../../../../../🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/🧊️brep/🖼️assets/🧊️solid/🎒️.pack.semio");
    let source_id = law["sourceId"].as_str().unwrap();
    let carrier = encode_source_carrier(source_id, Unit::Millimetre, Frame::ZUp, pack).unwrap();
    let positions: Vec<[f32; 3]> = serde_json::from_value(law["positions"].clone()).unwrap();
    let indices: Vec<u16> = serde_json::from_value(law["indices"].clone()).unwrap();
    let position_bytes = 12 * positions.len();
    let index_bytes = 2 * indices.len();
    let source_at = law["attachmentOffset"].as_u64().unwrap() as usize;
    let mut binary = Vec::new();
    for position in &positions {
        binary.extend(position.iter().flat_map(|axis| axis.to_le_bytes()));
    }
    binary.extend(indices.iter().flat_map(|index| index.to_le_bytes()));
    binary.resize(source_at, 0);
    binary.extend_from_slice(&carrier);
    let metadata = serde_json::json!({
        "asset": { "version": "2.0" },
        "extensionsUsed": ["SEMIO_brep"],
        "extensions": { "SEMIO_brep": { "bufferView": 2 } },
        "buffers": [{ "byteLength": binary.len() }],
        "bufferViews": [
            { "buffer": 0, "byteLength": position_bytes, "target": 34962 },
            { "buffer": 0, "byteOffset": position_bytes, "byteLength": index_bytes, "target": 34963 },
            { "buffer": 0, "byteOffset": source_at, "byteLength": carrier.len() }
        ],
        "accessors": [
            { "bufferView": 0, "componentType": 5126, "count": positions.len(), "type": "VEC3", "min": [0,0,0], "max": [1,1,0] },
            { "bufferView": 1, "componentType": 5123, "count": indices.len(), "type": "SCALAR", "min": [0], "max": [2] }
        ],
        "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 }, "indices": 1 }] }],
        "nodes": [{ "mesh": 0 }], "scenes": [{ "nodes": [0] }], "scene": 0
    });
    let glb = fixture_glb(&metadata, &binary);
    assert!(glb.len() > DERIVED_GLB_MAXIMUM_BYTES);
    let representation = part_representation("model.glb", &glb, &[]).unwrap_or_else(|_| panic!("model admission"));
    assert_eq!(raw_bytes(representation.mesh_url.as_deref().unwrap()).unwrap_or_default(), glb);
    let mut snapshot = <crate::Block3dPlayApp as ArtifactEditor>::reference_birth().unwrap()().unwrap();
    snapshot.representations = vec![representation];
    let Publication::Inline(effects) = crate::export_brep_source::export(&snapshot, None, &[], "en-US").unwrap() else { panic!("imported original"); };
    let [Effect::DownloadMediaExport { filename, data, encoding, .. }] = effects.as_slice() else { panic!("exact source download"); };
    assert_eq!(filename, "ImportedMesh.sbrep");
    assert_eq!(encoding.as_deref(), Some("base64"));
    assert_eq!(raw_bytes(&format!("data:application/octet-stream;base64,{data}")).unwrap_or_default(), carrier);
}

fn attached_glb(carrier: &[u8]) -> Vec<u8> {
    attached_glb_with(carrier, |_| ())
}

fn attached_glb_with(carrier: &[u8], edit: impl FnOnce(&mut serde_json::Value)) -> Vec<u8> {
    let mut metadata = serde_json::json!({
        "asset": { "version": "2.0" },
        "extensionsUsed": ["SEMIO_brep"],
        "extensions": { "SEMIO_brep": { "bufferView": 0 } },
        "buffers": [{ "byteLength": carrier.len() }],
        "bufferViews": [{ "buffer": 0, "byteLength": carrier.len() }]
    });
    edit(&mut metadata);
    fixture_glb(&metadata, carrier)
}

fn fixture_glb(metadata: &serde_json::Value, binary: &[u8]) -> Vec<u8> {
    let mut json = serde_json::to_vec(metadata).unwrap();
    json.resize(json.len().next_multiple_of(4), b' ');
    let bin_extent = binary.len().next_multiple_of(4);
    let extent = 28 + json.len() + bin_extent;
    let mut result = b"glTF".to_vec();
    for word in [2, extent as u32, json.len() as u32, 0x4e4f534a] {
        result.extend_from_slice(&word.to_le_bytes());
    }
    result.extend_from_slice(&json);
    for word in [bin_extent as u32, 0x004e4942] {
        result.extend_from_slice(&word.to_le_bytes());
    }
    result.extend_from_slice(binary);
    result.resize(extent, 0);
    result
}

fn recover_attachment(bytes: &[u8]) -> &[u8] {
    let json_extent = u32::from_le_bytes(bytes[12..16].try_into().unwrap()) as usize;
    let json: serde_json::Value = serde_json::from_slice(&bytes[20..20+json_extent]).unwrap();
    let view = json["extensions"]["SEMIO_brep"]["bufferView"].as_u64().unwrap() as usize;
    let extent = json["bufferViews"][view]["byteLength"].as_u64().unwrap() as usize;
    &bytes[28+json_extent..28+json_extent+extent]
}
