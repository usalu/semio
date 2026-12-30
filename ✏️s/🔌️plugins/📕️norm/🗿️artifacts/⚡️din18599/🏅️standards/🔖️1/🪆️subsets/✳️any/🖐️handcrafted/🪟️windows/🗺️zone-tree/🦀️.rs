//! 🗺️ The zone tree: the building as a tree of Nutzungsprofile (DIN V 18599-10), each holding its thermal zones with their parameters; a zone edits through `setField` (profile, area, volume, setpoints, occupants, gains, lighting, thermal mass), is added through `insertItem` and removed through `removeItem`, and its verification offers the `applyRemedy` chips of the checks.
//!
//! 🔗️ DIN V 18599-10 (Nutzungsrandbedingungen), DIN V 18599-2 (Wärmespeicherklassen).

use crate::handcrafted::vocabulary::{self as v, USAGE_PROFILE_CHOICES};
use crate::handcrafted::{choice_row, number_row, zone_path, Ctx, INTERACTION_DOMAIN};
use semio_plugin::{tree_group, ui_node_list, BuiltNode, TreeWindows, UiAssemblyResult, UiValue};
use semio_s_artifact_norm_din18599_model::ThermalZone;
use semio_s_artifact_norm_din18599_scene::{zone_balances, ZoneBalance};
use semio_s_plugin_norm_app_surface::handcrafted_panels::{action_row, info_row, number_text, pick_row, picked_ids, status_word, Panel};
use semio_s_plugin_norm_app_surface::{norm_ui_label, remedy_chip_rows, ui_value_text};
use semio_s_plugin_norm_compliance::CheckResult;

//#region 🔖️Model
/// 🗺️ The wire code of the Nutzungsprofil of a zone.
pub fn profile_code(zone: &ThermalZone) -> String {
    format!("{:?}", zone.usage_profile)
}

/// 📝️ The text alternative of the tree: the building in words, the zones per Nutzungsprofil with their annual demand.
pub fn text_alternative(ctx: &Ctx<'_>) -> String {
    let document = ctx.document;
    let profiles: Vec<String> = USAGE_PROFILE_CHOICES
        .iter()
        .filter_map(|(code, term)| {
            let zones: Vec<&ThermalZone> = document.zones.iter().filter(|zone| profile_code(zone) == *code).collect();
            (!zones.is_empty()).then(|| format!("{} {}: {}", ctx.t(v::USAGE_PROFILE), ctx.t(*term), zones.iter().map(|zone| ctx.zone_name(zone)).collect::<Vec<_>>().join(", ")))
        })
        .collect();
    format!("{}: {} {}, {} {} m². {}", ctx.t(v::BUILDING), document.zones.len(), ctx.t(v::zones_counted(document.zones.len())), ctx.t(v::NET_FLOOR_AREA).split(" [").next().unwrap_or_default(), ctx.num(document.net_floor_area_m2, 0), profiles.join("; "))
}

fn demand_line(ctx: &Ctx<'_>, balance: Option<&ZoneBalance>) -> String {
    balance.map_or_else(String::new, |balance| format!("{} {} {} · {} {} {}", ctx.t(v::HEATING_DEMAND), ctx.num(balance.annual_heating_kwh(), 0), ctx.t(v::PER_YEAR), ctx.t(v::COOLING_DEMAND), ctx.num(balance.annual_cooling_kwh(), 0), ctx.t(v::PER_YEAR)))
}

/// 🚦️ Every check of a zone, the governing one first.
fn checks_of<'a>(ctx: &'a Ctx<'_>, zone: &ThermalZone) -> Vec<&'a CheckResult> {
    let mut found: Vec<&CheckResult> = ctx.report.checks.iter().filter(|check| check.subject.entity_id == zone.id).collect();
    found.sort_by(|a, b| b.verdict_cmp(a));
    found
}
//#endregion 🔖️Model

