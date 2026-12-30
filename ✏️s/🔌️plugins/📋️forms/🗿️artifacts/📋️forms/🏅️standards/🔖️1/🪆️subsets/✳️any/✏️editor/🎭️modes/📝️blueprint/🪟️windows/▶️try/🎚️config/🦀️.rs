//! 🎚️ Persisted local configuration for one exact Forms Try window.

use semio_framework_value_derive::{FromValue, ToValue};

#[derive(semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::RetainedClone)]
#[value(rename_all = "camelCase")]
#[dsl(layout = "lines")]
#[artifact(id = "s.forms.forms.try-window-config", extension = "formstrywindowcfg")]
pub struct FormsTryWindowConfig {
    pub current_step_index: u32,
    #[value(skip_serializing_if = "Option::is_none")]
    pub submitted_response_id: Option<String>,
    #[value(default, skip_serializing_if = "is_first")]
    pub current_page: u32,
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub started: bool,
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub reviewing: bool,
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub attempted: bool,
    /// 🔁️ Refused Next or Submit presses, so the first problem is focused again on every one.
    #[value(default, skip_serializing_if = "is_first")]
    pub refusals: u32,
    /// 🗒️ The questions as the respondent saw them when the first answer was kept.
    #[value(default, skip_serializing_if = "String::is_empty")]
    pub seen_json: String,
    /// 💾️ The unfinished answers as one JSON object, without file contents.
    #[value(default, skip_serializing_if = "String::is_empty")]
    pub answers_json: String,
    /// 🎲️ Orders this session's shuffled questions and choices; zero until the session keeps it.
    #[value(default, skip_serializing_if = "is_first")]
    pub shuffle_seed: u32,
    /// 📬️ The submitted response was seen in the form, so it stays submitted even after its author discards it.
    #[value(default, skip_serializing_if = "std::ops::Not::not")]
    pub delivered: bool,
}

fn is_first(page: &u32) -> bool { *page == 0 }





/// 📜️ Record-backed text form — the derived `__dsl_spec` grammar inside this window kind's semio
/// text envelope, the same shape every sibling window config prints.


/// 🎒️ Record-backed pack form. `record_spec` is what the retained window-config loader reads to
/// decode a mounted pack field-by-field; returning `None` here would fail every retained load of
/// this window kind with `WindowConfigPackLoadDiagnostic::TypedState`.

impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for FormsTryWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

impl store::os_store::codec_registry::native_snapshot::OriginalArtifactPackReceiving for FormsTryWindowConfig {
    type Receiving = store::os_store::codec_registry::native_snapshot::OriginalSnapshotRecordReceiving<Self>;

    fn original_pack_birth_demand() -> semio_framework_value::RetirementDemand {
        semio_framework_value::RetirementDemand { copy_bytes: std::mem::size_of::<Self::Receiving>(), depth: 1, ..Default::default() }
    }

    fn admit_original_pack(source: &[u8], limits: protocol::PackLimits, native: &semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant) -> Result<Option<(Self::Receiving, semio_framework_value::RetainedCloneProgress)>, semio_framework_value::ValueError> {
        Self::Receiving::admit(source, <Self as pack::snapshot::ArtifactDsl>::envelope_id(), limits, native, grant)
    }
}

semio_os_kernel::config_record! {
    record: FormsTryWindowConfig,
    diff: FormsTryWindowConfigDiff,
    set: FormsTryWindowConfigMutation,
    owner: "✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/📝️blueprint/🪟️windows/▶️try",
    payload_schema: "forms.try-window-config",
    emoji: "🎚️",
    fields: {
        current_step_index: u32 => SetCurrentStepIndex "set-current-step-index",
        submitted_response_id: Option<String> => SetSubmittedResponseId "set-submitted-response-id",
        current_page: u32 => SetCurrentPage "set-current-page",
        started: bool => SetStarted "set-started",
        reviewing: bool => SetReviewing "set-reviewing",
        attempted: bool => SetAttempted "set-attempted",
        refusals: u32 => SetRefusals "set-refusals",
        seen_json: String => SetSeenJson "set-seen-json",
        answers_json: String => SetAnswersJson "set-answers-json",
        shuffle_seed: u32 => SetShuffleSeed "set-shuffle-seed",
        delivered: bool => SetDelivered "set-delivered",
    },
}





