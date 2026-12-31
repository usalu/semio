//! 🗓️ Schedules original photo previews for the addressed Model window.

use super::{config, model, valid_preview_address, PREPARE_PHOTO_PREVIEW};
use model::preview_cache::{ModelPreviewCache, PreviewClaim, PreviewDocumentStamp, PreviewOffer};
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactInstanceOperationOwnerHandle, ArtifactPendingView, ConfigView, Effect, NoConfig, RequestId, ViewModel};
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{remodeling_photo_plane_frames, REMODELING_VIEW_PHOTO_PLANES_MAX};
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;

const PREPARE_PREVIEW_REQUEST: RequestId = RequestId(104);

fn original_source<'a>(scene: &'a RemodelingSnapshot, asset_id: &str) -> Option<&'a str> {
    let source = scene.assets.get(asset_id)?.child_id.as_str();
    let artifact = scene.durable_artifacts.get(source)?;
    if artifact.kind != "image" || !matches!(artifact.mime.as_deref(), Some("image/png" | "image/jpeg")) || artifact.chunks.is_empty() {
        return None;
    }
    Some(source)
}

/// 🧵️ Offers one visible source to the retained preview worker.
pub(super) fn pending_effects(
    owner: &ArtifactInstanceOperationOwnerHandle,
    doc: &ArtifactPendingView<'_, RemodelingSnapshot>,
    _cfg: &ConfigView<'_, NoConfig>,
    view: Option<&ViewModel>,
) -> Vec<Effect> {
    let Some(view) = view else { return Vec::new(); };
    let version = doc.source_version();
    let stamp = PreviewDocumentStamp { generation: version.generation, revision: version.canonical_revision, provisional: doc.provisional_generation() };
    owner.with_mut::<ModelPreviewCache, _>(|cache| {
        let addressed = doc.window_config().and_then(|window| window.get::<config::RemodelingViewerWindowConfigOwner>().map(|state| (window, state)));
        let Some((window, state)) = addressed else {
            cache.refresh_roster(stamp, view);
            return Ok(Vec::new());
        };
        let window_id = window.window_id;
        let revision = window.revision;
        if !valid_preview_address(window_id) { return Ok(Vec::new()); }
        if !cache.refresh_context(stamp, window_id, revision, view) || !state.show.photos { return Ok(Vec::new()); }
        let now_us = doc.observed_at_us();
        cache.refresh_unclaimed_offer(now_us);
        if !cache.needs_visible_candidates(stamp, window_id, revision) { return Ok(Vec::new()); }
        let mut supported = remodeling_photo_plane_frames(doc.snapshot, &state.show.selected_camera, state.show.viewing)
            .filter_map(|frame| {
                let asset_id = frame.asset_id;
                let source_id = original_source(doc.snapshot, asset_id)?;
                (valid_preview_address(asset_id) && valid_preview_address(source_id)).then_some((asset_id, source_id))
            });
        let candidates: [_; REMODELING_VIEW_PHOTO_PLANES_MAX] = std::array::from_fn(|_| supported.next());
        let visible = candidates.map(|entry| entry.map_or("", |(_, source)| source));
        let count = candidates.iter().flatten().count();
        let mut exhausted = true;
        for (asset_id, source_id) in candidates.into_iter().flatten() {
            let claim = PreviewClaim { window_id, source_id, document: stamp, request_epoch: revision };
            let offer = cache.offer(&claim, &visible[..count], now_us);
            if offer == PreviewOffer::Offered {
                let args = DslValue::object([
                    ("windowId".into(), DslValue::String(window_id.into())),
                    ("windowKindId".into(), DslValue::String(model::WINDOW_KIND_ID.into())),
                    ("assetId".into(), DslValue::String(asset_id.into())),
                ]);
                return Ok(vec![Effect::DispatchAction { req: PREPARE_PREVIEW_REQUEST, action: PREPARE_PHOTO_PREVIEW.into(), args: Some(args), delay_ms: 0 }]);
            }
            exhausted &= matches!(offer, PreviewOffer::Ready | PreviewOffer::Attempted);
        }
        if exhausted { cache.mark_exhausted(stamp, window_id, revision); }
        Ok(Vec::new())
    }).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::{committed_remodeling_asset_handle, thumbnail_binding_key, ByteBuffer, RemodelingDurableArtifact, ThumbnailBinding, ThumbnailBlob};

    #[test]
    fn saved_thumbnail_metadata_does_not_suppress_original_recovery() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("🧪️tests/🔬️unit/🖼️preview-recovery.json")).unwrap();
        let corrupt: Vec<u8> = fixture["corruptPng"].as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as u8).collect();
        for row in fixture["cases"].as_array().unwrap() {
            let mut scene = RemodelingSnapshot::default();
            scene.assets.cold_insert("frame".into(), committed_remodeling_asset_handle("frame", "source"));
            scene.durable_artifacts.cold_insert("source".into(), RemodelingDurableArtifact { kind: row["kind"].as_str().unwrap().into(), mime: Some(row["mime"].as_str().unwrap().into()), width: 1, height: 1, chunks: (0..row["chunks"].as_u64().unwrap()).map(|_| ByteBuffer::from_u8_slice(&[42])).collect() });
            if row["saved"].as_bool().unwrap() {
                let blob = ThumbnailBlob { content_id: "thumbnail".into(), mime: "image/png".into(), width: 1, height: 1, byte_length: corrupt.len() as u32, leaf_count: 1 };
                scene.durable_artifacts.cold_insert("thumbnail".into(), RemodelingDurableArtifact { kind: "image".into(), mime: Some("image/png".into()), width: 1, height: 1, chunks: vec![ByteBuffer::from_u8_slice(&corrupt)] });
                assert!(blob.within_limits());
                assert!(!semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::verify_thumbnail_encoded(&blob, &corrupt));
                scene.thumbnail_bindings.cold_insert(thumbnail_binding_key("source", "rgba-box-png-v1").unwrap(), ThumbnailBinding { source_content_id: "source".into(), recipe: "rgba-box-png-v1".into(), blob: Some(blob), failure: None });
            }
            assert_eq!(original_source(&scene, "frame").is_some(), row["expected"].as_bool().unwrap(), "{}", row["id"]);
        }
    }
}
