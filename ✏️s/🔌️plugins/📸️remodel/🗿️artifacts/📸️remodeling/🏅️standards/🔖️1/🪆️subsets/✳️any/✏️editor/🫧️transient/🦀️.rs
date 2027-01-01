//! 🫧️ Ephemeral local-only state of ONE exact Remodeling window: the streamed import in flight (design §15, ticket
//! 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING). An import spans one dispatch per picked file or decoded video frame, so its
//! tool state lives here between them, in the window whose dispatch started it: the stream its first decodable tick
//! minted and its progress. A tick arriving after its import ended — committed, aborted, or aborted from another window —
//! is dropped, and the window's closing aborts its import with zero trace. Tool state is never config and never history;
//! only the committed import edit is.

use crate::editor::remodeling::modes::{analyze, capture, model};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️State
/// 📥️ One streamed import in flight: the stream its first decodable tick minted (`None` before), those further cameras got, the frames stored, the ticks seen, the
/// ticks the host announced (`0`: unknown, a decoded video), the ticks whose frame did not decode and the picked files that gave no frame with the first one's name, the sharpness scores of the last admitted frames, whether a reduced photo was already reported and the blur
/// gate compares the next one against (at most the engine's `BLUR_GATE_ROLLING_WINDOW`, so a tick never re-decodes a stored frame).
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct RemodelingImport {
    pub stream_id: Option<String>,
    pub done: u32,
    pub total: u32,
    pub undecodable: u32,
    pub rolling_scores: Vec<f32>,
    pub reduction_reported: bool,
    pub skipped: u32,
    pub first_skipped: Option<String>,
    pub other_streams: Vec<String>,
    pub frames: u32,
    /// 🔑️ The id of the first stream, minted at the first tick: it keys the transaction even while only sidecars arrived.
    pub reserved_stream_id: Option<String>,
    pub rasters: Vec<ImportRaster>,
    pub sidecars: Vec<ImportSidecar>,
}

/// 🥽️ A depth, confidence or mask raster an import has stored and not yet matched to a frame; `default_scale` marks a
/// 16-bit depth file whose unit the file itself does not state.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct ImportRaster {
    pub file_name: String,
    pub asset_id: String,
    pub width: u32,
    pub height: u32,
    pub metres_per_unit: f64,
    pub default_scale: bool,
}

/// 🗒️ A pose file of an import, kept until every file arrived: COLMAP splits one set over two files.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct ImportSidecar {
    pub file_name: String,
    pub data: String,
}

/// 🫧️ A Remodeling window's transient partition: its import in flight, `None` at rest.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct RemodelingWindowTransient {
    pub import: Option<RemodelingImport>,
}

semio_framework_value::artifact_retire_struct!(RemodelingImport { stream_id, done, total, undecodable, rolling_scores, reduction_reported, skipped, first_skipped, other_streams, frames, reserved_stream_id, rasters, sidecars });
semio_framework_value::artifact_retire_struct!(ImportRaster { file_name, asset_id, width, height, metres_per_unit, default_scale });
semio_framework_value::artifact_retire_struct!(ImportSidecar { file_name, data });
semio_framework_value::artifact_retire_struct!(RemodelingWindowTransient { import });
//#endregion 🔖️State

//#region 🔖️Owner
semio_plugin::transient_root! {
    state: RemodelingWindowTransient,
    mutation: RemodelingWindowTransientMutation,
    diff: RemodelingWindowTransientDiff,
    owner: "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient",
    kind: "set-window-transient",
    display_name: "Set Remodeling Window Transient",
    payload_schema: "remodeling.windowtransient",
    envelope: "s.remodel.remodeling.windowtransient",
    extension: "remodelingwindowtransient",
    fields: { import: Option<RemodelingImport> },
}

semio_plugin::window_transient_owners! {
    state: RemodelingWindowTransient,
    mutation: RemodelingWindowTransientMutation,
    windows: {
        RemodelingModelWindowTransientOwner => model::windows::model::REMODELING_PLAY_WINDOW_MAIN,
        RemodelingFramesWindowTransientOwner => capture::windows::frames::REMODELING_PLAY_WINDOW_FRAMES,
        RemodelingReportWindowTransientOwner => analyze::windows::report::REMODELING_PLAY_WINDOW_REPORT,
    },
}
//#endregion 🔖️Owner

