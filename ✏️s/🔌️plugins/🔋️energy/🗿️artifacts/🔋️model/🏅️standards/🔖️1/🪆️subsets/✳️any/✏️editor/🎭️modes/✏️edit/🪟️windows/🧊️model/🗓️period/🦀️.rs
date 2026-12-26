//! 🗓️ The month selector of the 3D window: a keyboard-operable slider above the scene and the colouring of
//! the selected month.

use super::{config, render_editing, render_indexed, Editing};
use crate::editor_commands::{energy_model_action, ui_label, SET_RESULT_PERIOD_ACTION_ID};
use crate::editor_config::display_units::UnitSystem;
use crate::editor_config::ResultField;
use crate::editor_interaction::EnergyModelInteractionSnapshot;
use crate::editor_results::indexed::{EnergyResultSource, IndexedEnergyResults};
use crate::editor_results::monthly::{clamp_period, period_label, FaceMonthSource, MonthView};
use crate::scene::EnergySceneColors;
use semio_plugin::plugin_app_close_prelude::{column, text, Buildable, HasBase, HasChildren, HasStackLayout};
use semio_plugin::{BuiltNode, PluginAssemblyError, Trigger, UiAssemblyResult};
use semio_ui_contract as ui;
use semio_ui_locale::Locale;

pub const PERIOD_NODE_ID: &str = "energy.model.3d.period";
pub const PERIOD_LABEL_NODE_ID: &str = "energy.model.3d.period.label";
pub const PERIOD_SLIDER_NODE_ID: &str = "energy.model.3d.period.slider";
pub const PERIOD_SCENE_NODE_ID: &str = "energy.model.3d.period.scene";

fn refused() -> PluginAssemblyError {
    PluginAssemblyError::new("energy.model.3d.period", "the month selector was refused")
}

/// 🎨️ One month's colouring as the scene's paint source.
struct MonthColors<'a, S: FaceMonthSource>(MonthView<'a, S>);

impl<S: FaceMonthSource> EnergySceneColors for MonthColors<'_, S> {
    fn color(&self, id: u32) -> Option<[f64; 3]> {
        self.0.color(id)
    }
}

/// 🎚️ The visible period name and the slider from the whole run (0) to the last closed month.
pub fn period_control(periods: &[(u16, u8)], period: u32, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let title = match locale { Locale::En => "Result period", Locale::De => "Ergebniszeitraum" };
    let shown = ui_label(format!("{title}: {}", period_label(periods, period, locale)))?;
    let label = text(shown).try_id(PERIOD_LABEL_NODE_ID).map_err(|_| refused())?.try_build().map_err(|_| refused())?;
    let (action, _) = energy_model_action(SET_RESULT_PERIOD_ACTION_ID, None)?;
    let mut slider = ui::slider(f64::from(clamp_period(period, periods.len())))
        .min(0.0)
        .max(periods.len() as f64)
        .step(1.0)
        .try_id(PERIOD_SLIDER_NODE_ID)
        .map_err(|_| refused())?
        .try_on(Trigger::Change, action)
        .map_err(|_| refused())?
        .try_build()
        .map_err(|_| refused())?;
    slider.accessibility.label = Some(ui_label(title)?);
    column().try_id(PERIOD_NODE_ID).map_err(|_| refused())?.try_children([label, slider]).map_err(|_| refused())?.try_build().map_err(|_| refused())
}

/// 🖼️ The result render for the window's selected period; without a closed month it is the whole-run render.
#[allow(clippy::too_many_arguments)]
pub fn render_period<R: EnergyResultSource, S: FaceMonthSource>(
    model: &impl crate::scene::EnergySceneModel,
    interaction: &EnergyModelInteractionSnapshot,
    results: Option<&IndexedEnergyResults<R>>,
    months: Option<&S>,
    period: u32,
    field: ResultField,
    locale: Locale,
    camera: Option<&config::EnergyModelWindowConfig>,
    system: UnitSystem,
    editing: Option<Editing<'_>>,
) -> UiAssemblyResult<BuiltNode> {
    let scene = match months.and_then(|months| MonthView::new(months, period, field)) {
        Some(view) => {
            let (caption, bounds) = (view.caption(system, locale), view.bounds_in(system));
            render_editing(model, interaction, Some(&MonthColors(view)), Some(&caption), Some(bounds), camera, locale, system, editing)?
        }
        None => render_indexed(model, interaction, results, field, locale, camera, system, editing)?,
    };
    let Some(months) = months.filter(|months| !months.periods().is_empty()) else { return Ok(scene) };
    let control = period_control(months.periods(), period, locale)?;
    let stack = column().grow(true).try_id(PERIOD_SCENE_NODE_ID).map_err(|_| refused())?.try_child(scene).map_err(|_| refused())?.try_build().map_err(|_| refused())?;
    column().grow(true).try_children([control, stack]).map_err(|_| refused())?.try_build().map_err(|_| refused())
}

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
