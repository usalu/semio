//! 🗓️ Schedules one source from the visible Frames gallery page.
use super::{capture, RemodelingSnapshot, PREPARE_GALLERY_PREVIEW};
use semio_framework_value::DslValue;
use semio_plugin::{ArtifactInstanceOperationOwnerHandle, ArtifactPendingView, ConfigView, Effect, NoConfig, RequestId, ViewModel};
use semio_s_artifact_remodel_remodeling_thumbnail_staging::standards::v1::subsets::any::io::frames_cache::{ModelPreviewCache, PreviewClaim, PreviewDocumentStamp, PreviewOffer};

pub(super) fn pending_effects(owner: &ArtifactInstanceOperationOwnerHandle, doc: &ArtifactPendingView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, view: Option<&ViewModel>) -> Vec<Effect> {
    let Some(view) = view else { return Vec::new() };
    let version = doc.source_version();
    let stamp = PreviewDocumentStamp { generation: version.generation, revision: version.canonical_revision, provisional: doc.provisional_generation() };
    owner.with_mut::<ModelPreviewCache, _>(|cache| {
        let addressed = doc.window_config().and_then(|window| window.get::<capture::windows::frames::config::RemodelingFramesWindowConfigOwner>().map(|state| (window, state)));
        let Some((window, state)) = addressed else { cache.refresh_roster(stamp, view); return Ok(Vec::new()) };
        let window_id = window.window_id;
        let revision = window.revision;
        if !cache.refresh_context(stamp, window_id, revision, view) { return Ok(Vec::new()); }
        if state.frame_cursor.stream_id.as_deref().is_some_and(|stream| stream != capture::windows::frames::SHEET_STREAM) { return Ok(Vec::new()); }
        let request = semio_plugin::WindowResourceRequests { window_id, body_key: capture::windows::frames::REMODELING_PLAY_BODY_FRAMES, requests: &view.tree_windows };
        if !request.receives_content() { return Ok(Vec::new()); }
        let now = doc.observed_at_us();
        cache.refresh_unclaimed_offer(now);
        if !cache.needs_visible_candidates(stamp, window_id, revision) { return Ok(Vec::new()); }
        let mut candidates: [Option<(&str, &str)>; 24] = [None; 24];
        let mut count = 0;
        for (_, _, frame) in capture::windows::frames::sheet_page_frames(doc.snapshot, &state.frame_cursor) {
            let Some(source) = doc.snapshot.assets.get(&frame.asset_id).map(|asset| asset.child_id.as_str()) else { continue };
            let Some(content) = doc.snapshot.durable_artifacts.get(source) else { continue };
            if source.is_empty() || source.len() > 256 || frame.asset_id.is_empty() || frame.asset_id.len() > 256 || content.kind != "image" || !matches!(content.mime.as_deref(), Some("image/png" | "image/jpeg")) || content.chunks.is_empty() || candidates[..count].iter().flatten().any(|(_, existing)| *existing == source) { continue; }
            candidates[count] = Some((&frame.asset_id, source));
            count += 1;
        }
        let visible: [&str; 24] = candidates.map(|entry| entry.map_or("", |(_, source)| source));
        let mut exhausted = true;
        for (asset, source) in candidates.into_iter().flatten() {
            let claim = PreviewClaim { window_id, source_id: source, document: stamp, request_epoch: revision };
            let offer = cache.offer(&claim, &visible[..count], now);
            if offer == PreviewOffer::Offered {
                let args = DslValue::object([("windowId".into(), DslValue::String(window_id.into())), ("windowKindId".into(), DslValue::String(capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES.into())), ("assetId".into(), DslValue::String(asset.into()))]);
                return Ok(vec![Effect::DispatchAction { req: RequestId(105), action: PREPARE_GALLERY_PREVIEW.into(), args: Some(args), delay_ms: 0 }]);
            }
            exhausted &= matches!(offer, PreviewOffer::Ready | PreviewOffer::Attempted);
        }
        if exhausted { cache.mark_exhausted(stamp, window_id, revision); }
        Ok(Vec::new())
    }).unwrap_or_default()
}
