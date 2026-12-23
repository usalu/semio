//! 👥️ Flow presence — shareable live ephemeral state + mutations.

use semio_framework_artifact_flow_flow::CameraJson;
use pack::snapshot::ArtifactPack;

#[path = "♻️retirement/🦀️.rs"]
pub mod retirement;

//#region 🔖️Presence
/// 🔗️ Shareable live APP-SPECIFIC subset of flow view state — preview toggles, the node-graph camera and the values a held
/// control shows (`held_rows`, one JSON `[node, key, value]` per row, empty once released). Ticket 26/08/14/FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM: `selected_node_ids`/
/// `selected_edge_ids`/`selected_handle_ids` deleted — the "graph" interaction domain's selection is
/// now broadcast generically by the framework (`PresenceInteraction`/`PresenceDomain`), for every peer,
/// with no per-app mirror needed.
#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_os_kernel::DslArtifact, semio_framework_value_derive::NativeReceive)]
#[value(rename_all = "camelCase", default)]
#[artifact(extension = "flow.presence")]
#[dsl(layout = "lines")]
pub struct FlowPresence {
    pub preview_off_node_ids: Vec<String>,
    #[dsl(block)]
    pub camera: CameraJson,
    pub held_rows: Vec<String>,
}

impl store::ArtifactPresenceSnapshot for FlowPresence {
    fn decode_presence_native(bytes: &[u8], owner: &mut store::io::control::NativeSnapshotDecodeOwner<'_, '_>) -> semio_framework_value::RetainedWorkOutcome<Self, store::io::control::NativeSnapshotFailure> {
        store::decode_presence_json(bytes, owner)
    }
}

impl Default for FlowPresence {
    fn default() -> Self {
        Self { preview_off_node_ids: Vec::new(), camera: CameraJson { x: 0.0, y: 0.0, zoom: 1.0 }, held_rows: Vec::new() }
    }
}

store::sparse_record_diff! {
    record: FlowPresence,
    diff: FlowPresenceDiff,
    fields: {
        preview_off_node_ids: Vec<String>,
        camera: CameraJson,
        held_rows: Vec<String>,
    },
}



impl ArtifactPack for FlowPresence {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|e| store::PackError::from(e.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if bytes.is_empty() {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if source.byte_len() == 0 {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|e| store::PackError::from(e.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for FlowPresence {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}
//#endregion 🔖️Presence

//#region 🔖️PresenceMutation
store::field_set_mutations! {
    record: FlowPresence,
    diff: FlowPresenceDiff,
    set: FlowPresenceMutation,
    owner: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence",
    payload_schema: "🧬️schema/🔣️.json",
    emoji: "👥️",
    fields: {
        preview_off_node_ids: Vec<String> => SetPreviewOffNodeIds "set-preview-off-node-ids",
        camera: CameraJson => SetCamera "set-camera",
        held_rows: Vec<String> => SetHeldRows "set-held-rows",
    },
}

dsl::original_pack_value_operation_receiving!(FlowPresenceMutation);

/// 🚧️ The most held control rows one peer publishes, and the most bytes they take together.
pub const HELD_ROWS_MAXIMUM: (usize, usize) = (256, 65_536);
/// 🚧️ Why a longer list of held rows is refused, in English and German.
pub const HELD_ROWS_REFUSAL: &str = "Too many controls are held at once · Zu viele Regler werden gleichzeitig gehalten";

/// 🚧️ Whether `rows` fit [`HELD_ROWS_MAXIMUM`].
pub fn held_rows_admitted(rows: &[String]) -> bool {
    rows.len() <= HELD_ROWS_MAXIMUM.0 && rows.iter().map(String::len).sum::<usize>() <= HELD_ROWS_MAXIMUM.1
}
//#endregion 🔖️PresenceMutation



#[path="🚪️io/📝️text/🧬️mutations/🦀️.rs"]
mod field_set_text_io;

#[path="🚪️io/💾️binary/🧬️mutations/🦀️.rs"]
mod field_set_binary_io;

#[path="🚪️io/📝️text/📸️snapshot/🦀️.rs"]
mod text_snapshot_io;
