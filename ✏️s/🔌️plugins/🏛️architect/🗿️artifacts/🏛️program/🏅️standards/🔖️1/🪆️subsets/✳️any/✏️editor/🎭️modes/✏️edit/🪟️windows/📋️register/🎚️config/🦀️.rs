//! 📋️ Persisted local selection for one exact Architect Register window.

use semio_framework_value_derive::{FromValue, ToValue};

/// 📋️ Selects the document register rendered by one concrete Register window.
#[derive(semio_framework_dsl_record_derive::DslRecord, Clone, Debug, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
#[dsl(layout = "lines")]
#[artifact(id = "s.architect.program.register-window.config", extension = "architectregisterwindowcfg")]
pub struct ArchitectRegisterWindowConfig {
    pub active_register: String,
}

impl Default for ArchitectRegisterWindowConfig {
    fn default() -> Self {
        Self { active_register: "elements".into() }
    }
}

/// 🔺️ Sparse field diff of one register selection window config: a present field is written, the rest of the config is untouched.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", default, deny_unknown_fields)]
pub struct ArchitectRegisterWindowConfigDiff {
    pub active_register: Option<String>,
}

impl protocol::MutationDiff<ArchitectRegisterWindowConfig> for ArchitectRegisterWindowConfigDiff {}

impl protocol::ColdMutationDiff<ArchitectRegisterWindowConfig> for ArchitectRegisterWindowConfigDiff {
    fn absorb(&mut self, other: Self) {
        if other.active_register.is_some() {
            self.active_register = other.active_register;
        }
    }

    fn apply(&self, unpublished: &mut ArchitectRegisterWindowConfig, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let mut next = base.clone();
        if let Some(value) = &self.active_register {
            next.active_register = value.clone();
        }
        *unpublished = next;
        Ok(())
    }
}

impl protocol::DiffAlgebra<ArchitectRegisterWindowConfig> for ArchitectRegisterWindowConfigDiff {
    fn is_empty(&self) -> bool {
        self.active_register.is_none()
    }
}

impl protocol::ColdDiffAlgebra<ArchitectRegisterWindowConfig> for ArchitectRegisterWindowConfigDiff {
    fn inverse(&self, base: &ArchitectRegisterWindowConfig) -> Self {
        Self { active_register: self.active_register.as_ref().map(|_| base.active_register.clone()) }
    }
}

/// 📦️ Payload of `SetActiveRegister`; its field names are the wire names of the former named variant.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct SetActiveRegister {
    pub active_register: String,
}

/// 🔁️ Changes the selected register of one addressed Register window.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "kebab-case", deny_unknown_fields)]
pub enum ArchitectRegisterWindowConfigMutation {
    SetActiveRegister(SetActiveRegister),
}

impl protocol::Mutation<ArchitectRegisterWindowConfig> for ArchitectRegisterWindowConfigMutation {
    type Diff = ArchitectRegisterWindowConfigDiff;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/🏛️architect/🗿️artifacts/🏛️program/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/📋️register/🎚️config",
        semantic_kind: "set-active-register",
        display_name: "Set Architect Register Window Selection",
        emoji: "📋️",
        aggregate_variant: "SetActiveRegister",
        payload_schema: "architect.register-window.config",
        text_opcode: None,
        binary_tag: None,
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied, protocol::MutationOutcomeClass::NoOp],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[
            protocol::MutationLanguageSurface::Rust,
            protocol::MutationLanguageSurface::Typescript,
            protocol::MutationLanguageSurface::JsonSchema,
            protocol::MutationLanguageSurface::Graphql,
            protocol::MutationLanguageSurface::Protobuf,
            protocol::MutationLanguageSurface::Text,
            protocol::MutationLanguageSurface::Binary,
        ],
    }];

    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
        &Self::DESCRIPTORS[0]
    }
}

impl protocol::ColdMutation<ArchitectRegisterWindowConfig> for ArchitectRegisterWindowConfigMutation {
    type ReferenceDiff = ArchitectRegisterWindowConfigDiff;
    fn diff(&self, base: &ArchitectRegisterWindowConfig) -> protocol::MutationOutcome<Self::ReferenceDiff> {
        let Self::SetActiveRegister(SetActiveRegister { active_register }) = self;
        if base.active_register == *active_register {
            return protocol::MutationOutcome::new(ArchitectRegisterWindowConfigDiff::default()).warning("mutation.no-op", "Register selection is unchanged.");
        }
        protocol::MutationOutcome::new(ArchitectRegisterWindowConfigDiff { active_register: Some(active_register.clone()) })
    }
    fn inverse(&self, base: &ArchitectRegisterWindowConfig) -> Result<Vec<Self>, semio_framework_value::ValueError> {
    Ok((|| {
        let Self::SetActiveRegister(SetActiveRegister { active_register }) = self;
        (base.active_register != *active_register)
            .then(|| Self::SetActiveRegister(SetActiveRegister { active_register: base.active_register.clone() }))
            .into_iter()
            .collect()
    
    })())
}
}

