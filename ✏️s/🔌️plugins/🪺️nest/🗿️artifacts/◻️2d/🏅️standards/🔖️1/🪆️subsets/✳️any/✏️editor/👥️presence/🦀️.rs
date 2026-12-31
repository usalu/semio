//! 👥️ Ephemeral shared state of `s.nest.nest2d`: what each peer selects, holds while dragging, hovers and points at. Never persisted.

use protocol::Mutation;

#[path = "🧬️schema/🦀️.rs"]
pub mod schema;

//#region 🔖️Presence
/// 👥️ `Nest2dEditor::Presence`; ids are `copy:partId#copy`, `cursor` is `[x, y]` in layout millimetres or empty.
#[derive(semio_framework_value::RetireOwned, semio_framework_dsl_record_derive::DslRecord, Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_os_kernel::DslArtifact, semio_framework_value_derive::NativeReceive)]
#[value(rename_all = "camelCase", default)]
#[artifact(extension = "nest2dpresence")]
#[dsl(layout = "lines")]
pub struct Nest2dPresence {
    pub selection: Vec<String>,
    pub held: Vec<String>,
    pub hovered: String,
    pub cursor: Vec<f64>,
}

impl store::ArtifactPresenceSnapshot for Nest2dPresence {
    fn decode_presence_native(bytes: &[u8], owner: &mut store::io::control::NativeSnapshotDecodeOwner<'_, '_>) -> semio_framework_value::RetainedWorkOutcome<Self, store::io::control::NativeSnapshotFailure> {
        store::decode_presence_json(bytes, owner)
    }
}
//#endregion 🔖️Presence

impl pack::snapshot::ArtifactDsl for Nest2dPresence {
    const EXTENSION: &'static str = Self::__DSL_EXTENSION;
    fn envelope_id() -> &'static str {
        Self::__DSL_ENVELOPE_ID
    }
    fn parse_dsl(text: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let body = match store::semio_format::split_text_preamble(text) {
            Ok((_, rest)) => rest,
            Err(_) => text,
        };
        if body.trim().is_empty() {
            return Ok(Self::default());
        }
        let record = semio_framework_dsl_record::parse(body, &Self::__dsl_spec(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Document })?;
        Self::__dsl_from_record(&record)
    }
    fn print_dsl(&self) -> String {
        let body = semio_framework_dsl_record::print(&self.__dsl_to_record(), &Self::__dsl_spec(), semio_framework_dsl_record::JoinMode::Document);
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid envelope_id");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

impl pack::snapshot::ArtifactPack for Nest2dPresence {
    fn encode_pack_with(&self, options: &store::PackEncodeOptions) -> Result<Vec<u8>, store::PackError> {
        let inner = store::pack_rt::encode_document(&Self::__dsl_spec(), &self.__dsl_to_record(), options)?;
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1).map_err(|error| store::PackError::from(error.into_value_error()))?;
        Ok(store::semio_format::wrap_binary(&envelope, &inner))
    }
    fn decode_pack_with(bytes: &[u8], options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if bytes.is_empty() {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary(bytes).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {0}.pack v1, got {1} / Pack-Umschlag passt nicht: erwartet {0}.pack v1, erhalten {1}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn decode_pack_from_source<S: semio_framework_value::ByteReadSource + ?Sized>(source: &S, options: &store::PackDecodeOptions) -> Result<Self, store::PackError> {
        if source.byte_len() == 0 {
            return Ok(Self::default());
        }
        let (envelope, inner) = store::semio_format::unwrap_binary_source(source).map_err(|error| store::PackError::from(error.into_value_error()))?;
        if !envelope.matches_identity(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Pack, 1) {
            return Err(store::PackError::from(semio_framework_value::ValueError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("pack envelope mismatch: expected {0}.pack v1, got {1} / Pack-Umschlag passt nicht: erwartet {0}.pack v1, erhalten {1}", <Self as pack::snapshot::ArtifactDsl>::envelope_id(), envelope.binary_token()))));
        }
        let (record, _report) = store::pack_rt::decode_document_from_source(&inner, &Self::__dsl_spec(), options)?;
        Self::__dsl_from_record(&record).map_err(store::os_store::serialization::text_error_to_pack_error)
    }
    fn record_spec() -> Option<semio_framework_dsl_record::RecordSpec> {
        Some(Self::__dsl_spec())
    }
}

impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Nest2dPresence {
    fn reference_snapshot_codec() -> Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>> {
        Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())
    }
}

