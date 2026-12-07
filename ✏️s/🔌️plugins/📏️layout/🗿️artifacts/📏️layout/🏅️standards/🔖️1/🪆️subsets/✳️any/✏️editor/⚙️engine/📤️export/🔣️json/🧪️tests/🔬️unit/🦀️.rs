//! 🧪️ Unit laws of the layout export JSON cursors: the typed writer against an independent serde oracle and the credit bound of the dynamic validator.

use super::json_validation::JSON_INPUT_BYTES_PER_UNIT;
use super::*;

#[test]
fn typed_document_json_matches_serde_and_every_write_is_credit_bounded() {
    use semio_framework_artifact_reference::io::text::artifact_reference::ArtifactReferenceText as _;

    let mut snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    snapshot.name = "\u{1f642}\n".repeat(MAX_LAYOUT_EXPORT_STRING_BYTES / 5);
    snapshot.background_drawing =
        Some(semio_s_artifact_layout_layout_model::LayoutDrawingMember { handle: store::os_store::artifact_child::ArtifactChild::new("drawing-child".into(), semio_framework_artifact_reference::ArtifactRef { artifact_id: "document".into(), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: "s.draw.drawing".into(), standard: "1".into(), subset: "*".into() } }) });
    snapshot.referenced_model = Some(store::ArtifactLink { target: semio_framework_artifact_reference::ArtifactRef::parse_uri("document!s.stdio.semio@v1/model").expect("model reference"), pin: store::LinkPin::Head, role: "model".into() });
    let expected: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&snapshot)).expect("independent document JSON oracle");
    let mut cursor = TypedJsonCursor::document();
    let mut actual = Vec::new();
    loop {
        let (bytes, done) = cursor.advance(&snapshot).expect("typed JSON step");
        assert!(bytes.len() <= JSON_OUTPUT_BYTES_PER_UNIT);
        actual.extend_from_slice(&bytes);
        if done {
            break;
        }
    }
    assert_eq!(serde_json::from_slice::<serde_json::Value>(&actual).expect("independent bounded JSON oracle"), expected);
}

#[test]
fn dynamic_json_validation_never_scans_more_than_its_input_credit() {
    let text = format!("[{}]", std::iter::repeat_n("null", MAX_LAYOUT_EXPORT_JSON_NODES - 1).collect::<Vec<_>>().join(","));
    let mut cursor = JsonValidationCursor::new(&text, true).expect("validator");
    loop {
        let before = cursor.byte_cursor;
        let done = cursor.advance(&text).expect("bounded validation step");
        assert!(cursor.byte_cursor - before <= JSON_INPUT_BYTES_PER_UNIT);
        if done {
            break;
        }
    }
}

