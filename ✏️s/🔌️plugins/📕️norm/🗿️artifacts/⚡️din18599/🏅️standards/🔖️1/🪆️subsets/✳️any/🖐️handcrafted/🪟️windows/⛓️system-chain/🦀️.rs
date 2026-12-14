//! ⛓️ The system chain: the heating plant as the chain generation (Erzeugung) → storage (Speicherung) → distribution (Verteilung) → transfer (Übergabe) with the efficiency of each stage as an input (`setField`), the energy entering and leaving each stage, the energy carrier with its primary energy factor and the verification of the primary energy with its `applyRemedy` chips.
//!
//! 🔗️ DIN V 18599-5 (Heizsysteme), DIN V 18599-8 (Trinkwarmwassersysteme), GEG Anlage 4 (Primärenergiefaktoren).

use crate::handcrafted::vocabulary::{self as v, CARRIER_CHOICES};
use crate::handcrafted::{choice_row, number_row, Ctx, INTERACTION_DOMAIN};
use semio_plugin::{tree_group, ui_node_list, BuiltNode, TreeWindows, UiAssemblyResult};
use semio_s_artifact_norm_din18599_scene::{flows, primary_factor};
use semio_s_plugin_norm_app_surface::handcrafted_panels::{info_row, status_word, Panel};
use semio_s_plugin_norm_app_surface::{norm_ui_label, remedy_chip_rows};

const PRIMARY_CHECK: &str = "din18599.geg.qp";

/// ⛓️ One stage of the heating chain: its term, the field of its efficiency and its efficiency.
pub struct Stage {
    pub key: &'static str,
    pub term: v::Term,
    pub field: &'static str,
    pub eta: f64,
    pub energy_in_kwh: f64,
    pub energy_out_kwh: f64,
}

/// ⛓️ The four stages from the generator to the room with the energy entering and leaving each, derived from the useful energy of the heating: the room receives the useful energy, every stage on the way delivers what the next one needs divided by its efficiency.
pub fn stages(ctx: &Ctx<'_>) -> Vec<Stage> {
    let heating = &ctx.document.heating;
    let useful = flows(ctx.document)[0].2[0];
    let mut chain = [
        ("generation", v::GENERATION, "generationEfficiency", heating.generation_efficiency),
        ("storage", v::STORAGE, "storageEfficiency", heating.storage_efficiency),
        ("distribution", v::DISTRIBUTION, "distributionEfficiency", heating.distribution_efficiency),
        ("transfer", v::TRANSFER, "transferEfficiency", heating.transfer_efficiency),
    ]
    .map(|(key, term, field, eta)| Stage { key, term, field, eta, energy_in_kwh: 0.0, energy_out_kwh: 0.0 });
    let mut wanted = useful;
    for stage in chain.iter_mut().rev() {
        stage.energy_out_kwh = wanted;
        stage.energy_in_kwh = wanted / stage.eta.max(1e-6);
        wanted = stage.energy_in_kwh;
    }
    chain.into()
}

/// ⚙️ The system efficiency η_sys: the product of the four stage efficiencies.
pub fn system_efficiency(ctx: &Ctx<'_>) -> f64 {
    stages(ctx).iter().map(|stage| stage.eta).product()
}

/// 📝️ The text alternative of the chain: the order of the stages, η_sys and the final and primary energy of the chain.
pub fn text_alternative(ctx: &Ctx<'_>) -> String {
    let chain = stages(ctx);
    let final_kwh = chain.first().map_or(0.0, |stage| stage.energy_in_kwh);
    let factor = primary_factor(&ctx.document.heating.energy_carrier);
    format!(
        "{}: {}. {} {}; {} {} {}; {} {} {}.",
        ctx.t(v::HEATING_CHAIN),
        ctx.t(v::CHAIN_ORDER),
        ctx.t(v::SYSTEM_EFFICIENCY),
        ctx.num(chain.iter().map(|stage| stage.eta).product(), 3),
        ctx.t(v::FINAL),
        ctx.num(final_kwh, 0),
        ctx.t(v::PER_YEAR),
        ctx.t(v::PRIMARY),
        ctx.num(final_kwh * factor, 0),
        ctx.t(v::PER_YEAR)
    )
}


