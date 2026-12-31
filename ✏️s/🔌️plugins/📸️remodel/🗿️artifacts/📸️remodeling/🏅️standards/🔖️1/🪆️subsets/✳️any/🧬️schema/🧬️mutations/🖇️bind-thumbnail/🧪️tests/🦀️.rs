use super::*;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{committed_remodeling_asset_handle, ByteBuffer, RemodelingContentDigest, RemodelingContentKind, RemodelingDurableArtifact, RemodelingSnapshot, ThumbnailBlob, THUMBNAIL_RECIPE};

fn scene(source: Option<&str>, binding: &ThumbnailBinding, existing: &str, content: &str) -> RemodelingSnapshot {
    let mut scene = RemodelingSnapshot::default();
    if let Some(source) = source {
        scene.assets.cold_insert("frame".into(), committed_remodeling_asset_handle("frame", source));
        scene.durable_artifacts.cold_insert(source.into(), RemodelingDurableArtifact { kind: "image".into(), ..Default::default() });
    }
    if existing != "none" {
        let mut old = binding.clone();
        if existing == "other" { old.failure = Some("different".into()); }
        let key = thumbnail_binding_key(&old.source_content_id, &old.recipe).unwrap();
        scene.thumbnail_bindings.cold_insert(key, old);
    }
    if content == "valid" || content == "tampered" {
        let blob = binding.blob.as_ref().unwrap();
        let data = if content == "valid" { b"thumbnail".as_slice() } else { b"tamper".as_slice() };
        scene.durable_artifacts.cold_insert(blob.content_id.clone(), RemodelingDurableArtifact { kind: "image".into(), mime: Some(blob.mime.clone()), width: blob.width, height: blob.height, chunks: vec![ByteBuffer::from_u8_slice(data)] });
    }
    scene
}

#[test]
fn guarded_binding_matches_language_neutral_vectors() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("🧫️cases.json")).unwrap();
    let mut digest = RemodelingContentDigest::default(); digest.record(b"thumbnail");
    for row in fixture["cases"].as_array().unwrap() {
        let content = row["content"].as_str().unwrap();
        let recipe = row["recipe"].as_str().unwrap_or(THUMBNAIL_RECIPE);
        let blob = ThumbnailBlob { content_id: digest.content_id(RemodelingContentKind::Image), mime: "image/png".into(), width: 1, height: 1, byte_length: 9, leaf_count: 1 };
        let binding = ThumbnailBinding { source_content_id: "source-a".into(), recipe: recipe.into(), blob: (content != "failure").then_some(blob), failure: (content == "failure").then(|| "decode-failed".into()) };
        let source = match row["source"].as_str().unwrap() { "matching" => Some("source-a"), "replaced" => Some("source-b"), _ => None };
        let base = scene(source, &binding, row["existing"].as_str().unwrap(), content);
        let actual = classify(&BindThumbnail { asset_id: "frame".into(), binding }, &base);
        assert_eq!(actual.name(), row["expected"].as_str().unwrap(), "{}", row["id"]);
    }
}

