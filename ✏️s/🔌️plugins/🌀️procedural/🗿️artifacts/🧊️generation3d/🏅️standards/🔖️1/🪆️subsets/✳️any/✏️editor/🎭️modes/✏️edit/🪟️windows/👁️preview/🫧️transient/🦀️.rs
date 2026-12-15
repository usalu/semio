//! 🫧️ Computed evaluation owned by one exact Generation3d edit-preview window.

use protocol::Mutation;

#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_os_kernel::DslArtifact)]
#[cfg_attr(test, derive(serde::Serialize, serde::Deserialize))]
#[value(rename_all = "camelCase", default)]
#[cfg_attr(test, serde(rename_all = "camelCase", default))]
#[artifact(extension = "generation.3dpreviewwindowtransient")]
#[dsl(layout = "lines")]
pub struct Generation3dPreviewWindowTransient {
    pub preview_eval_text: Option<String>,
    pub generation_id: Option<String>,
}

impl Generation3dPreviewWindowTransient {
    /// 🧬️ Borrows the evaluation owned by the requested generation.
    pub fn evaluation_for(&self, generation_id: Option<&str>) -> Option<&str> {
        self.preview_eval_text.as_deref().filter(|_| self.generation_id.as_deref() == generation_id)
    }
}

impl pack::snapshot::ArtifactDsl for Generation3dPreviewWindowTransient {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str { Self::__DSL_ENVELOPE_ID }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = store::semio_format::split_text_preamble(text).map_or(text, |(_, body)| body);
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid Generation3d preview window transient envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactPack for Generation3dPreviewWindowTransient {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let body = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &body))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) { return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "Generation3d preview window transient pack envelope mismatch"))); }
        let (record, _) = store::pack_rt::decode_document(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) { return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, "Generation3d preview window transient pack envelope mismatch"))); }
        let (record, _) = store::pack_rt::decode_document_from_source(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> { Some(Self::__dsl_spec()) }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Generation3dPreviewWindowTransient {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned)]
pub enum Generation3dPreviewWindowTransientMutation {
    #[dsl(key = "set-preview-eval")]
    SetPreviewEval { eval_text: Option<String>, generation_id: Option<String> },
}

impl protocol::OpText for Generation3dPreviewWindowTransientMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            if line == keyword || line.starts_with(&format!("{keyword} ")) {
                let record = semio_framework_dsl_record::parse(line, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue,format!("unknown Generation3d preview window mutation '{line}'"),semio_framework_diagnostic::TextSpan::at(1,1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec = variants.iter().find(|(key, _)| key == &keyword).map(|(_, spec)| (spec.ordinary)()).expect("preview mutation variant exists");
        semio_framework_dsl_record::print(&record, &spec, semio_framework_dsl_record::JoinMode::Inline)
    }
}

impl protocol::OpBinary for Generation3dPreviewWindowTransientMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> { dsl::variants_binary::encode_op(self) }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> { dsl::variants_binary::decode_op(bytes) }
}

impl Mutation<Generation3dPreviewWindowTransient> for Generation3dPreviewWindowTransientMutation {
    type Diff = Generation3dPreviewWindowTransientDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview/🫧️transient",
        semantic_kind: "set-preview-eval",
        display_name: "Set Preview Evaluation",
        emoji: "🫧️",
        aggregate_variant: "SetPreviewEval",
        payload_schema: "🧬️schema/🔣️.json",
        text_opcode: Some("set-preview-eval"),
        binary_tag: Some(1),
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::Text, protocol::MutationLanguageSurface::Binary, protocol::MutationLanguageSurface::JsonSchema],
    }];
    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor { &Self::DESCRIPTORS[0] }
}

impl protocol::ColdMutation<Generation3dPreviewWindowTransient> for Generation3dPreviewWindowTransientMutation {
    type ReferenceDiff = Generation3dPreviewWindowTransientDiff;
    fn diff(&self, base: &Generation3dPreviewWindowTransient) -> protocol::MutationOutcome<Self::ReferenceDiff> {
        let Self::SetPreviewEval { eval_text, generation_id } = self;
        protocol::MutationOutcome::new(Generation3dPreviewWindowTransientDiff {
            preview_eval_text: (base.preview_eval_text != *eval_text).then(|| Generation3dPreviewEvalText { value: eval_text.clone() }),
            generation_id: (base.generation_id != *generation_id).then(|| Generation3dPreviewEvalText { value: generation_id.clone() }),
        })
    }
    fn inverse(&self, base: &Generation3dPreviewWindowTransient) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(vec![Self::SetPreviewEval { eval_text: base.preview_eval_text.clone(), generation_id: base.generation_id.clone() }])
    }
}

/// 🧱️ Carries an optional value as a present slot, so clearing it stays distinct from leaving it untouched on every wire.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct Generation3dPreviewEvalText {
    pub value: Option<String>,
}

/// 🔺️ Sparse field delta over [`Generation3dPreviewWindowTransient`]: every present slot is the new value of exactly that field.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct Generation3dPreviewWindowTransientDiff {
    #[value(skip_serializing_if = "Option::is_none")]
    pub preview_eval_text: Option<Generation3dPreviewEvalText>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub generation_id: Option<Generation3dPreviewEvalText>,
}