#[test]
fn drawing_member_json_matches_reference_wire_and_preserves_partial_stop_sources(){
 use semio_framework_value::FromValue;
 use semio_s_artifact_layout_layout_model::{LayoutDrawingMember,DrawingSourceAddress,drawing_member_at};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("member.json")).unwrap();
 for row in fixture["cases"].as_array().unwrap(){
  let source=if row["source"]["kind"]=="document"{DrawingSourceAddress::Document}else{DrawingSourceAddress::Page(row["source"]["index"].as_u64().unwrap()as usize)};
  let member=LayoutDrawingMember::from_value(semio_framework_value::DslValue::from(row["member"].clone())).unwrap();
  let mut snapshot=semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
  match source{DrawingSourceAddress::Document=>snapshot.background_drawing=Some(member),DrawingSourceAddress::Page(index)=>snapshot.pages[index].background_drawing=Some(member)}
  let original=snapshot.clone();
  let handle=&drawing_member_at(&snapshot,source).unwrap().unwrap().handle;
  let identities=(handle.child_id.as_ptr(),handle.target.artifact_id.as_ptr());
  for cut in fixture["partialStopAfter"].as_array().unwrap(){
   let mut cursor=ChildJsonCursor::new(source);
   assert!(cursor.owned_bytes()>0);
   for _ in 0..cut.as_u64().unwrap(){let(bytes,done)=cursor.advance(&snapshot).unwrap();assert!(bytes.len()<=JSON_OUTPUT_BYTES_PER_UNIT);if done{break}}
   assert_eq!(snapshot,original);
   drop(cursor);
   assert_eq!(snapshot,original);
  }
  let mut cursor=ChildJsonCursor::new(source);let mut bytes=Vec::new();
  loop{let(chunk,done)=cursor.advance(&snapshot).unwrap();assert!(chunk.len()<=JSON_OUTPUT_BYTES_PER_UNIT);bytes.extend(chunk);if done{break}}
  let actual:serde_json::Value=serde_json::from_slice(&bytes).unwrap();
  let reference=serde_json::to_vec(&row["expectedWire"]).unwrap();
  assert_eq!(actual,serde_json::from_slice::<serde_json::Value>(&reference).unwrap());
  assert!(actual.get("content").is_none());
  let handle=&drawing_member_at(&snapshot,source).unwrap().unwrap().handle;
  assert_eq!((handle.child_id.as_ptr(),handle.target.artifact_id.as_ptr()),identities);
  let expected:serde_json::Value=serde_json::from_str(&semio_framework_pack_json::to_json_string(&snapshot)).unwrap();
  let mut document=TypedJsonCursor::document();let mut output=Vec::new();
  loop{let(chunk,done)=document.advance(&snapshot).unwrap();assert!(chunk.len()<=JSON_OUTPUT_BYTES_PER_UNIT);output.extend(chunk);if done{break}}
  assert_eq!(serde_json::from_slice::<serde_json::Value>(&output).unwrap(),expected);
  assert_eq!(snapshot,original);
 }
}
#[test]
fn drawing_member_json_refuses_inline_content_and_unavailable_sources(){
 use semio_framework_value::FromValue;
 use semio_s_artifact_layout_layout_model::{LayoutDrawingMember,DrawingSourceAddress};
 let fixture:serde_json::Value=serde_json::from_str(include_str!("member.json")).unwrap();
 for row in fixture["invalidMembers"].as_array().unwrap(){assert!(LayoutDrawingMember::from_value(semio_framework_value::DslValue::from(row["value"].clone())).is_err());}
 let snapshot=semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();let original=snapshot.clone();
 for row in fixture["invalidSources"].as_array().unwrap(){
  let source=if row["kind"]=="document"{DrawingSourceAddress::Document}else{DrawingSourceAddress::Page(row["index"].as_u64().unwrap()as usize)};
  let mut cursor=ChildJsonCursor::new(source);
  loop{match cursor.advance(&snapshot){Err(_)=>break,Ok((bytes,done))=>{assert!(bytes.len()<=JSON_OUTPUT_BYTES_PER_UNIT);assert!(!done,"an unavailable member cannot complete a reference");}}}
  assert_eq!(snapshot,original);
 }
}

