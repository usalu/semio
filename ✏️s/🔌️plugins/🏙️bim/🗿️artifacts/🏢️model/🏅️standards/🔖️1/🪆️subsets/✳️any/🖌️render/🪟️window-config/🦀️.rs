//! 🪟️ The macros of every persisted-local configuration of the BIM surfaces: given a `DslRecord` + `DslArtifact` state struct they
//! derive the text/pack codecs, the sparse per-field diff, the `Replace` mutation (a `replace-<entity>` kind: payload is the window's whole configuration,
//! diff is only the fields that differ from the base, inverse is the same kind carrying the base configuration), the op codecs, the window-config owner
//! and the three accessors (`current`, `from_snapshot`, `addressed`). Editor and viewer windows share it; each invocation owns its module.

/// 🗃️ Declares one persisted configuration record: its sparse diff (`store::sparse_record_diff!`), its `ConfigRecord` mark, its text and pack codecs, its `Replace` mutation (payload is
/// the whole record, diff only the fields that differ, inverse the same kind carrying the base) and the op codecs. A window configuration adds its owner through [`bim_window_config!`]; the
/// app configuration is this record alone.
#[macro_export]
macro_rules! bim_config_record {
    (config: $config:ident, diff: $diff:ident, mutation: $mutation:ident, kind: $kind:literal, schema: $schema:literal, owner_path: $path:literal, display: $display:literal, fields: { $($field:ident : $ty:ty),+ $(,)? } $(,)?) => {
        impl store::ConfigRecord for $config {}

        store::sparse_record_diff! { record: $config, diff: $diff, fields: { $($field: $ty),+ } }

        impl pack::snapshot::ArtifactDsl for $config {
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
                let envelope = store::semio_format::SemioEnvelope::from_envelope_id(<Self as pack::snapshot::ArtifactDsl>::envelope_id(), store::semio_format::Component::Dsl, 1).expect("valid BIM window configuration envelope");
                store::semio_format::wrap_text(&envelope, &body)
            }
        }

        impl pack::snapshot::ArtifactPack for $config {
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
impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for $config {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

        /// 📦️ Payload of `Replace`: the window's whole configuration under the wire field `config`.
        #[derive(semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
        #[canonical_json(owner = semio_framework_pack_json)]
        #[value(rename_all = "camelCase")]
        pub struct Replace {
            pub config: $config,
        }

        #[derive(semio_framework_value::RetireOwned, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree, Clone, Debug, PartialEq, semio_framework_value_derive::ToValue, semio_framework_value_derive::FromValue)]
        #[canonical_json(owner = semio_framework_pack_json)]
        #[value(tag = "kind", rename_all = "kebab-case")]
        pub enum $mutation {
            Replace(Replace),
        }

        impl store::snapshot_clone_preparation::ConfigApplyMutation<$config> for $mutation {
            fn exchange(self, post: &mut $config) -> Result<Self, (semio_framework_value::ValueError, Self)> {
                Ok(match self {
                    Self::Replace(Replace { config }) => Self::Replace(Replace { config: std::mem::replace(post, config) }),
                })
            }
        }

        impl protocol::Mutation<$config> for $mutation {
            type Diff = $diff;
            const DESCRIPTORS: &'static [protocol::MutationLeafDescriptor] = &[protocol::MutationLeafDescriptor {
                schema_version: 1,
                owner: $path,
                semantic_kind: $kind,
                display_name: $display,
                emoji: "🎚️",
                aggregate_variant: "Replace",
                payload_schema: $schema,
                text_opcode: None,
                binary_tag: None,
                invertibility: protocol::MutationInvertibility::ExplicitMutation,
                diff_participation: protocol::MutationDiffParticipation::Detect,
                outcome_classes: &[protocol::MutationOutcomeClass::Applied],
                composition: protocol::MutationComposition::Atomic,
                required_language_surfaces: &[protocol::MutationLanguageSurface::Rust, protocol::MutationLanguageSurface::JsonSchema],
            }];
            fn descriptor(&self) -> &'static protocol::MutationLeafDescriptor {
                &Self::DESCRIPTORS[0]
            }
        }

        impl protocol::ColdMutation<$config> for $mutation {
            type ReferenceDiff = $diff;

            fn diff(&self, base: &$config) -> protocol::MutationOutcome<Self::ReferenceDiff> {
                let Self::Replace(Replace { config }) = self;
                protocol::MutationOutcome::new(<$diff>::changing(base, config))
            }
            fn inverse(&self, base: &$config) -> Result<Vec<Self>, semio_framework_value::ValueError> {
                Ok(vec![Self::Replace(Replace { config: base.clone() })])
            }
        }

        impl protocol::OpText for $mutation {
            fn print_op(&self) -> String {
                semio_framework_pack_json::to_json_string(self)
            }
            fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
                semio_framework_pack_json::from_json_str(line, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| semio_framework_diagnostic::TextError::from_value_error(error, semio_framework_diagnostic::TextSpan::at(1, 1)))
            }
        }

        impl protocol::OpBinary for $mutation {
            fn encode_op(&self) -> Result<Vec<u8>, protocol::ProtocolError> {
                Ok(store::pack_rt::encode_pack_value(&semio_framework_value::ToValue::to_value(self)))
            }
            fn decode_op(bytes: &[u8]) -> Result<Self, protocol::ProtocolError> {
                let value = store::pack_rt::decode_pack_value(bytes).map_err(protocol::ProtocolError::from)?;
                semio_framework_value::FromValue::from_value(store::pack_rt::renormalize_whole_number_floats(value)).map_err(|error| protocol::ProtocolError::Pack(store::PackError::from(error)))
            }
        }

        ::semio_os_kernel::original_pack_value_operation_receiving!($mutation);

        impl store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving for $config {
            type Receiving = store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;

            fn original_pack_birth_demand() -> semio_framework_value::RetirementDemand {
                semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() }
            }

            fn admit_original_pack(source: &[u8], limits: protocol::PackLimits, native: &semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
                Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
            }
        }
    };
}