//#region 🔖️Render
fn status_rows(ctx: &Ctx<'_>, zone: &ThermalZone) -> UiAssemblyResult<Vec<BuiltNode>> {
    let mut rows = Vec::new();
    for (index, check) in checks_of(ctx, zone).into_iter().enumerate() {
        let id = format!("zone-tree.{}.check-{index}", zone.id);
        rows.push(info_row(&id, &format!("{} · {}", status_word(check.status, ctx.locale), check.title.resolve(&ctx.locale)), check.rated_utilisation().map(|ratio| format!("{} %", ctx.num(ratio * 100.0, 0))))?);
        if ctx.editor && index == 0 {
            rows.extend(remedy_chip_rows(&id, check, ctx.locale, Some(ctx.controller()), Some(crate::field_meta::din18599_field_meta))?);
        }
    }
    Ok(rows)
}

fn zone_rows(ctx: &Ctx<'_>, zone: &ThermalZone, balance: Option<&ZoneBalance>, selected: &[String]) -> UiAssemblyResult<BuiltNode> {
    let id = |field: &str| format!("zone-tree.{}.{field}", zone.id);
    let path = |field: &str| zone_path(&zone.id, field);
    let mut rows = vec![pick_row("zones", &zone.id, &format!("{} · {}", ctx.t(v::SELECT_IN_MODEL), ctx.zone_name(zone)), Some(demand_line(ctx, balance)), selected.contains(&zone.id))?];
    rows.extend(status_rows(ctx, zone)?);
    rows.push(choice_row(ctx, &id("profile"), &ctx.t(v::USAGE_PROFILE), &profile_code(zone), &USAGE_PROFILE_CHOICES, &path("usageProfile"))?);
    rows.push(number_row(ctx, &id("area"), &ctx.t(v::NET_FLOOR_AREA), zone.area_m2, &path("areaM2"), 1)?);
    rows.push(number_row(ctx, &id("volume"), &ctx.t(v::VOLUME), zone.volume_m3, &path("volumeM3"), 1)?);
    rows.push(number_row(ctx, &id("theta-heat"), &ctx.t(v::THETA_HEAT), zone.theta_i_heat_c, &path("thetaIHeatC"), 1)?);
    rows.push(number_row(ctx, &id("theta-cool"), &ctx.t(v::THETA_COOL), zone.theta_i_cool_c, &path("thetaICoolC"), 1)?);
    rows.push(number_row(ctx, &id("occupants"), &ctx.t(v::OCCUPANTS), f64::from(zone.occupants), &path("occupants"), 0)?);
    rows.push(number_row(ctx, &id("gains"), &ctx.t(v::INTERNAL_GAINS), zone.internal_gains_w_m2, &path("internalGainsWM2"), 1)?);
    rows.push(number_row(ctx, &id("lighting"), &ctx.t(v::LIGHTING_POWER), zone.lighting_power_w_m2, &path("lightingPowerWM2"), 1)?);
    rows.push(choice_row(ctx, &id("mass"), &ctx.t(v::THERMAL_MASS), &format!("{:?}", zone.thermal_mass_class), &v::MASS_CLASS_CHOICES, &path("thermalMassClass"))?);
    for element in ctx.document.elements.iter().filter(|element| element.zone_id == zone.id) {
        let element_id = format!("zone-tree.{}.element.{}", zone.id, element.id);
        let ratio_id = format!("{element_id}.transparent-area-ratio");
        let path = format!("elements[id={}].transparentAreaRatio", element.id);
        let label = ctx.t(("Transparent-area ratio (0–1)", "Anteil transparenter Fläche (0–1)"));
        let mut fields = Vec::new();
        if let Some(value) = element.transparent_area_ratio {
            fields.push(number_row(ctx, &ratio_id, &label, value, &path, 3)?);
            if ctx.editor {
                fields.push(action_row(ctx.controller(), &format!("{ratio_id}.clear"), &ctx.t(("Clear transparent-area ratio", "Anteil transparenter Fläche löschen")), None, "setField", vec![("path", ui_value_text(&path)?), ("value", UiValue::Null)])?);
            }
        } else {
            fields.push(info_row(&ratio_id, &label, Some(ctx.t(("Not set", "Nicht festgelegt"))))?);
            if ctx.editor {
                fields.push(action_row(ctx.controller(), &format!("{ratio_id}.set"), &ctx.t(("Set transparent-area ratio to 0", "Anteil transparenter Fläche auf 0 setzen")), None, "setField", vec![("path", ui_value_text(&path)?), ("value", UiValue::Number(0.0))])?);
            }
        }
        let (own, other) = if ctx.locale == semio_ui_locale::Locale::De { (&element.label_de, &element.label_en) } else { (&element.label_en, &element.label_de) };
        let name = [own, other].into_iter().find(|name| !name.is_empty()).unwrap_or(&element.id);
        rows.push(tree_group(element_id, norm_ui_label(name.clone())?, false, ui_node_list(fields.into_iter().map(Ok))?)?);
    }
    if ctx.editor && ctx.document.zones.len() > 1 {
        let index = ctx.document.zones.iter().position(|candidate| candidate.id == zone.id).unwrap_or_default();
        rows.push(action_row(ctx.controller(), &id("remove"), &ctx.t(v::REMOVE_ZONE), None, "removeItem", vec![("path", ui_value_text("zones")?), ("index", UiValue::Number(index as f64))])?);
    }
    tree_group(format!("zone-tree.{}", zone.id), norm_ui_label(format!("{} · {} m²", ctx.zone_name(zone), ctx.num(zone.area_m2, 0)))?, true, ui_node_list(rows.into_iter().map(Ok))?)
}