//#region 🔖️TimeCursor
/// 🕰️ Ephemeral local-only state shared by every window of one editor: the moment being looked at, which the
/// Frames window's cursor writes and the Report and Model windows read. `stream_id` `None` means none yet.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::SnapshotProjection, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default, by_value_projection)]
pub struct RemodelingTransient {
    pub stream_id: Option<String>,
    pub frame_index: u32,
    /// 📷️ The selected recovered camera, independently of the current photo cursor.
    pub selected_camera: Option<String>,
    /// ▶️ The Frames window that is playing, `None` while nothing plays.
    pub playing_window: Option<String>,
    /// 🔁️ The playback generation: a timer armed by an earlier press of play no longer counts.
    pub playback: u32,
    /// 📐️ The alignment tool that is picking points, `region` while the region box shows its handles.
    pub align_tool: Option<String>,
    /// 👆️ The picked points so far, `x, y, z` each, in reconstruction coordinates.
    pub align_points: Vec<f64>,
    /// 📏️ The unit of the next typed distance; `None` is metres.
    pub align_unit: Option<String>,
    /// 🎯️ How sparse points are coloured: `""` or `photo`, `error`, `views`.
    pub point_colours: String,
    /// 🖼️ What the Frames window shows: `""` or `photo`, `depth`, `confidence`, `matches`.
    pub frame_picture: String,
    pub export_unit: String,
    pub export_up: String,
    pub export_texture: String,
    /// 👯️ The matched pair the match view shows.
    pub match_pair: u32,
    /// 🔬️ The correspondence the match view looks at closely, from 1; `0` shows the whole pictures.
    pub match_number: u32,
    /// 🔑️ The mesh the face selection was made on; a selection of another mesh counts as empty.
    pub face_mesh: String,
    /// 🔺️ The selected faces of the displayed result mesh, as the bitset of `face_selection::encode_faces`.
    pub faces: String,
    /// 🖱️ The pointer gesture being drawn, `x, y, z` of its points on the screen plane; empty while none is.
    pub face_stroke: Vec<f64>,
}

semio_plugin::transient_root! {
    state: RemodelingTransient,
    mutation: RemodelingTransientMutation,
    diff: RemodelingTransientDiff,
    owner: "✏️s/🔌️plugins/📸️remodel/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🫧️transient",
    kind: "set-time-cursor",
    display_name: "Set Remodeling Time Cursor",
    payload_schema: "remodeling.transient",
    envelope: "s.remodel.remodeling.transient",
    extension: "remodelingtransient",
    retained: true,
    fields: { stream_id: Option<String>, frame_index: u32, selected_camera: Option<String>, playing_window: Option<String>, playback: u32, align_tool: Option<String>, align_points: Vec<f64>, align_unit: Option<String>, point_colours: String, frame_picture: String, export_unit: String, export_up: String, export_texture: String, match_pair: u32, match_number: u32, face_mesh: String, faces: String, face_stroke: Vec<f64> },
}

semio_os_kernel::original_decoded_operation_receiving!(RemodelingTransientMutation);

impl semio_framework_pack_json::ArtifactCanonicalJsonTree for RemodelingTransientMutation {
    fn canonical_tree_node(&self) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonNode<'_>, semio_framework_value::ValueError> {
        Ok(semio_framework_pack_json::ArtifactCanonicalJsonNode::Object(2))
    }
    fn canonical_tree_child(&self, ordinal: usize) -> Result<&dyn semio_framework_pack_json::ArtifactCanonicalJsonTree, semio_framework_value::ValueError> {
        static KIND: &str = "snapshot";
        match (self, ordinal) {
            (_, 0) => Ok(&KIND),
            (Self::Snapshot { transient }, 1) => Ok(transient),
            _ => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "canonical time cursor ordinal is absent")),
        }
    }
    fn canonical_tree_key(&self, ordinal: usize) -> Result<semio_framework_pack_json::ArtifactCanonicalJsonText<'_>, semio_framework_value::ValueError> {
        match ordinal {
            0 => Ok("kind".into()),
            1 => Ok("transient".into()),
            _ => Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::InvariantViolated, "canonical time cursor key ordinal is absent")),
        }
    }
}
//#endregion 🔖️TimeCursor