#[test]
fn bind_unbind_inverse_preserves_other_content_and_detects_conflicts() {
    use protocol::ColdMutationDiff;
    let binding = ThumbnailBinding { source_content_id: "source-a".into(), recipe: THUMBNAIL_RECIPE.into(), blob: None, failure: Some("decode-failed".into()) };
    let base = scene(Some("source-a"), &binding, "none", "failure");
    let payload = BindThumbnail { asset_id: "frame".into(), binding: binding.clone() };
    let diff = super::super::diff::diff(&payload, &base);
    let inverse: Vec<UnbindThumbnail> = super::super::inverse::inverse(&payload, &base).unwrap();
    assert_eq!(inverse.len(), 1);
    let mut after = base.clone();
    protocol::apply_diff_cold_into(diff.diff(), &mut after).unwrap();
    assert!(super::super::inverse::inverse::<UnbindThumbnail>(&payload, &after).unwrap().is_empty());
    let mut stale = after.clone();
    stale.assets.cold_insert("frame".into(), committed_remodeling_asset_handle("frame", "source-b"));
    let refused = crate::standards::v1::subsets::any::schema::mutations::unbind_thumbnail::diff::diff(&inverse[0], &stale);
    assert!(refused.messages().iter().any(|message| matches!(message.level, semio_framework_diagnostic::Severity::Error | semio_framework_diagnostic::Severity::Fatal)));
    let redo: Vec<BindThumbnail> = crate::standards::v1::subsets::any::schema::mutations::unbind_thumbnail::inverse::inverse(&inverse[0], &after).unwrap();
    assert_eq!(redo.len(), 1);
    let bound = after.clone();
    let removal = crate::standards::v1::subsets::any::schema::mutations::unbind_thumbnail::diff::diff(&inverse[0], &after);
    protocol::apply_diff_cold_into(removal.diff(), &mut after).unwrap();
    let restore = super::super::diff::diff(&redo[0], &after);
    let mut redone = after.clone();
    protocol::apply_diff_cold_into(restore.diff(), &mut redone).unwrap();
    assert_eq!(redone.thumbnail_bindings, bound.thumbnail_bindings);
    assert_eq!(after.thumbnail_bindings, base.thumbnail_bindings);
    assert_eq!(after.durable_artifacts, base.durable_artifacts);
    assert!(super::super::inverse::inverse::<UnbindThumbnail>(&payload, &after).unwrap().len() == 1);
}

#[test]
fn incrementally_admitted_png_binds_the_exact_staged_leaves() {
    use protocol::ColdMutationDiff;
    use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{ThumbnailAdmission, ThumbnailAdmissionProgress};
    let mut bytes = Vec::new();
    { let mut encoder = png::Encoder::new(&mut bytes, 1, 1); encoder.set_color(png::ColorType::Rgba); encoder.set_depth(png::BitDepth::Eight); let mut writer = encoder.write_header().unwrap(); writer.write_image_data(&[3, 5, 7, 255]).unwrap(); }
    let mut admission = ThumbnailAdmission::new("source-a", THUMBNAIL_RECIPE, "image/png", 1, 1, bytes.clone()).unwrap();
    let prepared = loop { match admission.advance(16) {
        ThumbnailAdmissionProgress::Working => {},
        ThumbnailAdmissionProgress::Complete(result) => break result,
        ThumbnailAdmissionProgress::Failed(error) => panic!("admission: {error:?}"),
    }};
    let mut base = scene(Some("source-a"), &prepared.binding, "none", "failure");
    let blob = prepared.binding.blob.as_ref().unwrap();
    base.durable_artifacts.cold_insert(blob.content_id.clone(), RemodelingDurableArtifact { kind: "image".into(), mime: Some(blob.mime.clone()), width: blob.width, height: blob.height, chunks: prepared.chunks });
    let payload = BindThumbnail { asset_id: "frame".into(), binding: prepared.binding };
    let diff = super::super::diff::diff(&payload, &base);
    let inverse: Vec<UnbindThumbnail> = super::super::inverse::inverse(&payload, &base).unwrap();
    assert_eq!(inverse.len(), 1);
    let mut after = base.clone();
    protocol::apply_diff_cold_into(diff.diff(), &mut after).unwrap();
    let found = semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::find_asset_thumbnail_binding(&after, &after.thumbnail_bindings, "frame", THUMBNAIL_RECIPE).unwrap();
    let stored = read_thumbnail_blob(&after.durable_artifacts, found.blob.as_ref().unwrap()).unwrap();
    assert_eq!(stored, bytes);
    let mut decoder = png::Decoder::new(std::io::Cursor::new(stored)).read_info().unwrap();
    let mut pixels = vec![0; decoder.output_buffer_size()];
    let info = decoder.next_frame(&mut pixels).unwrap();
    assert_eq!(&pixels[..info.buffer_size()], &[3, 5, 7, 255]);
    let undo = crate::standards::v1::subsets::any::schema::mutations::unbind_thumbnail::diff::diff(&inverse[0], &after);
    protocol::apply_diff_cold_into(undo.diff(), &mut after).unwrap();
    assert_eq!(after.thumbnail_bindings, base.thumbnail_bindings);
    assert_eq!(after.durable_artifacts, base.durable_artifacts);
}
