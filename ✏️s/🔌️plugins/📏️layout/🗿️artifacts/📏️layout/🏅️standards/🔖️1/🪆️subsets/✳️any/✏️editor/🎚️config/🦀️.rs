//! 🎚️ Layout's app-wide settings: the handles of the Transform tool's gumball and the last find and replace. They are persisted app config, never window config, so every window and panel reads the same.

use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_framework_value_derive::{FromValue, ToValue};

#[path = "🧬️schema/🦀️.rs"]
pub mod schema;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

//#region 🔖️Handles
/// 🎛️ One handle family of the Transform tool's gumball.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransformHandle {
    MoveAxes,
    Rotate,
    ScaleAxes,
    ScaleUniform,
}

impl TransformHandle {
    pub const ALL: [Self; 4] = [Self::MoveAxes, Self::Rotate, Self::ScaleAxes, Self::ScaleUniform];

    /// 🔑️ The stable id the `setTransformHandle` command and its mutation address the handle by.
    pub fn id(self) -> &'static str {
        match self {
            Self::MoveAxes => "move-axes",
            Self::Rotate => "rotate",
            Self::ScaleAxes => "scale-axes",
            Self::ScaleUniform => "scale-uniform",
        }
    }

    /// 🗝️ The key the host gumball's `config` object names the handle by (`📐️Canvas2dHost/🧬️schema/🔣️gumball-meta`).
    pub fn host_key(self) -> &'static str {
        match self {
            Self::MoveAxes => "moveAxes",
            Self::Rotate => "rotate",
            Self::ScaleAxes => "scaleAxes",
            Self::ScaleUniform => "scaleUniform",
        }
    }

    pub fn parse(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|handle| handle.id() == id)
    }
}
//#endregion 🔖️Handles

//#region 🔖️Find
/// 🔎️ The last search and the match it stands on: `at` and `length` in scalars of the story's text.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct LayoutFindState {
    pub query: String,
    pub replacement: String,
    pub match_case: bool,
    pub whole_word: bool,
    pub story_id: String,
    pub at: u32,
    pub length: u32,
}
//#endregion 🔖️Find

//#region 🔖️Config
/// 🎚️ The persisted app config of a Layout session; every handle is armed until switched off.
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive, Clone, Debug, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
#[dsl(layout = "lines")]
#[artifact(id = "layout.config", extension = "layoutcfg")]
pub struct LayoutConfig {
    pub transform_move_axes: bool,
    pub transform_rotate: bool,
    pub transform_scale_axes: bool,
    pub transform_scale_uniform: bool,
    /// 🔎️ [`LayoutFindState`] as JSON, empty before the first search.
    pub find: String,
}

impl Default for LayoutConfig {
    fn default() -> Self {
        Self { transform_move_axes: true, transform_rotate: true, transform_scale_axes: true, transform_scale_uniform: true, find: String::new() }
    }
}

impl LayoutConfig {
    /// 🔎️ The remembered search, `None` before the first one.
    pub fn find_state(&self) -> Option<LayoutFindState> {
        (!self.find.is_empty()).then(|| semio_framework_pack_json::from_json_str(&self.find, semio_framework_pack_json::JsonMemberPolicy::Reject).ok()).flatten()
    }

    pub fn handle(&self, handle: TransformHandle) -> bool {
        match handle {
            TransformHandle::MoveAxes => self.transform_move_axes,
            TransformHandle::Rotate => self.transform_rotate,
            TransformHandle::ScaleAxes => self.transform_scale_axes,
            TransformHandle::ScaleUniform => self.transform_scale_uniform,
        }
    }

    fn handle_mut(&mut self, handle: TransformHandle) -> &mut bool {
        match handle {
            TransformHandle::MoveAxes => &mut self.transform_move_axes,
            TransformHandle::Rotate => &mut self.transform_rotate,
            TransformHandle::ScaleAxes => &mut self.transform_scale_axes,
            TransformHandle::ScaleUniform => &mut self.transform_scale_uniform,
        }
    }

    /// 🖐️ Whether any handle is armed; a gumball with none is neither drawn nor hit-testable.
    pub fn any_transform_handle(&self) -> bool {
        TransformHandle::ALL.into_iter().any(|handle| self.handle(handle))
    }

