//! 🖱️ The context menu of the block 2D board and tree: what can be done to the selection, then what can be added.

use crate::edits::Selection;
use crate::terminology::block2d_labels;
use semio_framework_value::DslValue;
use semio_plugin::{AppActionRegistry, ContextMenuItemSpec, Menu, ViewModel};
use semio_s_artifact_block_2d_model::Block2dSnapshot;

fn row(id: &str, label: &str, icon: &str, action: &str, args: Option<DslValue>) -> ContextMenuItemSpec {
    ContextMenuItemSpec { id: id.into(), label: Some(label.into()), icon: Some(icon.into()), action: Some(action.into()), args, ..Default::default() }
}

fn object<const N: usize>(members: [(&str, &str); N]) -> DslValue {
    DslValue::object(members.map(|(key, value)| (key.to_string(), DslValue::String(value.to_string()))))
}

/// 📜️ The rows for `selection`; clipboard rows carry the framework's own verbs.
pub fn rows(snapshot: &Block2dSnapshot, selection: &Selection, view_state: &ViewModel, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
    let labels = block2d_labels(view_state);
    let mut menu = Menu::of(registry, view_state);
    let selected = !selection.handles.is_empty() || !selection.kinds.is_empty();
    if selected {
        menu = menu.command("duplicateSelection").item(row("copy", labels.copy.as_str(), "copy", "copy", None)).item(row("cut", labels.cut.as_str(), "scissors", "cut", None));
    }
    menu = menu.item(row("paste", labels.paste.as_str(), "clipboard", "paste", None));
    if let ([handle], true) = (selection.handles.as_slice(), snapshot.handle_kinds.len() > 1) {
        let choices = snapshot.handle_kinds.iter().map(|kind| row(&format!("kind.{}", kind.id), &kind.label, "circle", "patchHandle", Some(object([("id", handle.as_str()), ("field", "kind"), ("value", kind.id.as_str())]))));
        menu = menu.submenu("changeKind", labels.change_kind.as_str(), "circle", |submenu| choices.fold(submenu, Menu::item));
    }
    if let [source, target] = selection.kinds.as_slice() {
        menu = menu.item(row("connectKinds", labels.connect_kinds.as_str(), "link", "addCompatibilityRule", Some(object([("source", source.as_str()), ("target", target.as_str())]))));
    }
    menu = menu.separator().command("addHandle").command("addHandleKind");
    if selected {
        menu = menu.separator().destructive_command("deleteSelection");
    }
    menu.build()
}
