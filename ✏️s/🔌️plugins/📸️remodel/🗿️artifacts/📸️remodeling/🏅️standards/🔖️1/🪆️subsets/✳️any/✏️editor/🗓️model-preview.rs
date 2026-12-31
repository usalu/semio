//! 🗓️ Offers the Model window's visible photo planes to the shared preview worker.
use super::{model, RemodelingSnapshot, PREPARE_GALLERY_PREVIEW};
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactInstanceOperationOwnerHandle, ArtifactPendingView, ConfigView, Effect, NoConfig, RequestId, ViewModel};
use semio_s_artifact_remodel_remodeling_io::standards::v1::subsets::any::io::{remodeling_photo_plane_frames, REMODELING_VIEW_PHOTO_PLANES_MAX};
use semio_s_artifact_remodel_remodeling_thumbnail_staging::standards::v1::subsets::any::io::frames_cache::{ModelPreviewCache, PreviewClaim, PreviewDocumentStamp, PreviewOffer};

pub(super) fn pending_effects(owner: &ArtifactInstanceOperationOwnerHandle, doc: &ArtifactPendingView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, view: Option<&ViewModel>) -> Vec<Effect> {
    let Some(view) = view else { return Vec::new() };
    let version = doc.source_version();
    let stamp = PreviewDocumentStamp { generation: version.generation, revision: version.canonical_revision, provisional: doc.provisional_generation() };
    owner.with_mut::<ModelPreviewCache, _>(|cache| {
        let addressed = doc.window_config().and_then(|window| window.get::<model::windows::model::config::RemodelingModelWindowConfigOwner>().map(|state| (window, state)));
        let Some((window, state)) = addressed else { return Ok(Vec::new()) };
        let window_id = window.window_id;
        let revision = window.revision;
        if !cache.refresh_context(stamp, window_id, revision, view) || state.layers.photos == Some(false) { return Ok(Vec::new()); }
        let request = semio_plugin::WindowResourceRequests { window_id, body_key: model::windows::model::REMODELING_PLAY_BODY_MAIN, requests: &view.tree_windows };
        if !request.receives_content() { return Ok(Vec::new()); }
        let mut camera = [0u8; 256];
        let Some(selected) = cache.model_selection(stamp, window_id, revision) else { return Ok(Vec::new()) };
        let length = selected.len();
        camera[..length].copy_from_slice(selected.as_bytes());
        let selected = std::str::from_utf8(&camera[..length]).unwrap_or_default();
        let through = state.view.viewing && !selected.is_empty();
        let now = doc.observed_at_us();
        cache.refresh_unclaimed_offer(now);
        if !cache.needs_visible_candidates(stamp, window_id, revision) { return Ok(Vec::new()); }
        let mut candidates: [Option<(&str, &str)>; REMODELING_VIEW_PHOTO_PLANES_MAX] = [None; REMODELING_VIEW_PHOTO_PLANES_MAX];
        let mut count = 0;
        for frame in remodeling_photo_plane_frames(doc.snapshot, selected, through) {
            let Some(source) = doc.snapshot.assets.get(frame.asset_id).map(|asset| asset.child_id.as_str()) else { continue };
            let Some(content) = doc.snapshot.durable_artifacts.get(source) else { continue };
            if source.is_empty() || source.len() > 256 || frame.asset_id.is_empty() || frame.asset_id.len() > 256 || content.kind != "image" || !matches!(content.mime.as_deref(), Some("image/png" | "image/jpeg")) || content.chunks.is_empty() || candidates[..count].iter().flatten().any(|(_, existing)| *existing == source) { continue; }
            candidates[count] = Some((frame.asset_id, source));
            count += 1;
        }
        let visible = candidates.map(|entry| entry.map_or("", |(_, source)| source));
        let mut exhausted = true;
        for (asset, source) in candidates.into_iter().flatten() {
            let claim = PreviewClaim { window_id, source_id: source, document: stamp, request_epoch: revision };
            let offer = cache.offer(&claim, &visible[..count], now);
            if offer == PreviewOffer::Offered {
                let args = DslValue::object([("windowId".into(), DslValue::String(window_id.into())), ("windowKindId".into(), DslValue::String(model::windows::model::REMODELING_PLAY_WINDOW_MAIN.into())), ("assetId".into(), DslValue::String(asset.into()))]);
                return Ok(vec![Effect::DispatchAction { req: RequestId(106), action: PREPARE_GALLERY_PREVIEW.into(), args: Some(args), delay_ms: 0 }]);
            }
            exhausted &= matches!(offer, PreviewOffer::Ready | PreviewOffer::Attempted);
        }
        if exhausted { cache.mark_exhausted(stamp, window_id, revision); }
        Ok(Vec::new())
    }).unwrap_or_default()
}