#[test]
fn package_manifest_preserves_declared_hashes_and_leaves_unknown_hashes_null() {
    use semio_s_artifact_layout_layout_model::ImageLink;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("manifest-links.json")).unwrap();
    let mut snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    snapshot.links = fixture["inputs"].as_array().unwrap().iter().map(|link| ImageLink {
        id: link["id"].as_str().unwrap().into(),
        path: link["path"].as_str().unwrap().into(),
        hash: link["hash"].as_str().unwrap().into(),
        state: link["state"].as_str().map(String::from),
        width: 0,
        height: 0,
        dpi: 0,
        color_profile: None,
        proxy_data_url: None,
        artifact_kind: String::new(),
        artifact_ref: String::new(),
    }).collect();
    let mut manifest = TypedJsonCursor::manifest();
    let mut bytes = Vec::new();
    loop {
        let (chunk, done) = manifest.advance(&snapshot).unwrap();
        assert!(chunk.len() <= JSON_OUTPUT_BYTES_PER_UNIT);
        bytes.extend(chunk);
        if done { break; }
    }
    let output: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(output["links"], fixture["expected"]);

    for candidate in fixture["nativeSourceCases"].as_array().unwrap() {
        let index = candidate["index"].as_u64().unwrap() as usize;
        let mut candidate_snapshot = snapshot.clone();
        candidate_snapshot.links[index].artifact_ref = candidate["reference"].as_str().unwrap().into();
        if let Some(hash) = candidate["hash"].as_str() { candidate_snapshot.links[index].hash = hash.into(); }
        let mut manifest = TypedJsonCursor::manifest();
        let result = loop {
            match manifest.advance(&candidate_snapshot) {
                Ok((_, true)) => break Ok(()),
                Ok(_) => {}
                Err(error) => break Err(error),
            }
        };
        if candidate["blockedWithoutMember"] == true {
            assert_eq!(result.unwrap_err(), PACKAGE_ORIGINAL_SOURCE_UNAVAILABLE);
        } else {
            result.unwrap();
        }
    }

    use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller};
    use semio_framework_value::RetainedCloneGrant;
    use semio_s_artifact_layout_layout_engine_export_primitives::{
        crc32_update, output::{ChunkRope, OutputWork}, zip::{self, PackageMember, ZipAssetState, ZipState},
    };

    let asset: Vec<u8> = serde_json::from_value(fixture["payload"].clone()).unwrap();
    let digest = fixture["digest"].as_str().unwrap();
    let source_sha = std::array::from_fn(|index| u8::from_str_radix(&digest[2 * index..2 * index + 2], 16).unwrap());
    let grant = RetainedCloneGrant { maximum_items: 1024, maximum_copy_bytes: 65536, maximum_capacity_bytes: 65536, maximum_release_bytes: 65536, maximum_depth: 64 };
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(2242), Generation(1), grant, semio_framework_job::default_now_us, u64::MAX, 1 << 20);
    caller.retain_dispatch().unwrap();
    let mut output = ChunkRope::new();
    let mut metadata = ZipState::default();
    let mut archive = ZipAssetState::default();
    while !output.has_room(512) {
        caller.turn(grant, |cx| {
            let (step, work) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| output.prepare_one(512, effect))?.expect("manifest fixture output");
            cx.consume_work(work);
            cx.consume_retained(step?.progress())?;
            Ok(())
        }).unwrap();
    }
    let entry = caller.turn(grant, |cx| {
        let grant = cx.retained_grant();
        let mut output_work = OutputWork::new(grant);
        let (entry, performed) = cx.with_original_source_effect(grant, |_, effect| {
            assert!(effect.performed(1).unwrap());
            for member in [PackageMember::Document, PackageMember::Preflight] {
                assert!(zip::begin(&mut metadata, &mut output, member, &mut output_work).unwrap());
                assert!(zip::finish(&mut metadata, &mut output, &mut output_work).unwrap());
            }
            assert!(zip::asset_begin(&mut archive, &metadata, &mut output, source_sha, crc32_update(0, &asset), asset.len() as u32, &mut output_work).unwrap());
            assert!(zip::asset_data(&mut archive, &mut output, &asset, &mut output_work).unwrap());
            zip::asset_finish(&mut archive, &mut output, &mut output_work).unwrap().expect("verified member")
        })?.expect("manifest fixture asset work");
        cx.consume_work(performed);
        cx.consume_retained(output_work.receipt())?;
        Ok(entry)
    }).unwrap();

    for candidate in fixture["nativeSourceCases"].as_array().unwrap() {
        let index = candidate["index"].as_u64().unwrap() as usize;
        snapshot.links[index].artifact_ref = candidate["reference"].as_str().unwrap().into();
    }
    let mut manifest = TypedJsonCursor::manifest();
    let mut bytes = Vec::new();
    loop {
        let (chunk, done) = manifest.advance_with_archive(&snapshot, &|index| (index < 2).then_some(entry)).unwrap();
        assert!(chunk.len() <= JSON_OUTPUT_BYTES_PER_UNIT);
        bytes.extend(chunk);
        if done { break; }
    }
    let output_manifest: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(output_manifest["links"], fixture["archived"]);

    while !output.terminal_is_empty() {
        caller.turn(grant, |cx| {
            let (step, work) = cx.with_original_source_effect(cx.retained_grant(), |_, effect| output.close_one(effect))?.expect("manifest fixture close");
            cx.consume_work(work);
            cx.consume_retained(step?.progress())?;
            Ok(())
        }).unwrap();
    }
    caller.retire(grant);
}

#[test]
fn typed_document_json_preserves_native_link_identity_and_optional_fields() {
    use semio_s_artifact_layout_layout_model::ImageLink;

    let fixture: serde_json::Value = serde_json::from_str(include_str!("image-link-identity.json")).unwrap();
    let mut snapshot = semio_s_artifact_layout_layout_model::io::text::snapshot::snapshot_wire_codec::default_document();
    snapshot.links = fixture["cases"].as_array().unwrap().iter().map(|link| ImageLink {
        id: link["id"].as_str().unwrap().into(),
        path: String::new(),
        hash: String::new(),
        state: None,
        width: 0,
        height: 0,
        dpi: 72,
        color_profile: None,
        proxy_data_url: link["proxyDataUrl"].as_str().map(String::from),
        artifact_kind: link["artifactKind"].as_str().unwrap().into(),
        artifact_ref: link["artifactRef"].as_str().unwrap().into(),
    }).collect();
    let expected_json: serde_json::Value = serde_json::from_str(&semio_framework_pack_json::to_json_string(&snapshot)).unwrap();
    let mut cursor = TypedJsonCursor::document();
    let mut bytes = Vec::new();
    loop {
        let (chunk, done) = cursor.advance(&snapshot).unwrap();
        assert!(chunk.len() <= JSON_OUTPUT_BYTES_PER_UNIT);
        bytes.extend(chunk);
        if done { break; }
    }
    let actual: serde_json::Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(actual["links"], expected_json["links"]);
    for (row, expected) in actual["links"].as_array().unwrap().iter().zip(fixture["expected"].as_array().unwrap()) {
        for key in ["id", "artifactKind", "artifactRef", "proxyDataUrl"] {
            assert_eq!(row.get(key), expected.get(key), "field {key}");
        }
    }
}