/// 🗺️ The zone tree window: the text alternative, one section per Nutzungsprofil with its zones, and the row that adds a zone.
pub fn render(ctx: &Ctx<'_>, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let balances = zone_balances(ctx.document);
    let selected = picked_ids(ctx.picked);
    let mut panel = Panel::new("zone-tree", windows, ctx.controller(), INTERACTION_DOMAIN)?.fixed("zone-tree.alternative", &ctx.t(v::BUILDING), true, vec![info_row("zone-tree.alternative.text", &text_alternative(ctx), None)?])?;
    for (code, term) in USAGE_PROFILE_CHOICES {
        let zones: Vec<&ThermalZone> = ctx.document.zones.iter().filter(|zone| profile_code(zone) == code).collect();
        if zones.is_empty() {
            continue;
        }
        let area: f64 = zones.iter().map(|zone| zone.area_m2).sum();
        let label = format!("{} {} · {} {} · {} m²", ctx.t(v::USAGE_PROFILE), ctx.t(term), zones.len(), ctx.t(v::zones_counted(zones.len())), number_text(area, ctx.locale));
        let rows = zones.iter().map(|zone| zone_rows(ctx, zone, balances.iter().find(|balance| balance.zone_id == zone.id), &selected)).collect::<UiAssemblyResult<Vec<_>>>()?;
        panel = panel.fixed(&format!("zone-tree.profile.{code}"), &label, true, rows)?;
    }
    if ctx.document.zones.is_empty() {
        panel = panel.fixed("zone-tree.empty", &ctx.t(v::ZONES), true, vec![info_row("zone-tree.empty.text", &ctx.t(v::NO_ZONES), None)?])?;
    }
    if ctx.editor {
        let add = action_row(ctx.controller(), "zone-tree.add", &ctx.t(v::ADD_ZONE), None, "insertItem", vec![("path", ui_value_text("zones")?), ("index", UiValue::Number(ctx.document.zones.len() as f64))])?;
        panel = panel.fixed("zone-tree.actions", &ctx.t(v::ZONES), true, vec![add])?;
    }
    panel.build()
}
//#endregion 🔖️Render
