//! 📶️ Layout play app panel and window strip — the running typed operations (exports, imports) with their progress and Cancel.

use semio_framework_value::DslValue;
use semio_plugin::app::operation_progress::{operation_progress_controls, operation_progress_text};
use semio_plugin::kernel::UiDirtyScope;
use semio_plugin::{ActionDescriptor, ArtifactOperationProgress, BuiltNode, PanelGroup, PanelTabDefinition, PanelTabKind, UiAssemblyResult, WindowEngagement, WindowEngagementOption, WindowEngagementStatus, CANCEL_TYPED_OPERATION_ACTION_ID};
use semio_ui_locale::{Locale, LocalizedLabel, Terminology};

pub const LAYOUT_PLAY_BODY_ACTIVITY: &str = "layout.play.activity";

/// 📋️ The app-wide activity tab of the status slot.
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(LAYOUT_PLAY_BODY_ACTIVITY.into()), label: LocalizedLabel::native("Activity", "Aktivität"), group: PanelGroup::Workbench, body_key: Some(LAYOUT_PLAY_BODY_ACTIVITY.into()), children: Vec::new() }
}

/// 🔄️ What an operation's progress or retirement dirties: the activity tab and the window strips.
pub fn progress_scope() -> UiDirtyScope {
    UiDirtyScope::Partial { window_bodies: Vec::new(), panel_bodies: vec![LAYOUT_PLAY_BODY_ACTIVITY.into()], utilities: false, tools: false, engagements: true, measures: false, labels: false }
}

pub fn render(operations: &[ArtifactOperationProgress], controller: &str, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    operation_progress_controls(operations, controller, locale)
}

/// 🪧️ Puts one status line and one Cancel button per running operation into a window's strip, so nobody has to open a panel.
pub fn engage(engagement: &mut WindowEngagement, operations: &[ArtifactOperationProgress], controller: &str, locale: Locale) {
    for operation in operations {
        let label = operation.label.resolve(Terminology::Native, locale).to_string();
        let identity = format!("{:016x}", operation.operation_id);
        engagement.status.get_or_insert_with(Vec::new).push(WindowEngagementStatus {
            id: format!("layout-operation-{identity}"),
            text: format!("{label} · {}", operation_progress_text(locale, operation.completed_units, operation.total_units, operation.cancelling)),
        });
        let cancel = match locale {
            Locale::En => "Cancel",
            Locale::De => "Abbrechen",
        };
        let args = DslValue::object([("operationId".to_string(), DslValue::String(identity.clone())), ("generation".to_string(), DslValue::String(format!("{:016x}", operation.generation)))]);
        engagement.options.get_or_insert_with(Vec::new).push(WindowEngagementOption {
            id: format!("layout-operation-cancel-{identity}"),
            label: Some(format!("{cancel}: {label}")),
            icon_id: None,
            pressed: None,
            disabled: operation.cancelling.then_some(true),
            action: Some(ActionDescriptor { controller_id: controller.into(), action: CANCEL_TYPED_OPERATION_ACTION_ID.into(), args: Some(args) }),
        });
    }
}