/// 🔺️ Field-sparse diff of [`Nest2dPresence`]: each field is an optional absolute value.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", default)]
pub struct Nest2dPresenceDiff {
    pub selection: Option<Vec<String>>,
    pub held: Option<Vec<String>>,
    pub hovered: Option<String>,
    pub cursor: Option<Vec<f64>>,
}

impl protocol::DiffAlgebra<Nest2dPresence> for Nest2dPresenceDiff {
    fn is_empty(&self) -> bool {
        self.selection.is_none() && self.held.is_none() && self.hovered.is_none() && self.cursor.is_none()
    }
}

impl protocol::ColdDiffAlgebra<Nest2dPresence> for Nest2dPresenceDiff {
    fn inverse(&self, base: &Nest2dPresence) -> Self {
        Self { selection: self.selection.as_ref().map(|_| base.selection.clone()), held: self.held.as_ref().map(|_| base.held.clone()), hovered: self.hovered.as_ref().map(|_| base.hovered.clone()), cursor: self.cursor.as_ref().map(|_| base.cursor.clone()) }
    }
}

impl protocol::MutationDiff<Nest2dPresence> for Nest2dPresenceDiff {}

impl protocol::ColdMutationDiff<Nest2dPresence> for Nest2dPresenceDiff {
    fn absorb(&mut self, later: Self) {
        if later.selection.is_some() {
            self.selection = later.selection;
        }
        if later.held.is_some() {
            self.held = later.held;
        }
        if later.hovered.is_some() {
            self.hovered = later.hovered;
        }
        if later.cursor.is_some() {
            self.cursor = later.cursor;
        }
    }

    fn apply(&self, unpublished: &mut Nest2dPresence, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let mut next = unpublished.clone();
        if let Some(value) = &self.selection {
            next.selection.clone_from(value);
        }
        if let Some(value) = &self.held {
            next.held.clone_from(value);
        }
        if let Some(value) = &self.hovered {
            next.hovered.clone_from(value);
        }
        if let Some(value) = &self.cursor {
            next.cursor.clone_from(value);
        }
        *unpublished = next;
        Ok(())
    }
}

//#region 🔖️Mutation
/// 👥️ Every change of this client's presence.
#[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum Nest2dPresenceMutation {
    #[dsl(key = "selection")]
    SetSelection { keys: Vec<String> },
    #[dsl(key = "held")]
    SetHeld { keys: Vec<String> },
    #[dsl(key = "pointer")]
    SetPointer { hovered: String, cursor: Vec<f64> },
}

impl Mutation<Nest2dPresence> for Nest2dPresenceMutation {
    type Diff = Nest2dPresenceDiff;

    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence/set-selection",
        semantic_kind: "set-selection",
        display_name: "SetSelection",
        emoji: "👥",
        aggregate_variant: "SetSelection",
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
        owner: "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence/set-held",
        semantic_kind: "set-held",
        display_name: "SetHeld",
        emoji: "👥",
        aggregate_variant: "SetHeld",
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
        owner: "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/👥️presence/set-pointer",
        semantic_kind: "set-pointer",
        display_name: "SetPointer",
        emoji: "👥",
        aggregate_variant: "SetPointer",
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
            Self::SetSelection { .. } => &Self::DESCRIPTORS[0],
            Self::SetHeld { .. } => &Self::DESCRIPTORS[1],
            Self::SetPointer { .. } => &Self::DESCRIPTORS[2],
        }
    }
}

