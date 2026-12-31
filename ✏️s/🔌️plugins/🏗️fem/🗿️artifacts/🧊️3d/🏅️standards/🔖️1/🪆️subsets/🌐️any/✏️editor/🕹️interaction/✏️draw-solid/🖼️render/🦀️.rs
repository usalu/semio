//! 🖼️ Draw Solid uses the existing World3d point and segment overlay.

use super::transient::DraftWindow;
use super::super::window_model;
use semio_framework_pack_json::{Value, json, to_string};
use semio_plugin::plugin_app_close_prelude::{Buildable, HasBase, HasChildren, InputKind, Trigger};
use semio_plugin::{BuiltNode, PluginAssemblyError, UiAssemblyResult, UiMapBuilder, UiText, UiValue, WindowResourceRequests, World3dScene};
use semio_s_artifact_fem_3d_editor_terminology::editor::fem3d::terminology::{fem3d_action, ui_label};
use semio_ui_contract as ui;
use semio_ui_contract::HasStackLayout;
use semio_ui_locale::Locale;

fn error() -> PluginAssemblyError {
    PluginAssemblyError::new("fem3d.draw-solid.ui", "draw solid controls exceed their admitted UI capacity")
}

/// 📏️ Converts one captured footprint to non-pickable authored points and boundary segments.
fn preview(window: &DraftWindow) -> Option<String> {
    let mut items = Vec::new();
    for (ring_id, (ring, closed)) in window.draft.rings().enumerate() {
        let world = |index: usize| window.axis.to_world(ring[index][0], ring[index][1], window.coordinate);
        for index in 0..ring.len() {
            items.push(json!({ "kind": "point", "id": format!("fem3d-draft-point-{ring_id}-{index}"), "position": world(index) }));
            if closed || index + 1 < ring.len() {
                items.push(json!({ "kind": "segment", "id": format!("fem3d-draft-edge-{ring_id}-{index}"), "from": world(index), "to": world((index + 1) % ring.len()) }));
            }
        }
    }
    (!items.is_empty()).then(|| to_string(&Value::Array(items)))
}

fn text(value: &str) -> UiAssemblyResult<UiText> {
    UiText::try_from_str(value).ok_or_else(error)
}

fn plane_control<B: HasBase>(builder: B, field: &str, trigger: Trigger) -> UiAssemblyResult<B> {
    let mut args = UiMapBuilder::try_new().ok_or_else(error)?;
    args.push("field".into(), UiValue::Text(text(field)?)).map_err(|_| error())?;
    let (action, args) = fem3d_action("setSolidDraftPlane", Some(UiValue::Map(args.finish())))?;
    builder.try_on_with(trigger, action, args.ok_or_else(error)?).map_err(|_| error())
}

pub(super) fn controls(window: &DraftWindow, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let control = |action, en, de| -> UiAssemblyResult<BuiltNode> {
        let (binding, _) = fem3d_action(action, None)?;
        ui::button(ui_label(semio_plugin::surface_name(locale, en, de))?)
            .try_id(action).map_err(|_| error())?
            .try_on(Trigger::Activate, binding).map_err(|_| error())?
            .try_build().map_err(|_| error())
    };
    let axis = ["x", "y", "z"].into_iter().try_fold(ui::select(text(window.axis.key())?), |control, axis| {
        control.try_item(text(axis)?, ui_label(axis.to_ascii_uppercase())?).map_err(|_| error())
    })?;
    let axis = plane_control(axis, "axis", Trigger::Change)?.try_build().map_err(|_| error())?;
    let axis = ui::field(ui_label(semio_plugin::surface_name(locale, "Plane Normal", "Ebenennormale"))?)
        .try_child(axis).map_err(|_| error())?.try_build().map_err(|_| error())?;
    let offset = ui::input(InputKind::Number).value(text(&window.coordinate.to_string())?).commit(text("blur")?);
    let offset = plane_control(offset, "coordinate", Trigger::Commit)?.try_build().map_err(|_| error())?;
    let offset = ui::field(ui_label(semio_plugin::surface_name(locale, "Plane Offset (m)", "Ebenenversatz (m)"))?)
        .try_child(offset).map_err(|_| error())?.try_build().map_err(|_| error())?;
    ui::row().wrap(true)
        .try_child(axis).map_err(|_| error())?
        .try_child(offset).map_err(|_| error())?
        .try_child(control("finishSolidRing", "Finish Ring", "Kontur abschließen")?).map_err(|_| error())?
        .try_child(control("finishDrawnSolid", "Finish Solid", "Volumenkörper abschließen")?).map_err(|_| error())?
        .try_build().map_err(|_| error())
}

pub(in super::super) fn render(mut scene: World3dScene, window: Option<&DraftWindow>, locale: Locale, resources: Option<&WindowResourceRequests<'_>>) -> UiAssemblyResult<BuiltNode> {
    let default = DraftWindow::default();
    let window = window.unwrap_or(&default);
    scene.selection_json = to_string(&json!({ "interactive": true, "pointerPlane": { "axis": window.axis.key(), "coordinate": window.coordinate } }));
    scene.engagement_preview_json = preview(window);
    let surface = semio_s_fem_app_surface::world_3d_surface(window_model::FEM3D_BODY_MODEL, scene, semio_plugin::surface_name(locale, "Model view", "Modellansicht"), resources)?;
    let controls = controls(window, locale)?;
    let surface = ui::column().grow(true).try_child(surface).map_err(|_| error())?.try_build().map_err(|_| error())?;
    ui::column().grow(true).try_child(controls).map_err(|_| error())?.try_child(surface).map_err(|_| error())?.try_build().map_err(|_| error())
}
