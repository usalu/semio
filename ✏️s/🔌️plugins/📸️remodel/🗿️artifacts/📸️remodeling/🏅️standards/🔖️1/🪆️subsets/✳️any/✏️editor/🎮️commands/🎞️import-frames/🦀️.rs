//! 🐚️ 🐚️ Remodeling play app commands command — `import-frames`.

use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_plugin::{ArtifactView, ConfigView, Effect, Emit, Fault};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Constants
/// 📥️ The drop zone's accepted extensions: still-image formats, every container the `video` engine topic file can probe
/// (an undecodable codec still records provenance), depth maps and the pose files of COLMAP, NeRF and CSV.
pub const REMODELING_MEDIA_ACCEPT: &str = "image/png,image/jpeg,video/mp4,video/quicktime,video/webm,video/x-msvideo,.png,.jpg,.jpeg,.mp4,.mov,.webm,.avi,.pfm,.exr,.json,.csv,.txt,.bin";
pub const REMODELING_VIDEO_ACCEPT: &str = "video/mp4,video/quicktime,video/webm,video/x-msvideo,.mp4,.mov,.webm,.avi";
//#endregion 🔖️Constants

//#region 🔖️ImportFrames
//#endregion 🔖️ImportFrames

//#region 🔖️ImportVideo
//#endregion 🔖️ImportVideo

//#region 🔖️ExportQcReport
//#endregion 🔖️ExportQcReport

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-frames")]
pub struct ImportFrames {}

/// 🖼️ Asks the host for stills and videos. `videoImport` has a host with a media decoder sample each picked video
/// exactly as `import-video` does; a host without one hands every file to `importFramePayload`.
pub fn handle(_payload: &ImportFrames, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    let ingest = &doc.snapshot.params.ingest;
    let video = semio_plugin::dsl_value!({
        "videoImport": {
            "frameAction": "importVideoFramePayload",
            "doneAction": "importVideoDone",
            "fallbackAction": "importVideoBytesPayload",
            "sampleStride": ingest.frame_sample_stride,
            "maxFrames": ingest.max_frames,
            "maxLongEdgePx": ingest.downscale_long_edge_px,
            "fpsHint": 0.0
        }
    });
    Ok(Emit::effect(Effect::RequestFileOpen { max_file_bytes: None, req: semio_plugin::RequestId(117), accept: REMODELING_MEDIA_ACCEPT.into(), read_as: Some("dataUrl".into()), import_action: "importFramePayload".into(), multiple: true, args: Some(video) }))
}

//#region 🧪️Tests
//#endregion 🧪️Tests
