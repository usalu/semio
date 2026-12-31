//! 🎧️ Accessible playback selection controls.

use super::*;
use semio_plugin::{ui_assembly_error, ActionFactory, BuiltNode, Trigger, UiAssemblyResult, UiMapBuilder, UiValue};
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase, HasChildren};
use semio_ui_contract::{column, text, BuiltChildren, Label, UiText};
use semio_ui_contract as ui;

fn field_action(field: &str) -> UiAssemblyResult<(semio_plugin::ActionId, UiValue)> {
    let mut args = UiMapBuilder::try_new().ok_or_else(|| ui_assembly_error("acoustic.playback.args"))?;
    args.push("field".into(), UiValue::Text(UiText::clipped(field))).map_err(|_| ui_assembly_error("acoustic.playback.args"))?;
    let (action, args) = ActionFactory::new("s.acoustic.room@1/*#editor").action(super::SET_PLAYBACK, Some(UiValue::Map(args.finish())))?;
    Ok((action, args.ok_or_else(|| ui_assembly_error("acoustic.playback.args"))?))
}

fn choice(scene: &semio_framework_value::DslValue, collection: &str, field: &str, value: &str, label: &str, first: &str) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = field_action(field)?;
    let value = UiText::try_from_str(value).ok_or_else(|| ui_assembly_error("acoustic.playback.choice-value"))?;
    let mut select = ui::select(value).try_id(format!("acoustic.playback.{field}")).map_err(|_| ui_assembly_error("acoustic.playback.choice-id"))?;
    select = select.try_item(UiText::clipped(""), Label(UiText::clipped(first))).map_err(|_| ui_assembly_error("acoustic.playback.choice"))?;
    if let Some(points) = scene.get(collection).and_then(|value| value.as_array()) {
        for point in points {
            if let Some(id) = point.get("id").and_then(|value| value.as_str()) {
                let key = UiText::try_from_str(id).ok_or_else(|| ui_assembly_error("acoustic.playback.choice-value"))?;
                select = select.try_item(key, Label(UiText::clipped(id))).map_err(|_| ui_assembly_error("acoustic.playback.choice"))?;
            }
        }
    }
    let mut node = select.try_on_with(Trigger::Change, action, args).map_err(|_| ui_assembly_error("acoustic.playback.choice-action"))?.try_build().map_err(|_| ui_assembly_error("acoustic.playback.choice"))?;
    node.accessibility.label = Some(Label(UiText::clipped(label)));
    Ok(node)
}


/// 🎛️ Renders the persisted selection and reports unavailable IDs.
pub(super) fn render(doc: &ArtifactView<'_, AcousticSnapshot>, cfg: &ConfigView<'_, NoConfig>, view: &ViewModel) -> UiAssemblyResult<BuiltNode> {
    let selection = super::playback_config::current(cfg).selection;
    let say = |en: &'static str, de: &'static str| semio_plugin::surface_name(view.locale, en, de);
    let mut children = BuiltChildren::default();
    for node in [
        choice(&doc.snapshot.scene, "sources", "sourceId", &selection.source_id, say("Source", "Quelle"), say("First source", "Erste Quelle"))?,
        choice(&doc.snapshot.scene, "receivers", "receiverId", &selection.receiver_id, say("Listener", "Hörposition"), say("First listener", "Erste Hörposition"))?,
    ] { children.try_push(node).map_err(|_| ui_assembly_error("acoustic.playback.controls"))?; }
    if super::playback_config::ordinals(doc.snapshot, &selection).is_none() {
        let status = text(Label(UiText::clipped(say("The selected source or listener is unavailable.", "Die ausgewählte Quelle oder Hörposition ist nicht verfügbar."))))
            .try_id("acoustic.playback.selection-status").map_err(|_| ui_assembly_error("acoustic.playback.status-id"))?
            .try_build().map_err(|_| ui_assembly_error("acoustic.playback.status"))?;
        children.try_push(status).map_err(|_| ui_assembly_error("acoustic.playback.controls"))?;
    }
    column().try_id("acoustic.playback.controls").map_err(|_| ui_assembly_error("acoustic.playback.controls-id"))?
        .try_children(children).map_err(|_| ui_assembly_error("acoustic.playback.controls"))?
        .try_build().map_err(|_| ui_assembly_error("acoustic.playback.controls"))
}