/// 📜️ Record-backed text form — the derived `__dsl_spec` grammar inside this window kind's semio
/// text envelope, the same shape every sibling window config prints.
impl pack::snapshot::ArtifactDsl for ArchitectRegisterWindowConfig {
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
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid Architect register window envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

/// 🎒️ Record-backed pack form. `record_spec` is what the retained window-config loader reads to
/// decode a mounted pack field-by-field; returning `None` here would fail every retained load of
/// this window kind with `WindowConfigPackLoadDiagnostic::TypedState`.
impl pack::snapshot::ArtifactPack for ArchitectRegisterWindowConfig {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let body = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &body))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, body) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&body, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for ArchitectRegisterWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl store::ConfigRecord for ArchitectRegisterWindowConfig {}

impl protocol::OpText for ArchitectRegisterWindowConfigMutation {
    fn print_op(&self) -> String {
        semio_framework_pack_json::to_json_string(self)
    }

    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        semio_framework_pack_json::from_json_str(line, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1)))
    }
}

impl protocol::OpBinary for ArchitectRegisterWindowConfigMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(protocol::OpText::print_op(self).into_bytes())
    }

    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let text = std::str::from_utf8(bytes).map_err(|error| protocol::ProtocolError::Pack(store::PackError::from(semio_framework_value::ValueError::from(error))))?;
        semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| protocol::ProtocolError::Pack(store::PackError::from(error)))
    }
}
semio_os_kernel::original_decoded_operation_receiving!(ArchitectRegisterWindowConfigMutation);

impl store::snapshot_clone_preparation::ConfigApplyMutation<ArchitectRegisterWindowConfig> for ArchitectRegisterWindowConfigMutation {
    fn exchange(self, post: &mut ArchitectRegisterWindowConfig) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        Ok(match self {
            Self::SetActiveRegister(SetActiveRegister { active_register }) => Self::SetActiveRegister(SetActiveRegister { active_register: std::mem::replace(&mut post.active_register, active_register) }),
        })
    }
}

pub struct ArchitectRegisterWindowConfigOwner;

impl semio_plugin::WindowConfigOwner for ArchitectRegisterWindowConfigOwner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = super::ARCHITECT_WINDOW_REGISTER;
    const SCHEMA: &'static str = "architect.register-window.config";
    const MAXIMUM_PUBLICATION_BYTES: usize = 1_024;
    type State = ArchitectRegisterWindowConfig;
    type Mutation = ArchitectRegisterWindowConfigMutation;
    type Edit = semio_plugin::app::WindowConfigApplyEdit<Self::State, Self::Mutation>;
    const MAXIMUM_PREPARATION_DEPTH: usize = 64;
    fn build_retained_edit() -> std::sync::Arc<Self::Edit> { std::sync::Arc::new(semio_plugin::app::WindowConfigApplyEdit::new()) }

    fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand { semio_plugin::bounded_window_config_preparation_source_birth::<Self>() }
    fn build_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_store_owners::<Self>(grant) }

    fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> {
        semio_plugin::bounded_window_config_preparation_factory::<Self>()
    }

    fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> {
        semio_plugin::bounded_window_config_store_disposer::<Self>()
    }
}

/// 🎯️ Reads the caller's exact Register-window configuration or its initial value.
pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> ArchitectRegisterWindowConfig {
    view.window::<ArchitectRegisterWindowConfigOwner>().cloned().unwrap_or_default()
}

/// 📬️ Addresses a selection change to the caller's concrete Register window.
pub fn addressed(view: &semio_plugin::ViewModel, active_register: String) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("architect-register-window-required"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::from("architect-register-window-stale"))?;
    if kind != super::ARCHITECT_WINDOW_REGISTER {
        return Err(semio_plugin::Fault::from("architect-register-window-kind-required"));
    }
    Ok(semio_plugin::WindowConfigMutation::of::<ArchitectRegisterWindowConfigOwner>(
        id,
        ArchitectRegisterWindowConfigMutation::SetActiveRegister(SetActiveRegister { active_register }),
    ))
}