impl protocol::ColdMutation<Nest2dPresence> for Nest2dPresenceMutation {
    type ReferenceDiff = Nest2dPresenceDiff;
    fn diff(&self, base: &Nest2dPresence) -> protocol::MutationOutcome<Nest2dPresenceDiff> {
        protocol::MutationOutcome::new(match self {
            Self::SetSelection { keys } => Nest2dPresenceDiff { selection: (base.selection != *keys).then(|| keys.clone()), ..Default::default() },
            Self::SetHeld { keys } => Nest2dPresenceDiff { held: (base.held != *keys).then(|| keys.clone()), ..Default::default() },
            Self::SetPointer { hovered, cursor } => Nest2dPresenceDiff { hovered: (base.hovered != *hovered).then(|| hovered.clone()), cursor: (base.cursor != *cursor).then(|| cursor.clone()), ..Default::default() },
        })
    }
    fn inverse(&self, base: &Nest2dPresence) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        Ok(vec![match self {
            Self::SetSelection { .. } => Self::SetSelection { keys: base.selection.clone() },
            Self::SetHeld { .. } => Self::SetHeld { keys: base.held.clone() },
            Self::SetPointer { .. } => Self::SetPointer { hovered: base.hovered.clone(), cursor: base.cursor.clone() },
        }])
    }
}

impl protocol::OpText for Nest2dPresenceMutation {
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        for (keyword, spec_fn) in &variants {
            let probe = format!("{keyword} ");
            if line == keyword.as_str() || line.starts_with(&probe) {
                let body = if line.len() > keyword.len() { line[keyword.len()..].trim_start() } else { "" };
                let record = semio_framework_dsl_record::parse(body, &(spec_fn.ordinary)(), &semio_framework_dsl_record::ParseOptions { limits: semio_framework_diagnostic::Limits::default(), mode: semio_framework_dsl_record::SourceMode::Inline })?;
                return <Self as semio_framework_dsl_record::DslVariants>::from_named_record(keyword, &record);
            }
        }
        Err(semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, format!("unknown operation line '{line}'"), semio_framework_diagnostic::TextSpan::at(1, 1)))
    }
    fn print_op(&self) -> String {
        let (keyword, record) = <Self as semio_framework_dsl_record::DslVariants>::to_named_record(self);
        let variants = <Self as semio_framework_dsl_record::DslVariants>::variants();
        let spec_fn = variants.iter().find(|(k, _)| k == &keyword).map(|(_, s)| *s).expect("variant spec must exist for its own keyword");
        let body = semio_framework_dsl_record::print(&record, &(spec_fn.ordinary)(), semio_framework_dsl_record::JoinMode::Inline);
        if body.is_empty() {
            keyword
        } else {
            format!("{keyword} {body}")
        }
    }
}

impl protocol::OpBinary for Nest2dPresenceMutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        dsl::variants_binary::encode_op(self)
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        dsl::variants_binary::decode_op(bytes)
    }
}
semio_os_kernel::original_ordinal_operation_receiving!(Nest2dPresenceMutation);
//#endregion 🔖️Mutation

//#region 🧹️Retirement
/// 👥️ Retirement of local and peer presence roots.
pub fn presence_retirement_factory() -> std::sync::Arc<dyn store::SnapshotRetirementFactory<Nest2dPresence>> {
    std::sync::Arc::new(semio_framework_value::SharedValueRetirementFactory::<Nest2dPresence>::default())
}

/// 🧹️ The close-lane disposer of the presence store.
pub fn presence_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::PresenceStore<Nest2dPresence, Nest2dPresenceMutation>>> {
    Box::new(semio_plugin::PresenceStoreOwnedDisposer::new(std::sync::Arc::new(Nest2dPresence::default()), |presence| presence.selection.is_empty() && presence.held.is_empty() && presence.hovered.is_empty() && presence.cursor.is_empty()).expect("the default presence root holds no heap data"))
}
//#endregion 🧹️Retirement

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