pub struct FormsTryWindowConfigOwner;

impl semio_plugin::WindowConfigOwner for FormsTryWindowConfigOwner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = super::FORMS_PLAY_WINDOW_TRY;
    const SCHEMA: &'static str = "forms.try-window-config";
    const MAXIMUM_PUBLICATION_BYTES: usize = 1_048_576;
    type State = FormsTryWindowConfig;
    type Mutation = FormsTryWindowConfigMutation;
    type Edit = semio_plugin::app::WindowConfigApplyEdit<FormsTryWindowConfig, FormsTryWindowConfigMutation>;
    const MAXIMUM_PREPARATION_DEPTH: usize = 64;
    fn build_retained_edit() -> std::sync::Arc<Self::Edit> { std::sync::Arc::new(semio_plugin::app::WindowConfigApplyEdit::new()) }
    fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand { semio_plugin::bounded_window_config_preparation_source_birth::<Self>() }
    fn build_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_store_owners::<Self>(grant) }
    fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_preparation_factory::<Self>() }
    fn native_pair_demands() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> {
        Ok(semio_plugin::window_config_native_pair_demands::<Self::State>())
    }
    fn admit_native_pair(pack: &[u8], spr: &[u8], pack_limits: protocol::PackLimits, history_limits: store::os_store::codec_registry::native_snapshot::OriginalArtifactHistoryReadLimits, native: &mut semio_framework_value::NativeDecodeControl<'_>, grant: semio_framework_value::RetainedCloneGrant, output: &mut Option<Box<dyn semio_plugin::WindowConfigNativePairReceiving<Self::State>>>) -> Result<semio_framework_value::RetainedCloneProgress, store::os_store::codec_registry::native_snapshot::OriginalArtifactPairFailure> {
        semio_plugin::admit_window_config_native_pair::<Self::State>(pack, spr, pack_limits, history_limits, native, grant, output)
    }
    fn native_operation_wire() -> store::os_store::ArtifactOperationWire<Self::Mutation> {
        store::os_store::ArtifactOperationWire::canonical().with_original_encoded_binary_receiving()
    }
    fn store_disposer_birth() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { semio_plugin::bounded_window_config_store_disposer_birth::<Self>() }
    fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> { semio_plugin::bounded_window_config_store_disposer::<Self>() }
}

pub fn register(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), semio_plugin::Fault> {
    registry.register::<FormsTryWindowConfigOwner>()
}

pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> FormsTryWindowConfig {
    snapshot.and_then(|snapshot| snapshot.get::<FormsTryWindowConfigOwner>()).cloned().unwrap_or_default()
}

pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> FormsTryWindowConfig { from_snapshot(view.window) }

pub fn addressed(view: &semio_plugin::ViewModel, base: &FormsTryWindowConfig, config: FormsTryWindowConfig) -> Result<Vec<semio_plugin::WindowConfigMutation>, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("forms-try-window-required"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::from("forms-try-window-stale"))?;
    if kind != super::FORMS_PLAY_WINDOW_TRY { return Err(semio_plugin::Fault::from("forms-try-window-kind-required")); }
    Ok(FormsTryWindowConfigMutation::setting(base, &config).into_iter().map(|mutation| semio_plugin::WindowConfigMutation::of::<FormsTryWindowConfigOwner>(id, mutation)).collect())
}



//#region 🪢️TaxonomyMounts

//#endregion 🪢️TaxonomyMounts

#[path="🚪️io/📝️text/🧬️mutations/🦀️.rs"]
mod field_set_text_io;

#[path="🚪️io/💾️binary/🧬️mutations/🦀️.rs"]
mod field_set_binary_io;

#[path="🚪️io/📝️text/📸️snapshot/🦀️.rs"]
mod text_snapshot_io;

#[path="🚪️io/💾️binary/📸️snapshot/🦀️.rs"]
mod binary_snapshot_io;
