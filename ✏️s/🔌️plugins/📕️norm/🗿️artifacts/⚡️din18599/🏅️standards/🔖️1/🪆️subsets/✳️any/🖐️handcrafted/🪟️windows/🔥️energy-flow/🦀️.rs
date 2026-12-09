//! 🔥️ The energy flow: per service the useful energy (Nutzenergie), the final energy (Endenergie) and the primary energy (Primärenergie) of the building in kWh/a, the primary energy factors by carrier, and the flow drawn as a canvas with its text alternative and table twin.
//!
//! 🔗️ DIN V 18599-1 (Energiebilanz), DIN V 18599-5/-8/-10, GEG Anlage 4 (Primärenergiefaktoren).

use crate::handcrafted::vocabulary::{self as v, CARRIER_CHOICES};
use crate::handcrafted::{Ctx, INTERACTION_DOMAIN};
use semio_plugin::plugin_app_close_prelude as ui;
use semio_plugin::{Buildable, BuiltNode, HasChildren, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din18599_scene::{diagrams, flows, primary_factor};
use semio_s_plugin_norm_app_surface::handcrafted_panels::{info_row, Panel};
use semio_s_plugin_norm_app_surface::{render_diagrams, ui_error, DiagramsWindowSpec};
use semio_s_plugin_norm_structural_scene::projection::memo_diagrams;

/// 🔥️ One service of the flow with its useful, final and primary energy in kWh/a.
pub struct Service {
    pub name: v::Term,
    pub useful_kwh: f64,
    pub final_kwh: f64,
    pub primary_kwh: f64,
}

/// 🔥️ The five services (heating, hot water, cooling, lighting, auxiliary) of the building.
pub fn services(ctx: &Ctx<'_>) -> Vec<Service> {
    flows(ctx.document).iter().map(|(en, de, [useful, final_, primary])| Service { name: (*en, *de), useful_kwh: *useful, final_kwh: *final_, primary_kwh: *primary }).collect()
}

/// 📝️ The text alternative of the flow: the totals of useful, final and primary energy.
pub fn text_alternative(ctx: &Ctx<'_>) -> String {
    let all = services(ctx);
    let sum = |pick: fn(&Service) -> f64| all.iter().map(pick).sum::<f64>();
    format!(
        "{}: {} {} {} → {} {} {} → {} {} {}.",
        ctx.t(v::ENERGY_FLOW),
        ctx.t(v::USEFUL),
        ctx.num(sum(|s| s.useful_kwh), 0),
        ctx.t(v::PER_YEAR),
        ctx.t(v::FINAL),
        ctx.num(sum(|s| s.final_kwh), 0),
        ctx.t(v::PER_YEAR),
        ctx.t(v::PRIMARY),
        ctx.num(sum(|s| s.primary_kwh), 0),
        ctx.t(v::PER_YEAR)
    )
}

fn service_row(ctx: &Ctx<'_>, index: usize, service: &Service) -> UiAssemblyResult<BuiltNode> {
    info_row(&format!("energy-flow.service-{index}"), &ctx.t(service.name), Some(format!("{} {} · {} {} · {} {} {}", ctx.t(v::USEFUL), ctx.num(service.useful_kwh, 0), ctx.t(v::FINAL), ctx.num(service.final_kwh, 0), ctx.t(v::PRIMARY), ctx.num(service.primary_kwh, 0), ctx.t(v::PER_YEAR))))
}

fn factor_rows(ctx: &Ctx<'_>) -> UiAssemblyResult<Vec<BuiltNode>> {
    let document = ctx.document;
    let used = [document.heating.energy_carrier.as_str(), document.dhw.energy_carrier.as_str(), document.cooling.energy_carrier(), "electricity"];
    let mut carriers: Vec<&str> = Vec::new();
    used.iter().for_each(|carrier| if !carriers.contains(carrier) { carriers.push(carrier) });
    carriers.iter().map(|carrier| info_row(&format!("energy-flow.factor.{carrier}"), &v::choice_name(&CARRIER_CHOICES, carrier, ctx.locale), Some(format!("f_P = {}", ctx.num(primary_factor(carrier), 2))))).collect()
}

/// 🔥️ The energy flow window: the text alternative, the services as rows with useful, final and primary energy, the factors by carrier and the flow canvas.
pub fn render(ctx: &Ctx<'_>, body: &str, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let all = services(ctx);
    let rows = all.iter().enumerate().map(|(index, service)| service_row(ctx, index, service)).collect::<UiAssemblyResult<Vec<_>>>()?;
    let total = Service { name: v::TOTAL, useful_kwh: all.iter().map(|s| s.useful_kwh).sum(), final_kwh: all.iter().map(|s| s.final_kwh).sum(), primary_kwh: all.iter().map(|s| s.primary_kwh).sum() };
    let panel = Panel::new("energy-flow", windows, ctx.controller(), INTERACTION_DOMAIN)?
        .fixed("energy-flow.alternative", &ctx.t(v::ENERGY_FLOW), true, vec![info_row("energy-flow.alternative.text", &text_alternative(ctx), None)?])?
        .fixed("energy-flow.services", &ctx.t(v::SERVICES), true, rows.into_iter().chain([service_row(ctx, all.len(), &total)?]).collect())?
        .fixed("energy-flow.factors", &ctx.t(v::FACTORS), true, factor_rows(ctx)?)?
        .build()?;
    let shown = memo_diagrams(crate::handcrafted::VARIANT, ctx.document, ctx.report, "\u{0}", || diagrams(ctx.document, ctx.report, None));
    let flow: Vec<_> = shown.iter().filter(|diagram| diagram.id == "energy-flow:building" || diagram.id == "renewable-electricity:building").cloned().collect();
    let canvas = render_diagrams(body, &flow, &DiagramsWindowSpec { controller_id: ctx.editor.then(|| ctx.controller()), ..DiagramsWindowSpec::default() }, windows, ctx.locale)?;
    ui::column().try_children(vec![panel, canvas]).map_err(|_| ui_error("ui.node.children"))?.try_build().map_err(|_| ui_error("ui.node.build"))
}