impl protocol::MutationDiff<Generation3dPreviewWindowTransient> for Generation3dPreviewWindowTransientDiff {}

impl protocol::ColdMutationDiff<Generation3dPreviewWindowTransient> for Generation3dPreviewWindowTransientDiff {
    fn absorb(&mut self, other: Self) {
        if other.preview_eval_text.is_some() {
            self.preview_eval_text = other.preview_eval_text;
        }
        if other.generation_id.is_some() {
            self.generation_id = other.generation_id;
        }
    }

    fn apply(&self, unpublished: &mut Generation3dPreviewWindowTransient, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        if let Some(value) = &self.preview_eval_text {
            unpublished.preview_eval_text = value.value.clone();
        }
        if let Some(value) = &self.generation_id {
            unpublished.generation_id = value.value.clone();
        }
        Ok(())
    }
}

impl protocol::DiffAlgebra<Generation3dPreviewWindowTransient> for Generation3dPreviewWindowTransientDiff {
    fn is_empty(&self) -> bool {
        self.preview_eval_text.is_none() && self.generation_id.is_none()
    }
}

impl protocol::ColdDiffAlgebra<Generation3dPreviewWindowTransient> for Generation3dPreviewWindowTransientDiff {
    fn inverse(&self, base: &Generation3dPreviewWindowTransient) -> Self {
        Self {
            preview_eval_text: self.preview_eval_text.as_ref().map(|_| Generation3dPreviewEvalText { value: base.preview_eval_text.clone() }),
            generation_id: self.generation_id.as_ref().map(|_| Generation3dPreviewEvalText { value: base.generation_id.clone() }),
        }
    }
}

semio_framework_value::artifact_retire_struct!(Generation3dPreviewWindowTransient { preview_eval_text, generation_id });

fn preflight(mutation: &Generation3dPreviewWindowTransientMutation) -> Result<store::os_store::one_item::ArtifactStoreOneItemFootprint, String> {
    let Generation3dPreviewWindowTransientMutation::SetPreviewEval { eval_text, generation_id } = mutation;
    let retained_bytes = size_of::<Generation3dPreviewWindowTransient>()
        .checked_add(eval_text.as_ref().map_or(0, String::capacity))
        .and_then(|bytes| bytes.checked_add(generation_id.as_ref().map_or(0, String::capacity)))
        .ok_or_else(|| "Generation3d preview window transient footprint overflowed".to_string())?;
    let footprint = store::os_store::one_item::ArtifactStoreOneItemFootprint::for_ephemeral_item(retained_bytes);
    footprint.is_admissible().then_some(footprint).ok_or_else(|| "Generation3d preview window transient exceeds its retained publication envelope".into())
}

fn transfer(mutation: Generation3dPreviewWindowTransientMutation) -> Generation3dPreviewWindowTransient {
    let Generation3dPreviewWindowTransientMutation::SetPreviewEval { eval_text, generation_id } = mutation;
    Generation3dPreviewWindowTransient { preview_eval_text: eval_text, generation_id }
}

pub struct Generation3dPreviewWindowTransientOwner;

impl semio_plugin::WindowTransientOwner for Generation3dPreviewWindowTransientOwner {
    const WINDOW_KIND_ID: &'static str = super::GENERATION_3D_PLAY_WINDOW_PREVIEW;
    type State = Generation3dPreviewWindowTransient;
    type Mutation = Generation3dPreviewWindowTransientMutation;
    fn owners_birth_demands()->semio_framework_value::RetirementDemand{semio_plugin::transfer_owners_birth_demands::<Self::State,Self::Mutation>()}
    fn build_owners() -> semio_plugin::WindowTransientOwnerBundle<Self::State, Self::Mutation> {
        let state = std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Self::State>::default());
        let mutation = std::sync::Arc::new(semio_framework_value::OwnedValueRetirementFactory::<Self::Mutation>::default());
        let preparation = std::sync::Arc::new(store::ArtifactEphemeralTransferPreparationFactory::new(preflight, transfer, state.clone(), mutation.clone()));
        semio_plugin::WindowTransientOwnerBundle::new(preparation, state, mutation)
    }
}

pub fn addressed(snapshot: &semio_plugin::WindowTransientSnapshot, eval_text: Option<String>) -> Result<semio_plugin::WindowTransientMutation, semio_plugin::Fault> {
    if snapshot.window_kind_id() != super::GENERATION_3D_PLAY_WINDOW_PREVIEW || snapshot.get::<Generation3dPreviewWindowTransientOwner>().is_none() {
        return Err(semio_plugin::Fault::from("generation3d-preview-window-transient-required"));
    }
    Ok(semio_plugin::WindowTransientMutation::of::<Generation3dPreviewWindowTransientOwner>(snapshot.window_id(), Generation3dPreviewWindowTransientMutation::SetPreviewEval { eval_text, generation_id: None }))
}

//#region 🧬️Schema
/// 🧬️ The schema-first declaration of this lane, mounted the way every other `🎚️config`/`👥️presence`
/// owner mounts its own: `🧬️schema/🦀️.rs` carries the `ArtifactSchema`-derived shape the five sibling
/// format leaves state, while the struct above carries the runtime `DslArtifact` codec.
#[path = "🧬️schema/🦀️.rs"]
pub mod schema;
//#endregion 🧬️Schema

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
