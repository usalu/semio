//! 🎚️ Persisted local view state of the glTF editor and viewer: hidden and isolated nodes, view options, outliner search and camera. It never enters the document history.

use semio_framework_value_derive as value_derive;

/// 🎚️ One person's view of the open document; an empty string or list means "the default".
#[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_os_kernel::DslArtifact, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
#[dsl(layout = "lines")]
#[artifact(id = "s.stdio.gltf.view.config", extension = "gltfviewcfg")]
pub struct GltfViewConfig {
    pub hidden: Vec<String>,
    pub collapsed: Vec<String>,
    pub shading: String,
    pub lighting: String,
    pub tone_mapping: String,
    pub exposure: f64,
    pub grid_off: bool,
    pub query: String,
    pub camera: Vec<f64>,
    pub frame_epoch: f64,
    /// 🖼️ `[epoch, min xyz, max xyz]`: what the view opened at `epoch` frames, known before its document has loaded.
    pub frame: Vec<f64>,
    pub variant: String,
    pub variant_page: u32,
    pub playback_epoch: u32,
    /// 📸️ The host's picture request as JSON; its `id` grows with every export, and a surface never exports the request it opens with.
    pub picture: String,
    /// 🔲️ `perspective` or `orthographic`; empty keeps the host's perspective view.
    pub projection: String,
    /// 🔍️ The isolated subtree roots per document; an empty list shows everything.
    pub isolated: Vec<String>,
    /// 🧬️ Which node identity sits at each index, per document whose nodes were renumbered.
    pub nodes: Vec<String>,
    /// 🎞️ Which animation identity sits at each clip index, per document whose clips were renumbered.
    pub animations: Vec<String>,
    /// 🎬️ The requested scene previews scoped to each open document.
    pub preview_scenes: Vec<String>,
}

semio_os_kernel::config_record! {
    record: GltfViewConfig,
    diff: GltfViewConfigDiff,
    set: GltfViewConfigMutation,
    owner: "✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🧊️gltf/🏅️standards/🔖️2.0/🪆️subsets/♾️any/👁️viewer/🧩️surface/🎚️config",
    payload_schema: "s.stdio.gltf.view.config",
    emoji: "🎚️",
    fields: {
        hidden: Vec<String> => Hidden "set-hidden",
        collapsed: Vec<String> => Collapsed "set-collapsed",
        shading: String => Shading "set-shading",
        lighting: String => Lighting "set-lighting",
        tone_mapping: String => ToneMapping "set-tone-mapping",
        exposure: f64 => Exposure "set-exposure",
        grid_off: bool => GridOff "set-grid-off",
        query: String => Query "set-query",
        camera: Vec<f64> => Camera "set-camera",
        frame_epoch: f64 => FrameEpoch "set-frame-epoch",
        frame: Vec<f64> => Frame "set-frame",
        variant: String => Variant "set-variant",
        variant_page: u32 => VariantPage "set-variant-page",
        playback_epoch: u32 => PlaybackEpoch "set-playback-epoch",
        picture: String => Picture "set-picture",
        projection: String => Projection "set-projection",
        isolated: Vec<String> => Isolated "set-isolated",
        nodes: Vec<String> => Nodes "set-nodes",
        animations: Vec<String> => Animations "set-animations",
        preview_scenes: Vec<String> => PreviewScenes "set-preview-scenes",
    }
}

impl pack::snapshot::ArtifactDsl for GltfViewConfig {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str {
        Self::__DSL_ENVELOPE_ID
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = store::semio_format::split_text_preamble(text).map_or(text, |(_, body)| body);
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid glTF view configuration envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactPack for GltfViewConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let body = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &body))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "glTF view configuration pack envelope mismatch")));
        }
        let (record, _) = store::pack_rt::decode_document(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "glTF view configuration pack envelope mismatch")));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}

impl semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for GltfViewConfig {
    fn reference_snapshot_codec() -> Option<semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>> {
        Some(semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())
    }
}

semio_os_kernel::field_set_mutations_text!(GltfViewConfigMutation { Hidden "set-hidden", Collapsed "set-collapsed", Shading "set-shading", Lighting "set-lighting", ToneMapping "set-tone-mapping", Exposure "set-exposure", GridOff "set-grid-off", Query "set-query", Camera "set-camera", FrameEpoch "set-frame-epoch", Frame "set-frame", Variant "set-variant", VariantPage "set-variant-page", PlaybackEpoch "set-playback-epoch", Picture "set-picture", Projection "set-projection", Isolated "set-isolated", Nodes "set-nodes", Animations "set-animations", PreviewScenes "set-preview-scenes" });

semio_os_kernel::field_set_mutations_binary!(GltfViewConfigMutation);

semio_os_kernel::original_pack_value_operation_receiving!(GltfViewConfigMutation);

impl store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving for GltfViewConfig {
    type Receiving = store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;

    fn original_pack_birth_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: size_of::<Self::Receiving>(), depth: 1, ..Default::default() }
    }

    fn admit_original_pack(source: &[u8], limits: protocol::PackLimits, native: &semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}
