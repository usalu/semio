//! 🌱️ The first steps a document without objects offers in the model window: add a primitive, import a file, or open an example from the examples menu.

use semio_s_artifact_lowpoly_lowpoly_kit::{lowpoly_action, ui_label};
use semio_s_artifact_lowpoly_lowpoly_view::editor::lowpoly::terminology::LowpolyLabels;
use semio_plugin::{Buildable, BuiltNode, HasBase, HasChildren, PluginAssemblyError, UiAssemblyResult};
use semio_ui_contract::Trigger;

/// 🧭️ The actions the empty state offers, in order.
pub const FIRST_STEPS: [&str; 2] = ["addPrimitive", "loadMeshRequest"];

fn capacity() -> PluginAssemblyError {
    PluginAssemblyError::new("ui.fixed-capacity", "lowpoly empty-state admission failed")
}

fn step(action: &str, label: &str) -> UiAssemblyResult<BuiltNode> {
    let (id, _) = lowpoly_action(action, None)?;
    semio_ui_contract::button(ui_label(label)?).try_id(format!("lowpoly.empty.{action}")).map_err(|_| capacity())?.try_on(Trigger::Activate, id).map_err(|_| capacity())?.try_build().map_err(|_| capacity())
}

pub fn render(labels: &LowpolyLabels) -> UiAssemblyResult<BuiltNode> {
    let hint = semio_ui_contract::text(ui_label(labels.empty_hint.as_str())?).try_id("lowpoly.empty.hint").map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
    let add = step(FIRST_STEPS[0], labels.empty_add.as_str())?;
    let import = step(FIRST_STEPS[1], labels.empty_import.as_str())?;
    semio_ui_contract::column().try_id("lowpoly.empty").map_err(|_| capacity())?.try_children([hint, add, import]).map_err(|_| capacity())?.try_build().map_err(|_| capacity())
}
