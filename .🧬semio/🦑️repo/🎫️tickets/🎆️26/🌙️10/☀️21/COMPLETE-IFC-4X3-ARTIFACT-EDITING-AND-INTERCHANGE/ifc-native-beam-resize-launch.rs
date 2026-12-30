//! 🪟️ Source-owned beam sizing entry point from the native inspector selection.
use super::beam_resize::ACTION;
use super::beam_resize_factory;
use super::IFC4X3_CONTROLLER;
use semio_plugin::{
    plugin_app_close_prelude as ui, ActionDefinition, ActionId, ActionKind, Buildable, BuiltNode,
    HasBase, HasChildren, PluginAssemblyError, UiAssemblyResult, UiMapBuilder, UiText, UiValue,
    WindowKindDefinition,
};
use semio_s_artifact_stdio_ifc_4_model::standards::v4::subsets::any::schema::semantics::SemanticProjection;
use semio_ui_locale::{Locale, LocalizedLabel};

pub(super) fn inspector_window(mut window: WindowKindDefinition) -> WindowKindDefinition {
    let action = ActionDefinition::bounded_catalog(
        ACTION, LocalizedLabel::native("Resize beam", "Träger dimensionieren"), ActionKind::Mutation,
    ).with_args(beam_resize_factory::args())
        .with_staging(semio_plugin::action_staging::STAGED_FORM_BODY_KEY)
        .with_in_palette(false);
    window.actions.push(action);
    window
}

pub(super) fn selected_details(
    projected: &SemanticProjection, details: BuiltNode, locale: Locale,
) -> UiAssemblyResult<BuiltNode> {
    if !projected.entity_type.eq_ignore_ascii_case("IFCBEAM") { return Ok(details); }
    let label = match locale { Locale::En => "Resize beam", Locale::De => "Träger dimensionieren" };
    let label = UiText::try_from_str(label).ok_or_else(|| invalid("beam.launch-label"))?;
    let entity = projected.id.to_string();
    let entity = UiText::try_from_str(&entity).ok_or_else(|| invalid("beam.launch-entity"))?;
    let mut args = UiMapBuilder::try_new().ok_or_else(|| invalid("beam.launch-args"))?;
    args.try_insert("entityId".to_string(), UiValue::Text(entity)).map_err(|_| invalid("beam.launch-entity"))?;
    for field in ["length", "width", "height"] {
        args.try_insert(field.to_string(), UiValue::Null).map_err(|_| invalid("beam.launch-dimension"))?;
    }
    let action = ActionId::try_v1(IFC4X3_CONTROLLER, ACTION).ok_or_else(|| invalid("beam.launch-action"))?;
    let button = ui::button(ui::Label(label))
        .try_id("ifc-resize-beam").map_err(|_| invalid("beam.launch-id"))?
        .try_on_with(ui::Trigger::Activate, action, UiValue::Map(args.finish())).map_err(|_| invalid("beam.launch-binding"))?
        .try_build().map_err(|_| invalid("beam.launch-button"))?;
    ui::column().try_id("ifc-beam-editor-details").map_err(|_| invalid("beam.launch-column"))?
        .try_children(vec![button, details]).map_err(|_| invalid("beam.launch-children"))?
        .try_build().map_err(|_| invalid("beam.launch-detail"))
}

fn invalid(code: &'static str) -> PluginAssemblyError {
    PluginAssemblyError::new(code, "IFC beam inspector assembly failed")
}
