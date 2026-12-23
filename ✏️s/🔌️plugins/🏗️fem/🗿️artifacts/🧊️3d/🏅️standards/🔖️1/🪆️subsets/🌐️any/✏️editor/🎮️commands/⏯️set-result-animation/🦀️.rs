//! 📦️ payload, the field vocabulary and the playback step are the ONE FEM implementation in the fem 2d crate
//! ⏯️ Fem3d play app command — `result-animation`: the fem 3d results window as a [`FemPlaybackTransport`]. The
//! (`semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation`).

use semio_s_fem_app_surface::FemPlaybackPatch;
use semio_s_fem_app_surface::FemPlaybackSettings;
use semio_s_artifact_fem_3d_editor_results_window::editor::fem3d::modes::edit::windows::results;
use semio_s_artifact_fem_3d_mutations::standards::v1::subsets::any::schema::mutations::Fem3dMutation;
use semio_plugin::ArtifactView;
use semio_plugin::ConfigView;
use semio_plugin::Emit;
use semio_plugin::Fault;
use semio_plugin::NoConfig;
use semio_plugin::NoConfigMutation;
use semio_plugin::ViewModel;
use semio_plugin::WindowConfigMutation;
pub use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::apply_field;
pub use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::merge;
pub use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::playback_transient_target;
pub use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::rearm_effect;
pub use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::result_animation_arguments;
pub use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::set_result_animation_step;
pub use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::FemPlaybackStep;
pub use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::FemPlaybackTransport;
pub use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::SetResultAnimation;
pub use semio_s_artifact_fem_2d_editor::editor::fem2d::commands::set_result_animation::TICK_ACTION;

type Fem3dSnapshot = semio_s_artifact_fem_3d_model::standards::v1::subsets::any::schema::snapshot::Fem3dSnapshot;

/// 🧊️ The fem 3d results window as a playback transport.
pub struct Fem3dResultsPlayback;

impl FemPlaybackTransport for Fem3dResultsPlayback {
    type Mutation = Fem3dMutation;
    type Config = results::config::Fem3dResultsWindowConfig;
    type Owner = results::transient::Fem3dResultsWindowTransientOwner;
    const REARM_REQUEST: u64 = 143;

    fn current(cfg: &ConfigView<'_, NoConfig>) -> Self::Config {
        results::config::current(cfg)
    }

    fn settings(config: &Self::Config) -> FemPlaybackSettings {
        config.animation
    }

    fn with_settings(config: &Self::Config, animation: FemPlaybackSettings) -> Self::Config {
        Self::Config { animation, ..config.clone() }
    }

    fn addressed_window_id(cfg: &ConfigView<'_, NoConfig>, view: &ViewModel, requested: Option<&str>) -> Result<String, Fault> {
        results::config::addressed_window_id(cfg, view, requested)
    }

    fn addressed_playback(window_id: &str, patch: FemPlaybackPatch) -> WindowConfigMutation {
        results::config::addressed_playback(window_id, patch)
    }

    fn captured(cfg: &ConfigView<'_, NoConfig>) -> Option<Self::Config> {
        results::config::captured(cfg)
    }

    fn remembered(window_id: &str) -> Option<Self::Config> {
        results::config::remembered(window_id)
    }

    fn remember(window_id: &str, config: &Self::Config) {
        results::config::remember(window_id, config)
    }

    /// 🪟️ The results body and the panel that reads its transport.
    fn dirty_scope() -> semio_framework::kernel::UiDirtyScope {
        semio_framework::kernel::UiDirtyScope::Partial { window_bodies: vec![results::FEM3D_BODY_RESULTS.to_owned()], panel_bodies: vec![semio_s_artifact_fem_3d_editor_panels::editor::fem3d::panels::results::BODY_KEY.to_owned()], utilities: false, tools: false, engagements: false, measures: false, labels: false }
    }
}

pub fn handle(_payload: &SetResultAnimation, _doc: &ArtifactView<'_, Fem3dSnapshot>, _cfg: &ConfigView<'_, NoConfig>) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    Err(Fault::from("fem.result-animation.window-context-required"))
}

/// 🗂️ Merges the gesture into the addressed fem 3d results window's playback state (batch route: no clock).
pub fn handle_window(payload: &SetResultAnimation, _doc: &ArtifactView<'_, Fem3dSnapshot>, cfg: &ConfigView<'_, NoConfig>, view: &ViewModel) -> Result<Emit<Fem3dMutation, NoConfigMutation>, Fault> {
    set_result_animation_step::<Fem3dResultsPlayback>(payload, cfg, view, None).map(|step| step.emit)
}

//#region 🧪️Tests
//#endregion 🧪️Tests
