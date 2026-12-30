//! 🎛️ App-surface live editor: the retained norm editor and its command jobs, the live editor wiring of gestures and lanes, and the retained-disposition and live-acceptance oracles, layered over every other app-surface crate.

#![allow(async_fn_in_trait, unused_imports)]

include!("../📋️prelude/🦀️.rs");

pub use semio_s_plugin_norm_app_surface_foundation::*;
pub use semio_s_plugin_norm_app_surface_live_core::*;
pub use semio_s_plugin_norm_app_surface_panels::*;
pub use semio_s_plugin_norm_app_surface_viewport3d as viewport3d;
pub use semio_s_plugin_norm_app_surface_visual_chrome::*;

/// 🧵️ Retained norm command output with empty application config and draft lanes.
pub type NormRetainedCommandResult<M> = Result<Emit<M, NoConfigMutation, semio_plugin::NoDraftMutation>, Fault>;

pub use semio_s_plugin_norm_app_surface_entity_editing as entity_editing;

#[path = "../🫧️live-lanes/🎛️editor-wiring/🦀️.rs"]
mod editor_wiring;
pub use editor_wiring::*;

#[path = "../🏭️command-and-tool-job-macros/🦀️.rs"]
mod command_and_tool_job_macros;

#[path = "../🧵️retained-commands/🦀️.rs"]
mod retained_commands;
pub use retained_commands::*;

#[path = "../🧵️retained-commands/📨️evaluation-request/🦀️.rs"]
mod evaluation_request;
pub use evaluation_request::*;

#[path = "../🧵️retained-commands/🎯️evaluation-selection/🦀️.rs"]
mod evaluation_selection;
pub use evaluation_selection::*;

#[path = "../📤️exchange-commands/🦀️.rs"]
mod exchange_commands;
pub use exchange_commands::*;

#[path = "../👁️viewer-surface/🦀️.rs"]
mod viewer_surface;
pub use viewer_surface::*;

#[cfg(any(test, feature = "compliance-testing"))]
//#region 🧵️RetainedDispositionOracle
#[path = "../🧪️tests/🔬️retained-disposition-oracle/🦀️.rs"]
pub mod retained_disposition_oracle;
//#endregion 🧵️RetainedDispositionOracle

/// 🏟️ The UI arena registration a law holds while it builds and projects UI nodes: the arena refuses a node built outside a registered lifetime, and a norm editor's own test crate does not depend on the UI values crate.
#[cfg(any(test, feature = "compliance-testing"))]
pub fn law_ui_arena() -> semio_ui_contract_values::testkit::UiArenaFixture {
    semio_ui_contract_values::testkit::UiArenaFixture::new()
}

/// 🧊️ Renders a viewer in its registered test arena and retires the tree after checking its 3D surface.
#[cfg(any(test, feature = "compliance-testing"))]
pub fn assert_viewport_surface(render: impl FnOnce() -> UiAssemblyResult<BuiltNode>) {
    fn has_surface(node: &BuiltNode) -> bool {
        matches!(&node.component, semio_ui_contract::Component::Surface(surface) if surface.kind == semio_ui_contract::SurfaceKind::World3d)
            || node.children.iter().any(has_surface)
    }
    let _arena = law_ui_arena();
    let tree = semio_plugin::built_to_component_tree(render().expect("viewer viewport renders"));
    assert!(semio_plugin::artifact_app_laws::observe_and_retire_fixture_tree(tree, has_surface), "viewer viewport contains a 3D surface");
}

#[cfg(any(test, feature = "compliance-testing"))]
#[path = "../🧪️tests/🔬️live-acceptance/🦀️.rs"]
mod live_acceptance;

#[cfg(any(test, feature = "compliance-testing"))]
#[path = "../🧪️tests/🔬️picker-choices/🦀️.rs"]
pub mod picker_choices;

#[cfg(any(test, feature = "compliance-testing"))]
#[path = "../🧪️tests/🔬️signature-windows/🦀️.rs"]
pub mod signature_windows;


pub use semio_s_plugin_norm_inspector_forms::*;

#[path = "../🪺️inspector-forms/plan.rs"]
mod inspector_form_plan;
pub use inspector_form_plan::*;

#[cfg(any(test, feature = "compliance-testing"))]
#[path = "../🪺️inspector-forms/🧪️tests/🧮️compiled/🦀️.rs"]
mod compiled_input_oracle;
#[cfg(any(test, feature = "compliance-testing"))]
pub use compiled_input_oracle::*;
