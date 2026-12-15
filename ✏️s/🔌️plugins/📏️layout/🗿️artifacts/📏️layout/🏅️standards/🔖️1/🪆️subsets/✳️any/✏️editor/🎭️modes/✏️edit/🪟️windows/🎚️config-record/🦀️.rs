//! 🧬️ The neutral window-config record shared by every layout window kind: the default page id, the framing request and the macro each window kind's configuration owner is generated from. No window kind's own state lives here.

use protocol::{ColdMutation as _, ColdMutationDiff as _, ColdDiffAlgebra as _};
use semio_framework_value_derive::{FromValue, ToValue};

pub const DEFAULT_PAGE_ID: &str = "page-1";

/// 📷️ A request that the host fits the window's measured viewport to world bounds once per `revision`; revision 0 is no request.
#[derive(Clone, Debug, Default, PartialEq, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct LayoutFraming {
    pub revision: u32,
    pub min_x: f64,
    pub min_y: f64,
    pub max_x: f64,
    pub max_y: f64,
    pub padding: f64,
}

impl LayoutFraming {
    /// 📷️ The request at `revision` that frames `bounds` (`[x, y, width, height]`).
    pub fn request(bounds: [f64; 4], padding: f64, revision: u32) -> Self {
        Self { revision, min_x: bounds[0], min_y: bounds[1], max_x: bounds[0] + bounds[2], max_y: bounds[1] + bounds[3], padding }
    }

    /// 🎬️ The host scene framing, absent until the first request.
    pub fn scene(&self) -> Option<semio_plugin::Canvas2dFraming> {
        (self.revision > 0).then(|| semio_plugin::Canvas2dFraming { revision: self.revision, bounds: [self.min_x, self.min_y, self.max_x, self.max_y], padding: self.padding })
    }
}

