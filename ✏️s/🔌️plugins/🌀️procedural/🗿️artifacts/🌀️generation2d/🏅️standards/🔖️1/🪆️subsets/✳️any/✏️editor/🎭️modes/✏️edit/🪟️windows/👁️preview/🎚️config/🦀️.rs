//! 🎚️ Persisted local navigation for one exact Generation2d edit preview window.

#[path = "🧬️schema/🦀️.rs"] mod schema;
pub use schema::*;

impl Default for Generation2dEditPreviewWindowConfig {
    fn default() -> Self { Self { viewport: semio_os_kernel::Viewport2d::default() } }
}




impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for Generation2dEditPreviewWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

semio_os_kernel::config_record! {
    record: Generation2dEditPreviewWindowConfig,
    diff: Generation2dEditPreviewWindowConfigDiff,
    set: Generation2dEditPreviewWindowConfigMutation,
    owner: "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️preview",
    payload_schema: "procedural.generation2d.editpreviewwindowconfig",
    emoji: "🎚️",
    fields: {
        viewport: semio_os_kernel::Viewport2d => SetViewport "set-viewport",
    },
}









pub struct Generation2dEditPreviewWindowConfigOwner;

impl semio_plugin::WindowConfigOwner for Generation2dEditPreviewWindowConfigOwner {
    fn store_disposer_birth()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{semio_plugin::bounded_window_config_store_disposer_birth::<Self>()}
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = super::GENERATION2D_PLAY_WINDOW_PREVIEW;
    const SCHEMA: &'static str = "procedural.generation2d.editpreviewwindowconfig";
    const MAXIMUM_PUBLICATION_BYTES: usize = 4_096;
    type State = Generation2dEditPreviewWindowConfig;
    type Mutation = Generation2dEditPreviewWindowConfigMutation;
    type Edit = semio_plugin::app::WindowConfigApplyEdit<Generation2dEditPreviewWindowConfig, Generation2dEditPreviewWindowConfigMutation>;
    const MAXIMUM_PREPARATION_DEPTH: usize = 64;
    fn build_retained_edit() -> std::sync::Arc<Self::Edit> { std::sync::Arc::new(semio_plugin::app::WindowConfigApplyEdit::new()) }
    fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand { semio_plugin::bounded_window_config_preparation_source_birth::<Self>() }
    fn build_store_owners(grant: semio_framework_value::retained_clone::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::retained_clone::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_store_owners::<Self>(grant) }
    fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_preparation_factory::<Self>() }
    fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> { semio_plugin::bounded_window_config_store_disposer::<Self>() }
}

pub fn register(registry: &mut semio_plugin::WindowConfigOwnerRegistry) -> Result<(), semio_plugin::Fault> { registry.register::<Generation2dEditPreviewWindowConfigOwner>() }
pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> Generation2dEditPreviewWindowConfig { view.window::<Generation2dEditPreviewWindowConfigOwner>().cloned().unwrap_or_default() }
pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> Generation2dEditPreviewWindowConfig { snapshot.filter(|snapshot| snapshot.window_kind_id() == super::GENERATION2D_PLAY_WINDOW_PREVIEW).and_then(|snapshot| snapshot.get::<Generation2dEditPreviewWindowConfigOwner>()).cloned().unwrap_or_default() }
pub fn addressed(view: &semio_plugin::ViewModel, base: &Generation2dEditPreviewWindowConfig, config: Generation2dEditPreviewWindowConfig) -> Result<Vec<semio_plugin::WindowConfigMutation>, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("generation2d-edit-preview-window-required"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str()).ok_or_else(|| semio_plugin::Fault::from("generation2d-edit-preview-window-stale"))?;
    if kind != super::GENERATION2D_PLAY_WINDOW_PREVIEW { return Err(semio_plugin::Fault::from("generation2d-edit-preview-window-kind-required")); }
    Ok(Generation2dEditPreviewWindowConfigMutation::setting(base, &config).into_iter().map(|mutation| semio_plugin::WindowConfigMutation::of::<Generation2dEditPreviewWindowConfigOwner>(id, mutation)).collect())
}

#[path="🚪️io/📝️text/🧬️mutations/🦀️.rs"]
mod field_set_text_io;

#[path="🚪️io/💾️binary/🧬️mutations/🦀️.rs"]
mod field_set_binary_io;

#[path="🚪️io/📝️text/📸️snapshot/🦀️.rs"]
mod text_snapshot_io;

#[path="🚪️io/💾️binary/📸️snapshot/🦀️.rs"]
mod binary_snapshot_io;

#[cfg(test)]
#[test]
fn original_disposer_birth_is_supported() {
    assert!(<Generation2dEditPreviewWindowConfigOwner as semio_plugin::WindowConfigOwner>::store_disposer_birth().is_ok());
}
