//! 🎞️ Layout mutations for the retained import worker.
use super::*;

#[path = "📎️committed-image.rs"]
mod committed_image;

pub(super) const LAYOUT_IMPORT_TOOL_ID: &str = "import-media";
pub(super) struct LayoutImportAdapter;
pub(super) type LayoutImportJob = semio_s_artifact_layout_layout_import_work::ImportJob<EditorApp<LayoutPlayApp>, LayoutImportAdapter>;

impl semio_s_artifact_layout_layout_import_work::ImportAdapter<EditorApp<LayoutPlayApp>> for LayoutImportAdapter {
    fn decode(request: &ArtifactReservedToolJobRequest<EditorApp<LayoutPlayApp>>) -> Result<Vec<LayoutMutation>, &'static str> {
        let Some(ArtifactReservedToolInput::Media { port, media }) = request.input.as_ref() else { return Err("layout import lost its original media owner") };
        if port != "fields:in" { return Err("layout import only implements fields:in") }
        let doc = ArtifactView::new(request.snapshot.as_ref(), request.history.as_ref());
        LayoutPlayApp::import_media(port, media, &doc).map(|emit| emit.artifact_mutations).map_err(|_| "layout import media decode refused")
    }

    fn committed_image(request: &ArtifactReservedToolJobRequest<EditorApp<LayoutPlayApp>>, target: [u64; 8], hash: [u8; 32], media_type: &str, width: u32, height: u32) -> Result<Vec<LayoutMutation>, &'static str> {
        committed_image::committed_image_mutations(request, target, hash, media_type, width, height)
    }
}
