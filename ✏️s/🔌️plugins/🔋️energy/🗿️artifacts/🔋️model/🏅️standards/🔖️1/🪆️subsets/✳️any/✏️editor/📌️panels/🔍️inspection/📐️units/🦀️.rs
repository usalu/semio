//! 📐️ The inspector's controls for dimensional values: shown and typed in the chosen unit system, committed
//! with the `unit` argument that `🎮️commands/📏️display-units` turns back into SI. Also the units select.

use super::{control_row, push, read_only_row, say, ui_build, ui_error, ui_id, ui_text, ui_value_text, ROOT};
use crate::editor_commands::{energy_model_action, ui_label, SET_UNIT_SYSTEM_ACTION_ID};
use crate::editor_config::display_units::{Dimension, UnitSystem};
use semio_plugin::plugin_app_close_prelude::InputKind;
use semio_plugin::{BuiltNode, HasBase, Trigger, UiAssemblyResult, UiFixedList, UiMapBuilder, UiValue};
use semio_ui_contract as ui;
use semio_ui_locale::Locale;

/// 🎛️ Where one control's value goes: the unit system it is typed in and the command field it sets.
#[derive(Clone, Copy)]
pub(super) struct Target<'a> {
    pub system: UnitSystem,
    pub action: &'a str,
    pub field: &'a str,
    pub id: Option<&'a str>,
}

/// 🏷️ `name (symbol)` in the chosen system.
pub(super) fn caption(name: &str, dimension: Dimension, system: UnitSystem) -> String {
    format!("{name} ({})", system.symbol(dimension))
}

/// 🧾️ `{field, held, id, unit}` in ascending key order; `held` and `unit` only in IP, so SI commits what it always did.
fn args(target: Target<'_>, dimension: Dimension, held: &str, original: Option<&str>) -> UiAssemblyResult<UiValue> {
    let ip = target.system == UnitSystem::Ip;
    let entries = [("field", Some(target.field)), ("held", ip.then_some(held)), ("id", target.id), ("original", ip.then_some(original).flatten()), ("unit", ip.then_some(dimension.unit().id))];
    let mut args = UiMapBuilder::try_new().ok_or_else(|| ui_error("ui.value.map"))?;
    for (key, value) in entries.into_iter().filter_map(|(key, value)| value.map(|value| (key, value))) {
        args.push(key.into(), ui_value_text(value)?).map_err(|_| ui_error("ui.value.map.entry"))?;
    }
    Ok(UiValue::Map(args.finish()))
}

fn bound<B: HasBase>(builder: B, trigger: Trigger, target: Target<'_>, dimension: Dimension, held: &str, original: Option<&str>) -> UiAssemblyResult<B> {
    let (action, args) = energy_model_action(target.action, Some(args(target, dimension, held, original)?))?;
    match args {
        Some(args) => builder.try_on_with(trigger, action, args).map_err(|_| ui_error("ui.control.binding")),
        None => builder.try_on(trigger, action).map_err(|_| ui_error("ui.control.binding")),
    }
}

/// 🔢️ A number input of one dimensional value given in SI; `Trigger::Commit` commits once on blur or Enter.
pub(super) fn number_row(suffix: &str, name: &str, dimension: Dimension, value: f64, si_step: f64, trigger: Trigger, target: Target<'_>) -> UiAssemblyResult<BuiltNode> {
    number_row_exact(suffix, name, dimension, value, si_step, trigger, target, None)
}

pub(super) fn number_row_exact(suffix: &str, name: &str, dimension: Dimension, value: f64, si_step: f64, trigger: Trigger, target: Target<'_>, original: Option<f64>) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{ROOT}.{suffix}");
    let held = value.to_string();
    let original = original.map(|value| value.to_string());
    let input = ui::input(InputKind::Number).value(ui_text(target.system.shown(dimension, &held))?).step(target.system.step(dimension, si_step));
    let input = if trigger == Trigger::Commit { input.commit(ui_text("blur")?) } else { input };
    let control = ui_id(input, format!("{row_id}.input"))?;
    control_row(&row_id, &caption(name, dimension, target.system), ui_build(bound(control, trigger, target, dimension, &held, original.as_deref())?)?)
}

/// ✍️ A text input holding SI text that may be empty (unlimited capacity) or a list (polygon vertices).
pub(super) fn text_row(suffix: &str, name: &str, dimension: Dimension, held: &str, target: Target<'_>) -> UiAssemblyResult<BuiltNode> {
    let row_id = format!("{ROOT}.{suffix}");
    let control = ui_id(ui::input(InputKind::Text).value(ui_text(target.system.shown(dimension, held))?).commit(ui_text("blur")?), format!("{row_id}.input"))?;
    control_row(&row_id, &caption(name, dimension, target.system), ui_build(bound(control, Trigger::Commit, target, dimension, held, None)?)?)
}

/// 🌐️ The units select: a local display preference of this editor, in the reader's language.
pub(super) fn system_rows(rows: &mut UiFixedList<BuiltNode>, current: UnitSystem, locale: Locale) -> UiAssemblyResult<()> {
    let row_id = format!("{ROOT}.results.units");
    let mut control = ui_id(ui::select(ui_text(current.id())?), format!("{row_id}.select"))?;
    for system in UnitSystem::ALL {
        control = control.try_item(ui_text(system.id())?, ui_label(system.label(locale))?).map_err(|_| ui_error("ui.select.item"))?;
    }
    let (action, _) = energy_model_action(SET_UNIT_SYSTEM_ACTION_ID, None)?;
    let control = control.try_on(Trigger::Change, action).map_err(|_| ui_error("ui.control.binding"))?;
    push(rows, control_row(&row_id, say(locale, "Units", "Einheiten"), ui_build(control)?))?;
    if let Some(notice) = current.notice(locale) {
        push(rows, read_only_row("results.units.note", say(locale, "Still SI", "Weiter in SI"), notice))?;
    }
    Ok(())
}