/// 🧬️ Generates one window kind's configuration state, owned-field patch, mutation, text and pack codecs and its `WindowConfigOwner` from one field list.
macro_rules! layout_window_config {
    (
        state: $state:ident, patch: $patch:ident, mutation: $mutation:ident, owner: $owner:ident, kind: $kind:path,
        artifact_id: $artifact_id:tt, extension: $extension:tt, schema: $schema:tt, descriptor_owner: $descriptor_owner:tt, display_name: $display_name:tt,
        fields: { $( $(#[$attr:meta])* $field:ident: $ty:ty = $default:expr ),* $(,)? }
    ) => {
#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::NativeReceive, Clone, Debug, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
#[dsl(layout = "lines")]
#[artifact(id = $artifact_id, extension = $extension)]
pub struct $state {
    $( $(#[$attr])* pub $field: $ty, )*
}

impl Default for $state {
    fn default() -> Self {
        Self { $( $field: $default ),* }
    }
}

/// 🩹 Owned-field patch of the window state: exactly the fields an update sets. It is both the update payload and the sparse diff.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase", default)]
pub struct $patch {
    $( pub $field: Option<$ty>, )*
}

impl $patch {
    /// 🩹 The patch that sets every field of `config`.
    pub fn replacing(config: &$state) -> Self {
        Self { $( $field: Some(config.$field.clone()) ),* }
    }

    /// 🔎️ This patch reduced to the fields that differ from `base`.
    pub fn against(&self, base: &$state) -> Self {
        Self {
            $( $field: self.$field.clone().filter(|value| *value != base.$field), )*
        }
    }
}

impl protocol::MutationDiff<$state> for $patch {}

impl protocol::ColdMutationDiff<$state> for $patch {
    fn absorb(&mut self, other: Self) {
        $( self.$field = other.$field.or_else(|| self.$field.take()); )*
    }

    fn apply(&self, unpublished: &mut $state, _capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let base = &*unpublished;
        *unpublished = $state {
            $( $field: self.$field.clone().unwrap_or_else(|| base.$field.clone()), )*
        };
        Ok(())
    }
}

impl protocol::DiffAlgebra<$state> for $patch {
    fn is_empty(&self) -> bool {
        true $( && self.$field.is_none() )*
    }
}

impl protocol::ColdDiffAlgebra<$state> for $patch {
    fn inverse(&self, base: &$state) -> Self {
        Self { $( $field: self.$field.as_ref().map(|_| base.$field.clone()) ),* }
    }
}

#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::NativeReceive)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "kind", rename_all = "kebab-case")]
pub enum $mutation {
    Update { patch: $patch },
}

impl protocol::Mutation<$state> for $mutation {
    type Diff = $patch;
    const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
        schema_version: 1,
        owner: $descriptor_owner,
        semantic_kind: "set-window-config",
        display_name: $display_name,
        emoji: "🎚️",
        aggregate_variant: "Update",
        payload_schema: $schema,
        text_opcode: None,
        binary_tag: None,
        invertibility: protocol::MutationInvertibility::ExplicitMutation,
        diff_participation: protocol::MutationDiffParticipation::Detect,
        outcome_classes: &[protocol::MutationOutcomeClass::Applied],
        composition: protocol::MutationComposition::Atomic,
        required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
    }];

    fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor { &Self::DESCRIPTORS[0] }
}

impl protocol::ColdMutation<$state> for $mutation {
    type ReferenceDiff = $patch;
    fn diff(&self, base: &$state) -> protocol::MutationOutcome<Self::ReferenceDiff> {
        let Self::Update { patch } = self;
        protocol::MutationOutcome::new(patch.against(base))
    }
    fn inverse(&self, base: &$state) -> Result<Vec<Self>, semio_framework_value::ValueError> {
        let Self::Update { patch } = self;
        let changed = patch.against(base);
        Ok(if changed == $patch::default() { Vec::new() } else { vec![Self::Update { patch: protocol::ColdDiffAlgebra::inverse(&changed, base) }] })
    }
}

impl store::snapshot_clone_preparation::ConfigApplyMutation<$state> for $mutation {
    fn exchange(self, post: &mut $state) -> Result<Self, (semio_framework_value::ValueError, Self)> {
        let Self::Update { mut patch } = self;
        $(
            if let Some(value) = patch.$field.as_mut() {
                std::mem::swap(value, &mut post.$field);
            }
        )*
        Ok(Self::Update { patch })
    }
    fn payload_bytes(&self) -> usize {
        let Self::Update { patch } = self;
        patch.active_page_id.as_ref().map_or(0, String::len)
    }
}

/// 📜️ Record-backed text form — the derived `__dsl_spec` grammar inside this window kind's semio
/// text envelope, the same shape every sibling window config prints.
impl pack::snapshot::ArtifactDsl for $state {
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
        let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid Layout window envelope");
        store::semio_format::wrap_text(&envelope, &body)
    }
}

/// 🎒️ Record-backed pack form. `record_spec` is what the retained window-config loader reads to
/// decode a mounted pack field-by-field; returning `None` here would fail every retained load of
/// this window kind with `WindowConfigPackLoadDiagnostic::TypedState`.
impl pack::snapshot::ArtifactPack for $state {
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
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for $state {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl store::ConfigRecord for $state {}

impl store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving for $state {
    type Receiving = store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;

    fn original_pack_birth_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() }
    }

    fn admit_original_pack(source: &[u8], limits: protocol::PackLimits, native: &semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}

impl protocol::OpText for $mutation {
    fn print_op(&self) -> String { semio_framework_pack_json::to_json_string(self) }
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        semio_framework_pack_json::from_json_str(line, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1)))
    }
}

semio_os_kernel::original_pack_value_operation_receiving!($mutation, raw);

impl protocol::OpBinary for $mutation {
    fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
        Ok(store::pack_rt::encode_wire_value(&semio_framework_value::ToValue::to_value(self)))
    }
    fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
        let value = store::pack_rt::decode_wire_value(bytes).map_err(|error| protocol::ProtocolError::Malformed { what: "artifact operation", offset: 0, detail: error.to_string() })?;
        semio_framework_value::FromValue::from_value(value).map_err(|error: semio_framework_value::ValueError| protocol::ProtocolError::Malformed { what: "artifact operation", offset: 0, detail: error.to_string() })
    }
}

        pub struct $owner;
        impl semio_plugin::WindowConfigOwner for $owner {
            fn initial_state_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
                Ok(semio_framework_value::RetirementDemand {
                    copy_bytes: 2 * std::mem::size_of::<Self::State>() + $crate::modes::edit::windows::config_record::DEFAULT_PAGE_ID.len(),
                    capacity_bytes: $crate::modes::edit::windows::config_record::DEFAULT_PAGE_ID.len(),
                    depth: 1,
                    ..Default::default()
                })
            }

            fn initial_state(grant: semio_framework_value::RetainedCloneGrant) -> Result<(Self::State, semio_framework_value::RetainedCloneProgress), semio_framework_value::ValueError> {
                let demand = Self::initial_state_demands()?;
                if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant, demand) {
                    return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit, "original window config birth is not funded"));
                }
                let state = Self::State::default();
                let capacity = state.active_page_id.capacity();
                Ok((state, semio_framework_value::RetainedCloneProgress {
                    copied_items: 1,
                    copied_bytes: demand.copy_bytes,
                    retained_capacity_bytes: capacity,
                    ..Default::default()
                }))
            }

    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
            const WINDOW_KIND_ID: &'static str = $kind;
            const SCHEMA: &'static str = $schema;
            const MAXIMUM_PUBLICATION_BYTES: usize = 65_536;
            type State = $state;
            type Mutation = $mutation;
            fn native_pair_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
                Ok(semio_plugin::window_config_native_pair_demands::<Self::State>())
            }

            fn admit_native_pair(pack: &[u8], spr: &[u8], pack_limits: protocol::PackLimits, history_limits: store::os_store::codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits, native: &mut semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant, output: &mut Option<Box<dyn semio_plugin::WindowConfigNativePairReceiving<Self::State>>>) -> Result<semio_framework_value::RetainedCloneProgress, store::os_store::codec_registry::native_snapshot::OriginalArtifactPairFailure> {
                semio_plugin::admit_window_config_native_pair::<Self::State>(pack, spr, pack_limits, history_limits, native, grant, output)
            }

            fn native_operation_wire() -> store::os_store::ArtifactOperationWire<Self::Mutation> {
                store::os_store::ArtifactOperationWire::canonical().with_original_wire_value_receiving()
            }

            type Edit = store::snapshot_clone_preparation::ConfigApplyEdit<$state, $mutation>;
            const MAXIMUM_PREPARATION_DEPTH: usize = 64;
            fn build_retained_edit() -> std::sync::Arc<Self::Edit> {
                std::sync::Arc::new(store::snapshot_clone_preparation::ConfigApplyEdit::new())
            }
            fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand { semio_plugin::bounded_window_config_preparation_source_birth::<Self>() }
    fn build_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_store_owners::<Self>(grant) }
            fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_preparation_factory::<Self>() }
            fn store_disposer_birth() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
                semio_plugin::bounded_window_config_store_disposer_birth::<Self>()
            }
            fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> { semio_plugin::bounded_window_config_store_disposer::<Self>() }
        }
    };
}

pub(crate) use layout_window_config;