fn stage_node(ctx: &Ctx<'_>, number: usize, stage: &Stage) -> UiAssemblyResult<BuiltNode> {
    let id = |field: &str| format!("system-chain.heating.{}.{field}", stage.key);
    let mut rows = vec![
        number_row(ctx, &id("eta"), &ctx.t(v::EFFICIENCY), stage.eta, &format!("heating.{}", stage.field), 3)?,
        info_row(&id("energy"), &format!("{} {} {} → {} {} {} · {} {} {}", ctx.t(v::ENERGY_IN), ctx.num(stage.energy_in_kwh, 0), ctx.t(v::KWH), ctx.t(v::ENERGY_OUT), ctx.num(stage.energy_out_kwh, 0), ctx.t(v::KWH), ctx.t(v::LOSS), ctx.num(stage.energy_in_kwh - stage.energy_out_kwh, 0), ctx.t(v::KWH)), None)?,
    ];
    if stage.key == "generation" {
        let carrier = &ctx.document.heating.energy_carrier;
        rows.push(choice_row(ctx, &id("carrier"), &ctx.t(v::CARRIER), carrier, &CARRIER_CHOICES, "heating.energyCarrier")?);
        rows.push(info_row(&id("factor"), &ctx.t(v::PRIMARY_FACTOR), Some(ctx.num(primary_factor(carrier), 2)))?);
    }
    tree_group(format!("system-chain.heating.{}", stage.key), norm_ui_label(format!("{number} · {} (η = {})", ctx.t(stage.term), ctx.num(stage.eta, 3)))?, true, ui_node_list(rows.into_iter().map(Ok))?)
}

fn dhw_rows(ctx: &Ctx<'_>) -> UiAssemblyResult<Vec<BuiltNode>> {
    let dhw = &ctx.document.dhw;
    Ok(vec![
        choice_row(ctx, "system-chain.dhw.carrier", &ctx.t(v::CARRIER), &dhw.energy_carrier, &CARRIER_CHOICES, "dhw.energyCarrier")?,
        info_row("system-chain.dhw.factor", &ctx.t(v::PRIMARY_FACTOR), Some(ctx.num(primary_factor(&dhw.energy_carrier), 2)))?,
        number_row(ctx, "system-chain.dhw.storage-loss", &ctx.t(v::DHW_STORAGE_LOSS), dhw.storage_loss_kwh_a, "dhw.storageLossKwhA", 0)?,
        number_row(ctx, "system-chain.dhw.distribution-loss", &ctx.t(v::DHW_DISTRIBUTION_LOSS), dhw.distribution_loss_kwh_a, "dhw.distributionLossKwhA", 0)?,
    ])
}

fn verification_rows(ctx: &Ctx<'_>) -> UiAssemblyResult<Vec<BuiltNode>> {
    let Some(check) = ctx.report.checks.iter().find(|check| check.id == PRIMARY_CHECK) else { return Ok(vec![info_row("system-chain.check.none", &ctx.t(v::NO_CHECK), None)?]) };
    let mut rows = vec![
        info_row("system-chain.check", &format!("{} · {}", status_word(check.status, ctx.locale), check.title.resolve(&ctx.locale)), Some(format!("{} %", ctx.num(check.utilization * 100.0, 0))))?,
        info_row("system-chain.check.explanation", check.explanation.resolve(&ctx.locale).as_ref(), None)?,
    ];
    if ctx.editor {
        rows.extend(remedy_chip_rows("system-chain.check", check, ctx.locale, Some(ctx.controller()))?);
    }
    Ok(rows)
}

/// ⛓️ The system chain window: the text alternative, the four stages of the heating chain in order, the hot water plant and the verification of the primary energy.
pub fn render(ctx: &Ctx<'_>, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let chain = stages(ctx).iter().enumerate().map(|(index, stage)| stage_node(ctx, index + 1, stage)).collect::<UiAssemblyResult<Vec<_>>>()?;
    Panel::new("system-chain", windows, ctx.controller(), INTERACTION_DOMAIN)?
        .fixed("system-chain.alternative", &ctx.t(v::HEATING_CHAIN), true, vec![info_row("system-chain.alternative.text", &text_alternative(ctx), None)?])?
        .fixed("system-chain.heating", &ctx.t(v::CHAIN_ORDER), true, chain)?
        .fixed("system-chain.dhw", &ctx.t(v::DHW), true, dhw_rows(ctx)?)?
        .fixed("system-chain.verification", &ctx.t(v::GEG_PRIMARY), true, verification_rows(ctx)?)?
        .build()
}