    /// 🎬️ The `config` object of the host gumball layer: one flag per handle.
    pub fn gumball_host_config(&self) -> serde_json::Value {
        TransformHandle::ALL.into_iter().map(|handle| (handle.host_key().to_owned(), self.handle(handle).into())).collect::<serde_json::Map<_, _>>().into()
    }
}

impl store::ConfigRecord for LayoutConfig {}

/// 📜️ Record-backed text form — the derived `__dsl_spec` grammar inside the config's semio text envelope.
impl pack::snapshot::ArtifactDsl for LayoutConfig {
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
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid Layout config envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

/// 🎒️ Record-backed pack form; `record_spec` is what the retained config loader reads to decode a mounted pack field by field.
impl pack::snapshot::ArtifactPack for LayoutConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let body = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &body))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(ValueError::new(ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(ValueError::new(ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}

impl store::os_store::serialization::ArtifactStoreSnapshot for LayoutConfig {
    fn reference_snapshot_codec() -> Option<store::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>> {
        Some(store::os_store::serialization::reference_snapshot_codec::<Self>())
    }
}

impl store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving for LayoutConfig {
    type Receiving = store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;

    fn original_pack_birth_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() }
    }

    fn admit_original_pack(source: &[u8], limits: protocol::PackLimits, native: &semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}
//#endregion 🔖️Config

//#region 🔖️ConfigMutations
/// 🩹 Sparse delta of the config: exactly the settings a mutation changes.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct LayoutConfigDiff {
    pub transform_move_axes: Option<bool>,
    pub transform_rotate: Option<bool>,
    pub transform_scale_axes: Option<bool>,
    pub transform_scale_uniform: Option<bool>,
    pub find: Option<String>,
}

impl LayoutConfigDiff {
    fn of(handle: TransformHandle, enabled: bool) -> Self {
        let mut diff = Self::default();
        match handle {
            TransformHandle::MoveAxes => diff.transform_move_axes = Some(enabled),
            TransformHandle::Rotate => diff.transform_rotate = Some(enabled),
            TransformHandle::ScaleAxes => diff.transform_scale_axes = Some(enabled),
            TransformHandle::ScaleUniform => diff.transform_scale_uniform = Some(enabled),
        }
        diff
    }
}

impl protocol::MutationDiff<LayoutConfig> for LayoutConfigDiff {}

impl protocol::ColdMutationDiff<LayoutConfig> for LayoutConfigDiff {
    fn absorb(&mut self, other: Self) {
        self.transform_move_axes = other.transform_move_axes.or(self.transform_move_axes);
        self.transform_rotate = other.transform_rotate.or(self.transform_rotate);
        self.transform_scale_axes = other.transform_scale_axes.or(self.transform_scale_axes);
        self.transform_scale_uniform = other.transform_scale_uniform.or(self.transform_scale_uniform);
        self.find = other.find.or(self.find.take());
    }

    fn apply(&self, unpublished: &mut LayoutConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        *unpublished = LayoutConfig {
            transform_move_axes: self.transform_move_axes.unwrap_or(base.transform_move_axes),
            transform_rotate: self.transform_rotate.unwrap_or(base.transform_rotate),
            transform_scale_axes: self.transform_scale_axes.unwrap_or(base.transform_scale_axes),
            transform_scale_uniform: self.transform_scale_uniform.unwrap_or(base.transform_scale_uniform),
            find: self.find.clone().unwrap_or_else(|| base.find.clone()),
        };
        Ok(())
    }
}

impl protocol::DiffAlgebra<LayoutConfig> for LayoutConfigDiff {
    fn is_empty(&self) -> bool {
        *self == Self::default()
    }
}

impl protocol::ColdDiffAlgebra<LayoutConfig> for LayoutConfigDiff {
    fn inverse(&self, base: &LayoutConfig) -> Self {
        Self {
            transform_move_axes: self.transform_move_axes.map(|_| base.transform_move_axes),
            transform_rotate: self.transform_rotate.map(|_| base.transform_rotate),
            transform_scale_axes: self.transform_scale_axes.map(|_| base.transform_scale_axes),
            transform_scale_uniform: self.transform_scale_uniform.map(|_| base.transform_scale_uniform),
            find: self.find.as_ref().map(|_| base.find.clone()),
        }
    }
}

/// 🧮️ `LayoutConfig`'s operation enum: one variant per settled app setting.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "kebab-case")]
pub enum LayoutConfigMutation {
    SetTransformHandle { handle: String, enabled: bool },
    SetFind { find: String },
}

fn invalid_handle() -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, "unknown transform handle")
}