/// 🪟️ Declares one window configuration: the record of [`bim_config_record!`], its `WindowConfigOwner` and the accessors.
#[macro_export]
macro_rules! bim_window_config {
    (config: $config:ident, diff: $diff:ident, mutation: $mutation:ident, owner: $owner:ident, window: $window:expr, schema: $schema:literal, owner_path: $path:literal, display: $display:literal, bytes: $bytes:expr, fields: { $($field:ident : $ty:ty),+ $(,)? } $(,)?) => {
        $crate::bim_config_record! { config: $config, diff: $diff, mutation: $mutation, kind: "set-window-config", schema: $schema, owner_path: $path, display: $display, fields: { $($field: $ty),+ } }

        pub struct $owner;

        impl semio_plugin::WindowConfigOwner for $owner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
            const WINDOW_KIND_ID: &'static str = $window;
            const SCHEMA: &'static str = $schema;
            const MAXIMUM_PUBLICATION_BYTES: usize = $bytes;
            type State = $config;
            type Mutation = $mutation;
            type Edit = semio_plugin::app::WindowConfigApplyEdit<Self::State, Self::Mutation>;
            const MAXIMUM_PREPARATION_DEPTH: usize = 64;
            fn native_pair_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
                Ok(semio_plugin::window_config_native_pair_demands::<Self::State>())
            }
            fn admit_native_pair(pack: &[u8], spr: &[u8], pack_limits: protocol::PackLimits, history_limits: store::os_store::codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits, native: &mut semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant, output: &mut Option<Box<dyn semio_plugin::WindowConfigNativePairReceiving<Self::State>>>) -> Result<semio_framework_value::RetainedCloneProgress, store::os_store::codec_registry::native_snapshot::OriginalArtifactPairFailure> {
                semio_plugin::admit_window_config_native_pair::<Self::State>(pack, spr, pack_limits, history_limits, native, grant, output)
            }
            fn native_operation_wire() -> store::os_store::ArtifactOperationWire<Self::Mutation> {
                store::os_store::ArtifactOperationWire::canonical().with_original_encoded_binary_receiving().with_original_target(store::os_store::whole_document_target::<Self::Mutation>)
            }
            fn build_retained_edit() -> std::sync::Arc<Self::Edit> {
                std::sync::Arc::new(semio_plugin::app::WindowConfigApplyEdit::new())
            }
            fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand { semio_plugin::bounded_window_config_preparation_source_birth::<Self>() }
            fn build_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_store_owners::<Self>(grant) }
            fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> {
                semio_plugin::bounded_window_config_preparation_factory::<Self>()
            }
            fn store_disposer_birth() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
                semio_plugin::bounded_window_config_store_disposer_birth::<Self>()
            }
            fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> {
                semio_plugin::bounded_window_config_store_disposer::<Self>()
            }
        }

        /// 🎚️ The addressed window's retained configuration, or the default while it has never been written.
        pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> $config {
            view.window::<$owner>().cloned().unwrap_or_default()
        }

        /// 🎚️ The retained configuration inside a tool job's window-config snapshot, or the default (also for a snapshot of another window kind).
        pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> $config {
            snapshot.filter(|snapshot| snapshot.window_kind_id() == $window).and_then(|snapshot| snapshot.get::<$owner>()).cloned().unwrap_or_default()
        }

        /// 🎚️ Binds `config` to the exact window instance the gesture came from; no window, a stale window or a foreign window kind is a refusal.
        pub fn addressed(view: &semio_plugin::ViewModel, config: $config) -> Result<semio_plugin::WindowConfigMutation, semio_plugin::Fault> {
            let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("bim-window-required"))?;
            let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::from("bim-window-stale"))?;
            if kind != $window {
                return Err(semio_plugin::Fault::from("bim-window-kind-mismatch"));
            }
            Ok(semio_plugin::WindowConfigMutation::of::<$owner>(id, $mutation::Replace(Replace { config })))
        }
    };
}

