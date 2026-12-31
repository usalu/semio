//! 🖼️ Editor binding for the shared gallery preview worker.
use super::{RemodelingCommand, RemodelingPlayApp, PREPARE_GALLERY_PREVIEW, REMODELING_DOCUMENT_SCHEMA};
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::modes::{capture::windows::frames, model::windows::model};
use semio_s_artifact_remodel_remodeling_thumbnail_staging::standards::v1::subsets::any::io::gallery_job::GalleryPreviewAdapter;

pub(super) struct EditorGallery;
impl GalleryPreviewAdapter for EditorGallery {
    type App = semio_plugin::EditorApp<RemodelingPlayApp>;
    const TOOL_ID: &'static str = PREPARE_GALLERY_PREVIEW;
    fn address(command: &RemodelingCommand) -> Option<(&str, &str)> {
        let RemodelingCommand::PrepareGalleryPreview(payload) = command else { return None };
        Some((&payload.window_id, &payload.asset_id))
    }
    fn body_key(window: &semio_plugin::WindowConfigSnapshot) -> Option<&'static str> {
        if window.get::<frames::config::RemodelingFramesWindowConfigOwner>().is_some_and(|state| state.frame_cursor.stream_id.as_deref().is_none_or(|stream| stream == frames::SHEET_STREAM)) {
            return Some(frames::REMODELING_PLAY_BODY_FRAMES);
        }
        window.get::<model::config::RemodelingModelWindowConfigOwner>().filter(|state| state.layers.photos != Some(false)).map(|_| model::REMODELING_PLAY_BODY_MAIN)
    }
}
pub(super) type PhotoPreviewWork = semio_s_artifact_remodel_remodeling_thumbnail_staging::standards::v1::subsets::any::io::gallery_job::PhotoPreviewWork<EditorGallery>;

pub(super) fn contract() -> semio_framework::ToolExecutionContract {
    semio_framework::ToolExecutionContract::resumable(8192, 1, 65_536, 65_536, 7_500, 1, 1)
}

pub(super) struct GalleryPreviewFactory { keys: [semio_framework::ToolFactoryKey; 1] }
impl GalleryPreviewFactory {
    pub(super) fn new(controller: &str) -> Self { Self { keys: [semio_framework::ToolFactoryKey::new(controller, PREPARE_GALLERY_PREVIEW)] } }
}
impl semio_plugin::ToolJobFactory for GalleryPreviewFactory {
    type Payload = semio_plugin::retained_command::ArtifactRetainedCommandPayload<semio_plugin::EditorApp<super::RemodelingPlayApp>>;
    type Job = semio_plugin::retained_command::ArtifactRetainedCommandJob<semio_plugin::EditorApp<super::RemodelingPlayApp>>;
    fn keys(&self) -> &[semio_framework::ToolFactoryKey] { &self.keys }
    fn payload_schema_id(&self) -> &str { "remodeling.scene.tool-command.v1" }
    fn classification(&self) -> semio_plugin::InteractiveJobClassification { semio_plugin::InteractiveJobClassification::Migrated }
    fn execution_contract(&self) -> semio_framework::ToolExecutionContract { contract() }
    semio_plugin::retained_command::retained_command_factory_admission!(maximum_raw_bytes: 8192, checkpoint_resume: false);
}
impl semio_plugin::ArtifactOwnedToolJobFactory for GalleryPreviewFactory {
    type Owner = semio_plugin::EditorApp<super::RemodelingPlayApp>;
    const TOOL_IDS: &'static [&'static str] = &[PREPARE_GALLERY_PREVIEW];
    const DOCUMENT_SCHEMA: &'static str = REMODELING_DOCUMENT_SCHEMA;
    const PUBLICATION_CONTRACTS: &'static [semio_plugin::ArtifactToolPublicationContract] = &[
        semio_plugin::ArtifactToolPublicationContract { tool_id: PREPARE_GALLERY_PREVIEW, lanes: &[semio_plugin::ArtifactToolPublicationLane::HostOnly] },
    ];
}
