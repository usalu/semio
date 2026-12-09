//! 📶️ App-level XLSX operation progress and cancellation.

use semio_plugin::kernel::UiDirtyScope;
use semio_plugin::{ArtifactOperationProgress, ComponentTree, PanelGroup, PanelTabDefinition, PanelTabKind, UiAssemblyResult};
use semio_ui_locale::{Locale, LocalizedLabel};

pub const BODY_KEY: &str = "s.stdio.xlsx.activity";

/// 📶️ Operation progress and cancellation are app-wide shell status, so the tab fills the status slot and no Tool.
pub const SLOT: semio_plugin::PanelSlot = semio_plugin::PanelSlot::Status;

/// 📋️ Declares one activity surface for the entire workbook editor.
pub fn panel() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(BODY_KEY.into()),
        label: LocalizedLabel::native("Activity", "Aktivität"),
        group: PanelGroup::Workbench,
        body_key: Some(BODY_KEY.into()),
        children: Vec::new(),
    }
}

/// 🔄️ Refreshes the activity tab when an operation advances.
pub fn progress_scope() -> UiDirtyScope {
    UiDirtyScope::Partial {
        window_bodies: Vec::new(),
        panel_bodies: vec![BODY_KEY.into()],
        utilities: false,
        tools: false,
        engagements: false,
        measures: false,
        labels: false,
    }
}

/// 🧯️ Renders the workbook's operations and their cancellation controls.
pub fn render(operations: &[ArtifactOperationProgress], controller: &str, locale: Locale) -> UiAssemblyResult<ComponentTree> {
    semio_plugin::app::operation_progress::operation_progress_controls(operations, controller, locale)
        .map(semio_plugin::built_to_component_tree)
}
