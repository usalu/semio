//! 🖱️ The model view's context menu: what the current granularity and open operation offer, through the framework menu
//! builder so labels, icons and shortcuts come from the declarations.

use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_kit::operation::{LowpolyOperation, OperationKind, OPERATION_PARAM};
use semio_s_artifact_lowpoly_lowpoly_view::{editor::lowpoly::terminology::lowpoly_play_labels, utility_params_value, MESH_GRANULARITY_OBJECT, MESH_INTERACTION_DOMAIN};
use semio_plugin::app::InteractionView;
use semio_plugin::{AppActionRegistry, ContextMenuItemSpec, Menu, ViewModel};
use semio_framework_value::DslValue;

fn row(id: &str, label: &str, icon: &str, shortcut: &str, action: &str, args: DslValue) -> ContextMenuItemSpec {
    ContextMenuItemSpec { id: id.to_string(), label: Some(label.to_string()), icon: Some(icon.to_string()), shortcut: Some(shortcut.to_string()), action: Some(action.to_string()), args: Some(args), ..Default::default() }
}

fn text(key: &str, value: &str) -> DslValue {
    DslValue::object([(key.to_string(), DslValue::String(value.to_string()))])
}

/// 🖱️ The menu rows for the dispatching view.
pub fn of(config: &LowpolyConfig, view_state: &ViewModel, interaction: &InteractionView<'_>, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
    let labels = lowpoly_play_labels(view_state);
    let empty = || DslValue::object(std::iter::empty::<(String, DslValue)>());
    let mut menu = Menu::of(registry, view_state);
    if LowpolyOperation::read(&utility_params_value(config), OPERATION_PARAM).is_some() {
        return menu
            .item(row("confirm", labels.confirm.as_str(), "check", "enter", "confirmOperation", empty()))
            .item(row("cancel", labels.cancel.as_str(), "x", "escape", "canvasEscape", empty()))
            .build();
    }
    let granularity = interaction.active_granularity(MESH_INTERACTION_DOMAIN).filter(|granularity| !granularity.is_empty()).unwrap_or(MESH_GRANULARITY_OBJECT);
    for kind in OperationKind::ALL {
        if kind.granularity().is_some_and(|needed| needed != granularity) {
            continue;
        }
        let (label, shortcut) = match kind {
            OperationKind::Extrude => (labels.extrude, "e"),
            OperationKind::Inset => (labels.inset, "i"),
            OperationKind::Bevel => (labels.bevel, "b"),
            OperationKind::LoopCut => (labels.loop_cut, "c"),
            OperationKind::Mirror => (labels.mirror, "m"),
            OperationKind::Decimate => (labels.decimate, "shift+d"),
            OperationKind::Snap => (labels.snap, "shift+g"),
            OperationKind::Subdivide => (labels.subdivide, "u"),
            OperationKind::Merge => (labels.merge, "shift+m"),
        };
        menu = menu.item(row(kind.id(), label.as_str(), "sliders-horizontal", shortcut, "startOperation", text("kind", kind.id())));
    }
    menu = menu.separator().command("duplicateObject").destructive_command("deleteSelection").separator();
    if granularity == MESH_GRANULARITY_OBJECT {
        for action in ["groupObjects", "ungroupObjects", "toggleObjectHidden", "toggleObjectLocked", "isolateSelection", "showAllObjects"] {
            menu = menu.command(action);
        }
        menu = menu.separator();
    }
    menu.item(row("frame-selection", labels.frame_selection.as_str(), "maximize-2", "f", "frameCamera", text("scope", "selection")))
        .item(row("frame-all", labels.frame_all.as_str(), "maximize-2", "shift+f", "frameCamera", text("scope", "all")))
        .item(row("projection", labels.toggle_projection.as_str(), "box", "alt+5", "cameraView", text("view", "toggleProjection")))
        .build()
}
