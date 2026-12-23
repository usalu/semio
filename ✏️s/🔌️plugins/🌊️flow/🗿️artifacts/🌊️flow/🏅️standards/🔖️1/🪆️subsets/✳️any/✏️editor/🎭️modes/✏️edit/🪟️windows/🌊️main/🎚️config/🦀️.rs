//! 🎚️ Persisted local configuration for one exact Flow main window.

#[path = "🧬️schema/🦀️.rs"]
mod schema;
pub use schema::*;

use semio_framework_artifact_flow_flow::CameraJson;

/// 🪆️ The cluster level a window shows: the clusters stepped into, each with the item and round chosen there.
#[derive(Default, serde::Deserialize)]
pub struct FlowClusterView {
    pub path: Vec<String>,
    #[serde(default)]
    pub picks: Vec<FlowClusterPick>,
    #[serde(default)]
    pub count: usize,
    /// 🚪️ Asks the surface to step to `path`; it answers with the view it then shows, which carries no such request.
    #[serde(default)]
    pub open: bool,
}

impl FlowClusterView {
    /// 👣️ One `(cluster, item, round)` per step down.
    pub fn level_picks(&self) -> Vec<(String, usize, usize)> {
        self.path.iter().enumerate().map(|(depth, id)| { let pick = self.picks.get(depth).copied().unwrap_or_default(); (id.clone(), pick.item, pick.round) }).collect()
    }
}

/// 🔢️ The instance of one cluster level a window shows.
#[derive(Clone, Copy, Default, serde::Deserialize)]
pub struct FlowClusterPick {
    pub item: usize,
    pub round: usize,
}

impl FlowMainWindowConfig {
    pub fn cluster_view(&self) -> FlowClusterView {
        serde_json::from_str(&self.cluster_view_json).unwrap_or_default()
    }
}








impl ::semio_os_kernel::os_store::serialization::ArtifactStoreSnapshot for FlowMainWindowConfig {
    fn reference_snapshot_codec()->Option<::semio_os_kernel::os_store::serialization::ArtifactReferenceSnapshotCodec<Self>>{Some(::semio_os_kernel::os_store::serialization::reference_snapshot_codec::<Self>())}


}

semio_os_kernel::config_record! {
    record: FlowMainWindowConfig,
    diff: FlowMainWindowConfigDiff,
    set: FlowMainWindowConfigMutation,
    owner: "✏️s/🔌️plugins/🌊️flow/🗿️artifacts/🌊️flow/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🌊️main",
    payload_schema: "flow.mainwindowconfig",
    emoji: "🎚️",
    fields: {
        preview_off_node_ids: Vec<String> => SetPreviewOffNodeIds "set-preview-off-node-ids",
        camera: CameraJson => SetCamera "set-camera",
        lod_mode: String => SetLodMode "set-lod-mode",
        proximity_distance: f64 => SetProximityDistance "set-proximity-distance",
        grid_visible: bool => SetGridVisible "set-grid-visible",
        grid_snap_enabled: bool => SetGridSnapEnabled "set-grid-snap-enabled",
        grid_factor: f64 => SetGridFactor "set-grid-factor",
        catalogue_sections_json: String => SetCatalogueSectionsJson "set-catalogue-sections-json",
        cluster_view_json: String => SetClusterViewJson "set-cluster-view-json",
        preview_display: String => SetPreviewDisplay "set-preview-display",
        preview_quality: String => SetPreviewQuality "set-preview-quality",
    },
}





pub struct FlowMainWindowConfigOwner;

impl semio_plugin::WindowConfigOwner for FlowMainWindowConfigOwner {
    fn initial_state_demands()->Result<semio_framework_value::RetirementDemand,semio_framework_value::ValueError>{Ok(semio_framework_value::RetirementDemand{copy_bytes:2*std::mem::size_of::<Self::State>(),depth:1,..Default::default()})}
    fn initial_state(grant:semio_framework_value::RetainedCloneGrant)->Result<(Self::State,semio_framework_value::RetainedCloneProgress),semio_framework_value::ValueError>{let d=Self::initial_state_demands()?;if !semio_framework_value::retained_clone::retained_clone_grant_admits(grant,d){return Err(semio_framework_value::ValueError::literal(semio_framework_value::ValueRefusalKind::WorkLimit,"original window config birth is not funded"))}Ok((Self::State::default(),semio_framework_value::RetainedCloneProgress{copied_items:1,copied_bytes:d.copy_bytes,..Default::default()}))}
    fn initial_state_pack_source(state:&Self::State)->Result<(&dyn semio_framework_dsl_record::native_encoding::FieldProjectionSource,semio_framework_dsl_record::BorrowedRecordSpec),semio_framework_value::ValueError>{Ok((state,<Self::State as semio_framework_dsl_record::BorrowedDslRecord>::RECORD))}
    const WINDOW_KIND_ID: &'static str = crate::editor::flow::editor_vocabulary::FLOW_PLAY_WINDOW_MAIN;
    const SCHEMA: &'static str = "flow.mainwindowconfig";
    const MAXIMUM_PUBLICATION_BYTES: usize = 65_536;
    type State = FlowMainWindowConfig;
    type Mutation = FlowMainWindowConfigMutation;
    type Edit = semio_plugin::app::WindowConfigApplyEdit<FlowMainWindowConfig, FlowMainWindowConfigMutation>;
    const MAXIMUM_PREPARATION_DEPTH: usize = 64;