/// ⚖️ The laws every window configuration owes: the `Replace` mutation applies through its sparse diff, its concrete inverse restores the base, the inverse sums to
/// the negative diff, and the mutation and the state survive their text and binary codecs.
#[cfg(any(test, feature = "testkit"))]
pub async fn assert_window_config_laws<S, M>(base: &S, mutation: &M)
where
    S: pack::snapshot::ArtifactDsl + pack::snapshot::ArtifactPack + ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot + Clone + std::fmt::Debug + PartialEq + 'static,
    M: protocol::Mutation<S> + protocol::ColdMutation<S> + protocol::OpText + protocol::OpBinary + Clone + std::fmt::Debug + PartialEq,
    M::ReferenceDiff: protocol::ColdDiffAlgebra<S>,
{
    let after = protocol::apply_diff_cold(mutation.diff(base).diff(), base).expect("the mutation applies");
    let restored = mutation.inverse(base).expect("the mutation has an inverse").into_iter().rev().fold(after.clone(), |state, inverse| protocol::apply_diff_cold(inverse.diff(&state).diff(), &state).expect("the inverse applies"));
    assert_eq!(&restored, base, "the concrete inverse restores the base");
    assert_eq!(M::parse_op(&mutation.print_op()).expect("op text parses"), *mutation);
    assert_eq!(M::decode_op(&mutation.encode_op().expect("op encodes")).expect("op decodes"), *mutation);
    assert_eq!(S::parse_dsl(&after.print_dsl()).expect("dsl parses"), after);
    assert_eq!(S::decode_pack(&after.encode_pack()).expect("pack decodes"), after);
    protocol::os_spr::protocol_laws::assert_mutation_inverse_sum_law(mutation, base).await;
}
