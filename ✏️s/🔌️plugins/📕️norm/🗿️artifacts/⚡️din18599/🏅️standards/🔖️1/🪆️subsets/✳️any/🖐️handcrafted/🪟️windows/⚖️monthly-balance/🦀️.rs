//! ⚖️ The monthly balance: the net heating demand Q_h,b and net cooling demand Q_c,b of each zone as twelve monthly bars with the annual figures, the table twin of the bars as month rows, and the setpoints that drive the balance as inputs (`setField`).
//!
//! 🔗️ DIN V 18599-2 (Nutz- und Endenergiebedarf für Heizen und Kühlen), DIN V 18599-10 (Klimadaten, Nutzungsrandbedingungen).

use crate::handcrafted::vocabulary::{self as v, MONTHS};
use crate::handcrafted::{number_row, zone_path, Ctx, INTERACTION_DOMAIN};
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::{Buildable, BuiltNode, HasChildren, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din18599_scene::{diagrams, zone_balances, ZoneBalance};
use semio_s_plugin_norm_app_surface::handcrafted_panels::{info_row, Panel};
use semio_s_plugin_norm_app_surface::{render_diagrams, ui_error, DiagramsWindowSpec};
use semio_s_plugin_norm_structural_scene::projection::memo_diagrams;
use semio_s_plugin_norm_structural_scene::Diagram2d;

//#region 🔖️Model
/// 📅️ One month of a zone as the table twin lists it: month name, Q_h,b and Q_c,b in kWh.
pub fn month_rows(ctx: &Ctx<'_>, balance: &ZoneBalance) -> Vec<(String, String)> {
    balance.months.iter().enumerate().map(|(month, demand)| (ctx.t(MONTHS[month]), format!("{} {} {} · {} {} {}", ctx.t(v::HEATING_DEMAND), ctx.num(demand.q_h_kwh, 0), ctx.t(v::KWH), ctx.t(v::COOLING_DEMAND), ctx.num(demand.q_c_kwh, 0), ctx.t(v::KWH)))).collect()
}

/// 📝️ The text alternative of the bars of one zone: the annual figures, the specific demand per net floor area and the peak month.
pub fn text_alternative(ctx: &Ctx<'_>, balance: &ZoneBalance) -> String {
    let zone = ctx.document.zones.iter().find(|zone| zone.id == balance.zone_id);
    let name = zone.map_or_else(|| balance.zone_id.clone(), |zone| ctx.zone_name(zone));
    let area = zone.map_or(0.0, |zone| zone.area_m2).max(f64::EPSILON);
    let peak = balance.months.iter().enumerate().max_by(|a, b| a.1.q_h_kwh.total_cmp(&b.1.q_h_kwh)).map_or(0, |(month, _)| month);
    format!(
        "{name}: {} {} {}, {} {} {} ({} {} kWh/(m²·a)); {} {} {} {}",
        ctx.t(v::HEATING_DEMAND),
        ctx.num(balance.annual_heating_kwh(), 0),
        ctx.t(v::PER_YEAR),
        ctx.t(v::COOLING_DEMAND),
        ctx.num(balance.annual_cooling_kwh(), 0),
        ctx.t(v::PER_YEAR),
        ctx.t(v::SPECIFIC),
        ctx.num(balance.annual_heating_kwh() / area, 1),
        ctx.t(v::PEAK_MONTH),
        ctx.t(MONTHS[peak]),
        ctx.num(balance.months.get(peak).map_or(0.0, |month| month.q_h_kwh), 0),
        ctx.t(v::KWH)
    )
}
//#endregion 🔖️Model

//#region 🔖️Render
fn rows_of(ctx: &Ctx<'_>, balance: &ZoneBalance) -> UiAssemblyResult<Vec<BuiltNode>> {
    let id = |field: &str| format!("monthly-balance.{}.{field}", balance.zone_id);
    let mut rows = vec![info_row(&id("alternative"), &text_alternative(ctx, balance), None)?];
    if let Some(zone) = ctx.document.zones.iter().find(|zone| zone.id == balance.zone_id) {
        rows.push(number_row(ctx, &id("theta-heat"), &ctx.t(v::THETA_HEAT), zone.theta_i_heat_c, &zone_path(&zone.id, "thetaIHeatC"), 1)?);
        rows.push(number_row(ctx, &id("theta-cool"), &ctx.t(v::THETA_COOL), zone.theta_i_cool_c, &zone_path(&zone.id, "thetaICoolC"), 1)?);
    }
    Ok(rows)
}

fn table_rows(ctx: &Ctx<'_>, balance: &ZoneBalance) -> UiAssemblyResult<Vec<BuiltNode>> {
    month_rows(ctx, balance).iter().enumerate().map(|(month, (name, line))| info_row(&format!("monthly-balance.{}.month-{}", balance.zone_id, month + 1), name, Some(line.clone()))).collect()
}

/// 📈️ The monthly balance diagrams of every zone of the document, the bars Q_h,b and Q_c,b with their table twin.
pub fn bar_diagrams(ctx: &Ctx<'_>) -> Vec<Diagram2d> {
    let shown = memo_diagrams(crate::handcrafted::VARIANT, ctx.document, ctx.report, "\u{0}", || diagrams(ctx.document, ctx.report, None));
    shown.iter().filter(|diagram| diagram.id.starts_with("monthly-balance:")).cloned().collect()
}

/// ⚖️ The monthly balance window: the annual figures and setpoints of each zone, the month table, and the bars as canvas with text alternative.
pub fn render(ctx: &Ctx<'_>, body: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let mut panel = Panel::new("monthly-balance", windows, ctx.controller(), INTERACTION_DOMAIN)?;
    if let Some(basis) = ctx.report.checks.iter().find(|row| row.id == "din18599.2.transparent-area-basis") {
        panel = panel.fixed(
            "monthly-balance.solar-basis",
            &basis.title.resolve(&ctx.locale),
            true,
            vec![info_row("monthly-balance.solar-basis.explanation", &basis.explanation.resolve(&ctx.locale), None)?],
        )?;
    }
    for balance in zone_balances(ctx.document) {
        let name = ctx.document.zones.iter().find(|zone| zone.id == balance.zone_id).map_or_else(|| balance.zone_id.clone(), |zone| ctx.zone_name(zone));
        panel = panel.fixed(&format!("monthly-balance.{}", balance.zone_id), &format!("{} {} · {}", ctx.t(v::ANNUAL_DEMAND), ctx.t(v::ZONE), name), true, rows_of(ctx, &balance)?)?;
        panel = panel.fixed(&format!("monthly-balance.{}.table", balance.zone_id), &format!("{} · {name}", ctx.t(v::MONTH_TABLE)), false, table_rows(ctx, &balance)?)?;
    }
    let bars = render_diagrams(body, &bar_diagrams(ctx), &DiagramsWindowSpec { controller_id: ctx.editor.then(|| ctx.controller()), ..DiagramsWindowSpec::default() }, windows, ctx.locale)?;
    ui::column().try_children(vec![panel.build()?, bars]).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))
}
//#endregion 🔖️Render
