//! 🫧️ Ephemeral local state for one concrete Writer main editor window.

#[path = "🧬️schema/🦀️.rs"]
mod schema;
pub use schema::*;

impl pack::snapshot::ArtifactDsl for WriterMainWindowTransient {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str {
        Self::__DSL_ENVELOPE_ID
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = store::semio_format::split_text_preamble(text).map_or(text, |(_, rest)| rest);
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid Writer window transient envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactPack for WriterMainWindowTransient {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue,format!("pack envelope mismatch: expected {}.pack v1, got {}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for WriterMainWindowTransient {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

/// 🧱️ Carries an optional value as a present slot, so clearing it stays distinct from leaving it untouched on every wire.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct WriterOptionalSelection {
    pub value: Option<WriterEditorSelection>,
}

/// 🔺️ Sparse field delta over [`WriterMainWindowTransient`]: every present slot is the new value of exactly that field.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct WriterMainWindowTransientDiff {
    #[value(skip_serializing_if = "Option::is_none")]
    pub editor_selection: Option<WriterOptionalSelection>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub lint_generation: Option<u32>,
    #[value(skip_serializing_if = "Option::is_none")]
    pub engagement_input: Option<String>,
}

impl protocol::MutationDiff<WriterMainWindowTransient> for WriterMainWindowTransientDiff {}

impl protocol::ColdMutationDiff<WriterMainWindowTransient> for WriterMainWindowTransientDiff {
    fn absorb(&mut self, other: Self) {
        if other.editor_selection.is_some() {
            self.editor_selection = other.editor_selection;
        }
        if other.lint_generation.is_some() {
            self.lint_generation = other.lint_generation;
        }
        if other.engagement_input.is_some() {
            self.engagement_input = other.engagement_input;
        }
    }

    fn apply(&self, unpublished: &mut WriterMainWindowTransient, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        let mut next = base.clone();
        if let Some(value) = &self.editor_selection {
            next.editor_selection = value.value.clone();
        }
        if let Some(value) = &self.lint_generation {
            next.lint_generation = value.clone();
        }
        if let Some(value) = &self.engagement_input {
            next.engagement_input = value.clone();
        }
        *unpublished = next;
        Ok(())
    }
}

impl protocol::DiffAlgebra<WriterMainWindowTransient> for WriterMainWindowTransientDiff {
    fn is_empty(&self) -> bool {
        self.editor_selection.is_none() && self.lint_generation.is_none() && self.engagement_input.is_none()
    }
}

impl protocol::ColdDiffAlgebra<WriterMainWindowTransient> for WriterMainWindowTransientDiff {
    fn inverse(&self, base: &WriterMainWindowTransient) -> Self {
        Self {
            editor_selection: self.editor_selection.as_ref().map(|_| WriterOptionalSelection { value: base.editor_selection.clone() }),
            lint_generation: self.lint_generation.as_ref().map(|_| base.lint_generation.clone()),
            engagement_input: self.engagement_input.as_ref().map(|_| base.engagement_input.clone()),
        }
    }
}

#[path = "🧬️schema/🧬️mutations/🦀️.rs"]
mod mutations;
pub use mutations::*;

pub struct WriterMainWindowTransientOwner;

#[path = "📢️publication/🦀️.rs"]
pub mod publication;

impl semio_plugin::WindowTransientOwner for WriterMainWindowTransientOwner {
    const WINDOW_KIND_ID: &'static str = super::WRITER_PLAY_WINDOW_KIND;
    type State = WriterMainWindowTransient;
    type Mutation = WriterMainWindowTransientMutation;

    fn committed_text_selection(state:&Self::State)->Option<Option<semio_plugin::CommittedWindowTextSelection>> {
        match &state.editor_selection {
            None => Some(None),
            Some(selection) => Some(Some(semio_plugin::CommittedWindowTextSelection { start: u64::try_from(selection.start).ok()?, end: u64::try_from(selection.end).ok()?, splice: selection.splice })),
        }
    }

    fn owners_birth_demands()->semio_framework_value::RetirementDemand{semio_plugin::owners_factory_birth_demands::<Self::State,Self::Mutation,store::ArtifactEphemeralTaskPreparationFactory<Self::State,Self::Mutation>>()}
    fn build_owners() -> semio_plugin::WindowTransientOwnerBundle<Self::State, Self::Mutation> {
        publication::owners()
    }
}



pub fn current<'a, T>(view: &'a semio_plugin::TransientView<'_, T>) -> Option<&'a WriterMainWindowTransient> {
    view.window::<WriterMainWindowTransientOwner>()
}

/// 📍️ Borrows the selection from the exact accepted Writer window root, including an explicit cleared selection.
pub fn committed_selection<'a>(read: &'a semio_plugin::WindowTransientCommittedRead<'_>) -> Option<&'a Option<WriterEditorSelection>> {
    read.get::<WriterMainWindowTransientOwner>().map(|state| &state.editor_selection)
}

pub fn addressed(view: &semio_plugin::ViewModel, mutation: WriterMainWindowTransientMutation) -> Result<semio_plugin::WindowTransientMutation, semio_plugin::Fault> {
    let window_id = view
        .window_id
        .as_deref()
        .ok_or_else(|| semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("writer.main-window-required"), "Writer editor state requires a concrete main window"))?;
    let kind = view.window_instances.iter().find(|window| window.id == window_id).map(|window| window.window_kind_id.as_str());
    if kind != Some(super::WRITER_PLAY_WINDOW_KIND) {
        return Err(semio_plugin::Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("writer.main-window-required"), "Writer editor state requires a main editor window"));
    }
    Ok(semio_plugin::WindowTransientMutation::of::<WriterMainWindowTransientOwner>(window_id, mutation))
}

#[path = "🚪️io/🦀️.rs"]
pub mod io;