    fn build_retained_edit() -> std::sync::Arc<Self::Edit> {
        std::sync::Arc::new(semio_plugin::app::WindowConfigApplyEdit::new())
    }

    fn preparation_source_birth() -> semio_framework_value::retained_clone::RetainedCloneBirthDemand { semio_plugin::bounded_window_config_preparation_source_birth::<Self>() }
    fn build_store_owners(grant: semio_framework_value::RetainedCloneGrant) -> Result<(store::os_store::document_store_owners::DocumentStoreOwners<Self::State, Self::Mutation>, semio_framework_value::RetainedCloneProgress), store::os_store::document_store_owners::DocumentStoreOwnersAdmissionError<Self::State, Self::Mutation>> { semio_plugin::bounded_window_config_store_owners::<Self>(grant) }
    fn build_one_item_preparation_factory() -> std::sync::Arc<dyn store::os_store::one_item_publication::ArtifactStoreOneItemPreparationFactory<Self::State, Self::Mutation>> {
        semio_plugin::bounded_window_config_preparation_factory::<Self>()
    }
    fn store_disposer_birth() -> Result<semio_framework_value::RetirementDemand, semio_framework_value::ValueError> { semio_plugin::bounded_window_config_store_disposer_birth::<Self>() }
    fn build_store_disposer() -> Box<dyn semio_plugin::ArtifactOwnedDisposer<store::ConfigStore<Self::State, Self::Mutation>>> {
        semio_plugin::bounded_window_config_store_disposer::<Self>()
    }
}

pub fn current<C>(view: &semio_plugin::ConfigView<'_, C>) -> FlowMainWindowConfig {
    view.window::<FlowMainWindowConfigOwner>().cloned().unwrap_or_default()
}

pub fn from_snapshot(snapshot: Option<&semio_plugin::WindowConfigSnapshot>) -> FlowMainWindowConfig {
    snapshot.and_then(|snapshot| snapshot.get::<FlowMainWindowConfigOwner>()).cloned().unwrap_or_default()
}

/// 🪟️ The window a request about the canvas addresses: the invoking main window, else the first one.
pub fn main_window(view: &semio_plugin::ViewModel) -> Option<&str> {
    let mains = || view.window_instances.iter().filter(|window| window.window_kind_id == crate::editor::flow::editor_vocabulary::FLOW_PLAY_WINDOW_MAIN);
    mains().find(|window| Some(window.id.as_str()) == view.window_id.as_deref()).or_else(|| mains().next()).map(|window| window.id.as_str())
}

/// 📬️ [`addressed`] to [`main_window`], for an action a panel offers about the canvas.
pub fn addressed_to_main(view: &semio_plugin::ViewModel, base: &FlowMainWindowConfig, config: FlowMainWindowConfig) -> Result<Vec<semio_plugin::WindowConfigMutation>, semio_plugin::Fault> {
    let mut target = view.clone();
    target.window_id = main_window(view).map(str::to_string);
    addressed(&target, base, config)
}

pub fn addressed(view: &semio_plugin::ViewModel, base: &FlowMainWindowConfig, config: FlowMainWindowConfig) -> Result<Vec<semio_plugin::WindowConfigMutation>, semio_plugin::Fault> {
    let id = view.window_id.as_deref().ok_or_else(|| semio_plugin::Fault::from("flow-main-window-required"))?;
    let kind = view.window_instances.iter().find(|window| window.id == id).map(|window| window.window_kind_id.as_str());
    if kind != Some(crate::editor::flow::editor_vocabulary::FLOW_PLAY_WINDOW_MAIN) {
        return Err(semio_plugin::Fault::from("flow-main-window-kind-required"));
    }
    Ok(FlowMainWindowConfigMutation::setting(base, &config).into_iter().map(|mutation| semio_plugin::WindowConfigMutation::of::<FlowMainWindowConfigOwner>(id, mutation)).collect())
}



#[path="🚪️io/📝️text/🧬️mutations/🦀️.rs"]
mod field_set_text_io;

#[path="🚪️io/💾️binary/🧬️mutations/🦀️.rs"]
mod field_set_binary_io;

#[path="🚪️io/📝️text/📸️snapshot/🦀️.rs"]
mod text_snapshot_io;

#[path="🚪️io/💾️binary/📸️snapshot/🦀️.rs"]
mod binary_snapshot_io;