impl protocol::Mutation<LayoutConfig> for LayoutConfigMutation {
    type Diff = LayoutConfigDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config",
        semantic_kind: "set-transform-handle",
        display_name: "Set Transform Handle",
        emoji: "🎛️",
        aggregate_variant: "SetTransformHandle",
        payload_schema: "🧬️schema/🔣️.json",
        text_opcode: None,
        binary_tag: None,
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
    }, protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎚️config",
        semantic_kind: "set-find",
        display_name: "Set Find",
        emoji: "🔎️",
        aggregate_variant: "SetFind",
        payload_schema: "🧬️schema/🔣️.json",
        text_opcode: None,
        binary_tag: None,
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
    }];

    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        match self {
            Self::SetTransformHandle { .. } => &Self::DESCRIPTORS[0],
            Self::SetFind { .. } => &Self::DESCRIPTORS[1],
        }
    }
}

impl protocol::ColdMutation<LayoutConfig> for LayoutConfigMutation {
    type ReferenceDiff = LayoutConfigDiff;
    fn diff(&self, base: &LayoutConfig) -> protocol::MutationOutcome<LayoutConfigDiff> {
        protocol::MutationOutcome::new(match self {
            Self::SetTransformHandle { handle, enabled } => match TransformHandle::parse(handle) {
                Some(handle) if base.handle(handle) != *enabled => LayoutConfigDiff::of(handle, *enabled),
                _ => LayoutConfigDiff::default(),
            },
            Self::SetFind { find } => LayoutConfigDiff { find: (*find != base.find).then(|| find.clone()), ..LayoutConfigDiff::default() },
        })
    }

    fn inverse(&self, base: &LayoutConfig) -> Result<Vec<Self>, ValueError> {
        Ok(vec![match self {
            Self::SetTransformHandle { handle: id, .. } => Self::SetTransformHandle { handle: id.clone(), enabled: base.handle(TransformHandle::parse(id).ok_or_else(invalid_handle)?) },
            Self::SetFind { .. } => Self::SetFind { find: base.find.clone() },
        }])
    }
}

impl store::snapshot_clone_preparation::ConfigApplyMutation<LayoutConfig> for LayoutConfigMutation {
    fn exchange(mut self, post: &mut LayoutConfig) -> Result<Self, (ValueError, Self)> {
        match &mut self {
            Self::SetTransformHandle { handle, enabled } => match TransformHandle::parse(handle) {
                Some(handle) => std::mem::swap(enabled, post.handle_mut(handle)),
                None => return Err((invalid_handle(), self)),
            },
            Self::SetFind { find } => std::mem::swap(find, &mut post.find),
        }
        Ok(self)
    }

    fn payload_bytes(&self) -> usize {
        match self {
            Self::SetTransformHandle { handle, .. } => handle.len(),
            Self::SetFind { find } => find.len(),
        }
    }
}

impl protocol::OpText for LayoutConfigMutation {
    fn print_op(&self) -> String {
        semio_framework_pack_json::to_json_string(self)
    }
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        semio_framework_pack_json::from_json_str(line, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1)))
    }
}

impl protocol::OpBinary for LayoutConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(self)))
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let value = store::pack_rt::decode_wire_value(bytes).map_err(|error| protocol::ProtocolError::Malformed { what: "artifact operation", offset: 0, detail: error.to_string() })?;
        semio_framework_value::FromValue::from_value(value).map_err(|error: ValueError| protocol::ProtocolError::Malformed { what: "artifact operation", offset: 0, detail: error.to_string() })
    }
}

semio_os_kernel::original_pack_value_operation_receiving!(LayoutConfigMutation, raw);
//#endregion 🔖️ConfigMutations
