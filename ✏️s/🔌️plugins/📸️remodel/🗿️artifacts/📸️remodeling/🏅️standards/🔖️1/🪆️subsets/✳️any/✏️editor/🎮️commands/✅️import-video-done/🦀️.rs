//! ✅️ Remodeling play app commands — `import-video-done`: the host finished sampling a video; its provenance write commits
//! the importing window's streamed transaction (design §15).

use crate::editor::remodeling::commands::import_video_frame_payload::import_transaction;
use semio_s_artifact_remodel_remodeling_modes::editor::remodeling::transient::RemodelingWindowTransient;
use semio_plugin::{NoConfig, NoConfigMutation};
use semio_s_artifact_remodel_remodeling_mut_media::standards::v1::subsets::any::schema::mutations::replace_stream_source::replace_stream_source;
use semio_s_artifact_remodel_remodeling_mutations::standards::v1::subsets::any::schema::mutations::RemodelingMutation;
use semio_s_artifact_remodel_remodeling_schema::standards::v1::subsets::any::schema::video_codec_from_label;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::RemodelingSnapshot;
use semio_s_artifact_remodel_remodeling_model::standards::v1::subsets::any::schema::snapshot::VideoSource;
use crate::editor::remodeling::commands::import_video_bytes_payload::{refusal_notice, skipped_notice, VideoRefusal};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, ViewModel};
use semio_framework_value_derive::{FromValue, ToValue};

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "import-video-done")]
pub struct ImportVideoDone {
    pub name: String,
    pub duration_ms: f64,
    pub frame_count: u32,
    pub width: u32,
    pub height: u32,
    pub codec: String,
}

/// ✅️ Host-decoded video import finished, through the importing window's tool state `window`: writes `VideoSource`
/// provenance on the stream the import built and COMMITS its streamed transaction, so the whole import (every accepted
/// frame plus this final metadata write) is one edit, one history row, one undo step. An import that accepted no frame
/// ends with nothing to commit; a done for an import that already ended (aborted, or its stream gone) is dropped.
/// Undecodable ticks are reported through `view`: their count, or a failed import when none decoded.
pub fn handle_in_window(payload: &ImportVideoDone, doc: &ArtifactView<'_, RemodelingSnapshot>, window: &RemodelingWindowTransient, view: Option<&ViewModel>) -> Result<(Emit<RemodelingMutation, NoConfigMutation>, RemodelingWindowTransient), Fault> {
    let Some(import) = window.import.as_ref() else { return Ok((Emit::default(), window.clone())) };
    let notices = match import.undecodable == import.done && import.done > 0 {
        true => refusal_notice(&VideoRefusal::Undecodable, &payload.name, view),
        false => skipped_notice(import.undecodable, import.done, &payload.name, view),
    };
    let Some(stream_id) = import.stream_id.clone() else {
        return Ok((Emit { effects: notices, ..Default::default() }, RemodelingWindowTransient::default()));
    };
    if !doc.snapshot.streams.iter().any(|stream| stream.id == stream_id) {
        return Ok((Emit::default(), RemodelingWindowTransient::default()));
    }
    let source = VideoSource { name: payload.name.clone(), container: "unknown".into(), codec: video_codec_from_label(&payload.codec), duration_ms: payload.duration_ms, frame_count: payload.frame_count, width: payload.width, height: payload.height };
    let mut emit = Emit::commit_transaction(import_transaction(&stream_id), vec![replace_stream_source(stream_id, Some(source))]);
    emit.effects.extend(notices);
    Ok((emit, RemodelingWindowTransient::default()))
}

/// ✅️ A done dispatched without a window names no import: nothing to commit.
pub fn handle(payload: &ImportVideoDone, doc: &ArtifactView<'_, RemodelingSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<RemodelingMutation, NoConfigMutation>, Fault> {
    handle_in_window(payload, doc, &RemodelingWindowTransient::default(), None).map(|(emit, _)| emit)
}
