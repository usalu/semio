//! 🛍️ Process 3d play app panel — the workshop capability catalogue plus quick-swap stock kinds.

use semio_s_artifact_process_process3d_kit::iconed_tree_item_with_action;
use semio_s_artifact_process_process3d_kit::installed_catalogs;
use semio_s_artifact_process_process3d_kit::process3d_action;
use semio_plugin::{row_action, RowActionPlacement};
use semio_s_artifact_process_process3d_kit::editor::process3d::terminology::Process3dLabels;
use crate::preview::{assess, checklist, description_text, fit, reason, state_of, PreviewState};
use semio_s_artifact_process_process3d_inferences::{validation_context_for_stock, ValidationContext};
use semio_s_artifact_process_process3d_model::{snapshot::Capability, snapshot::MachineCatalog, snapshot::Process3dSnapshot, snapshot::RuleSeverity, snapshot::WorkshopMachine};
use semio_s_artifact_process_process3d_model::snapshot::{MeasureRecipe, StockMaterial, WorkingSolid};
use semio_plugin::{tree_item, tree_item_desc};
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::TreeWindows;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_ID;
use semio_plugin::FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL;

//#region 🔖️Constants
pub const PROCESS_3D_PLAY_BODY_CATALOGUE: &str = "process.play.catalogue";
pub const PROCESS_3D_PLAY_CATALOGUE_WORKSHOP: &str = "process3d-play-catalogue.workshop";
pub const PROCESS_3D_PLAY_CATALOGUE_STOCK: &str = "process3d-play-catalogue.stock";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_CATALOGUE_ID.into()),
        label: LocalizedLabel::native(FRAMEWORK_PANEL_TAB_CATALOGUE_LABEL, "Katalog"),
        group: PanelGroup::Workbench,
        body_key: Some(PROCESS_3D_PLAY_BODY_CATALOGUE.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
/// 🏷️ Display label for a catalog id, resolved against `installed_catalogs()` — falls back to the raw
/// id if the catalog that seeded a workshop machine was since uninstalled (never resolved back, per
/// `WorkshopMachine::catalog_id`'s informational-only contract).
fn catalog_label(installed: &[semio_s_artifact_process_process3d_model::snapshot::MachineCatalogs], catalog_id: &str, labels: &Process3dLabels) -> String {
    installed.iter().find(|catalog| catalog.catalog_id() == catalog_id).map_or_else(|| catalog_id.to_string(), |catalog| catalog.label().resolve(labels.locale()).to_string())
}

/// 🏭️ Every `(machine, capability)` pair a section lists, flattened once so the section's window can
/// slice it — a window is over ENTRIES, and a capability is the entry a reader clicks.
fn capability_entries<'a>(machines: impl IntoIterator<Item = &'a WorkshopMachine>) -> Vec<(&'a WorkshopMachine, &'a Capability)> {
    machines.into_iter().flat_map(|machine| machine.capabilities.iter().map(move |capability| (machine, capability))).collect()
}

fn stock_requirement<'a>(recipe: &MeasureRecipe, snapshot: &Process3dSnapshot, labels: &'a Process3dLabels) -> Option<&'a str> {
    let material = snapshot.stock_payload.material;
    let aligned_box = matches!(&snapshot.stock_payload.solid, WorkingSolid::Box { .. }) && snapshot.stock_pose.angle == 0.0;
    match recipe {
        MeasureRecipe::WetCure { .. } if !material.is_some_and(StockMaterial::is_concrete) => Some(labels.requires_concrete_stock.as_str()),
        MeasureRecipe::DiamondPowerCrosscut { .. } if !aligned_box || material != Some(StockMaterial::Concrete) => Some(labels.requires_cured_concrete_box.as_str()),
        MeasureRecipe::VibrateConcrete { .. } if !aligned_box || material != Some(StockMaterial::FreshConcrete) => Some(labels.requires_fresh_concrete_box.as_str()),
        MeasureRecipe::ThroughProfile { process, edge_start, .. } if !aligned_box || !*edge_start || !material.is_some_and(|material| {
            let WorkingSolid::Box { height, .. } = &snapshot.stock_payload.solid else { return false };
            semio_s_artifact_process_process3d_inferences::profile_stock_supported(*process, material, *height)
        }) => Some(labels.requires_profile_stock.as_str()),
        MeasureRecipe::AnnularDrill { required_material, .. } if !aligned_box || material != Some(*required_material) => Some(match required_material {
            StockMaterial::MildSteel => labels.requires_mild_steel_plate.as_str(),
            _ => labels.requires_cured_concrete_box.as_str(),
        }),
        MeasureRecipe::BandSawCurve { .. } if !aligned_box || material != Some(StockMaterial::Timber) => Some(labels.requires_timber_stock.as_str()),
        MeasureRecipe::ThicknesserPass { .. } | MeasureRecipe::JointerPass { .. } if !aligned_box || material != Some(StockMaterial::Timber) => Some(labels.requires_timber_stock.as_str()),
        MeasureRecipe::CircularCrosscut { .. } if !aligned_box || material != Some(StockMaterial::Timber) => Some(labels.requires_timber_stock.as_str()),
        MeasureRecipe::RoutedPass { .. } if !aligned_box => Some(labels.requires_aligned_box.as_str()),
        MeasureRecipe::ShearSheet { .. } | MeasureRecipe::AirBend { .. } if !aligned_box || material != Some(StockMaterial::MildSteel) => Some(labels.requires_mild_steel_sheet.as_str()),
        _ => None,
    }
}

/// 🔧 Capability row with a localized tool description, its validation rules, and the correct authoring action.
fn capability_row(machine: &WorkshopMachine, capability: &Capability, snapshot: &Process3dSnapshot, ctx: Option<&ValidationContext>, labels: &Process3dLabels) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let locale = labels.locale();
    let id = format!("process3d-catalogue.{}.{}", machine.id, capability.id);
    let needs_position = matches!(&capability.recipe, MeasureRecipe::ThroughProfile { .. } | MeasureRecipe::AnnularDrill { .. } | MeasureRecipe::BandSawCurve { .. } | MeasureRecipe::RoutedPass { .. } | MeasureRecipe::VibrateConcrete { .. }
        | MeasureRecipe::ShearSheet { .. } | MeasureRecipe::AirBend { .. } | MeasureRecipe::CountersinkCut { .. }
        | MeasureRecipe::ToolChange { .. } | MeasureRecipe::WetCure { .. });
    let spot_weld = matches!(&capability.recipe, MeasureRecipe::SpotWeld { .. });
    let blind_rivet = matches!(&capability.recipe, MeasureRecipe::BlindRivet { .. });
    let twist_drill = matches!(&capability.recipe,MeasureRecipe::TwistDrill { .. });
    let dado = matches!(&capability.recipe,MeasureRecipe::DadoCut { .. });
    let plunge = matches!(&capability.recipe,MeasureRecipe::PlungeGroove { .. });
    let horizontal_band = matches!(&capability.recipe,MeasureRecipe::HorizontalBandCrosscut { .. });
    let chain = matches!(&capability.recipe,MeasureRecipe::ChainBarCrosscut { .. });
    let wire = matches!(&capability.recipe,MeasureRecipe::DiamondWireCrosscut { .. });
    let cold_saw = matches!(&capability.recipe,MeasureRecipe::ColdSawCrosscut { .. });
    let rip = matches!(&capability.recipe,MeasureRecipe::TableRip { .. });
    let circular = matches!(&capability.recipe,MeasureRecipe::CircularCrosscut { .. });
    let miter=matches!(&capability.recipe,MeasureRecipe::SlidingMiter { .. });
    let planer = matches!(&capability.recipe, MeasureRecipe::ThicknesserPass { .. } | MeasureRecipe::JointerPass { .. });
    let orbital = matches!(&capability.recipe,MeasureRecipe::OrbitalSand { .. });
    let pocket_jig = matches!(&capability.recipe, MeasureRecipe::PocketJigDrill { .. });
    let grinder = matches!(&capability.recipe, MeasureRecipe::AngleGrinderParting { .. });
    let rotary_hammer = matches!(&capability.recipe,MeasureRecipe::RotaryHammerAnchorBore { .. });
    let cnc_slot = matches!(&capability.recipe,MeasureRecipe::CncRouterSlotRoute { .. });
    let floor_saw = matches!(&capability.recipe,MeasureRecipe::FloorSawCrosscut { .. });
    let spray = matches!(&capability.recipe,MeasureRecipe::CuringCompoundSpray { .. });
    let diamond_power = matches!(&capability.recipe, MeasureRecipe::DiamondPowerCrosscut { .. });
    let wall_saw = matches!(&capability.recipe, MeasureRecipe::WallSawPanel { .. });
    let palletizer=matches!(&capability.recipe,MeasureRecipe::PalletizeLayer { .. });
    let forstner = matches!(&capability.recipe,MeasureRecipe::ForstnerBore { .. });
    let wall_chaser = matches!(&capability.recipe,MeasureRecipe::WallChaserTwinKerf { .. });
    let biscuit = matches!(&capability.recipe,MeasureRecipe::BiscuitJoinerSlot { .. });
    let counterbore = matches!(&capability.recipe,MeasureRecipe::PillarCounterbore { .. });
    let mortiser = matches!(&capability.recipe,MeasureRecipe::HollowChiselMortise { .. });
    let screw_gun = matches!(&capability.recipe,MeasureRecipe::ScrewGunDrive { .. });
    let nail_gun = matches!(&capability.recipe, MeasureRecipe::NailGunContact { .. });
    let geometry_checked = rotary_hammer || cnc_slot || nail_gun || screw_gun || floor_saw || spray || mortiser || wall_chaser || counterbore || biscuit || grinder || forstner || palletizer || diamond_power || wall_saw || pocket_jig || planer || spot_weld || blind_rivet || twist_drill || dado || plunge || horizontal_band || chain || wire || cold_saw || rip || circular || miter || orbital;
    let needs_position = needs_position || geometry_checked;
    let countersink = matches!(&capability.recipe, MeasureRecipe::CountersinkCut { .. });
    let unmet_stock = stock_requirement(&capability.recipe, snapshot, labels);
    let mut preview = assess(capability, if geometry_checked { None } else { ctx });
    if countersink {
        preview.outcomes.retain(|rule| rule.rule_id != "countersinkBoreProof");
        preview.state = state_of(&preview.outcomes);
    }
    let state = if (!geometry_checked && ctx.is_none()) || unmet_stock.is_some() { PreviewState::Blocked } else { preview.state };
    let mut summary = description_text(capability, &preview, labels);
    if dado { summary = format!("{} · {summary}", labels.requires_dado_fence.as_str()); }
    if plunge { summary = format!("{} · {summary}", labels.requires_timber_stock.as_str()); }
    if horizontal_band { summary = format!("{} · {summary}", labels.horizontal_band_pick.as_str()); }
    if chain { summary = format!("{} · {summary}", labels.chain_pick.as_str()); }
    if wire { summary = format!("{} · {summary}", labels.wire_pick.as_str()); }
    if rip { summary = format!("{} · {summary}", labels.table_rip_pick.as_str()); }
    if cold_saw { summary = format!("{} · {summary}", labels.cold_saw_pick.as_str()); }
    if pocket_jig { summary = format!("{} · {summary}", labels.pocket_jig_pick.as_str()); }
    if counterbore { summary = format!("{} · {summary}",if labels.is_de(){"Durchgangsbohrung wählen und Tisch und Spannung über die Befehlspalette angeben"}else{"Select a through pilot and enter the table and clamp in the command palette"}); }
    if mortiser { summary = format!("{} · {summary}",if labels.is_de(){"Holz wählen und virtuellen Tisch, Anschlag und Spannung über die Befehlspalette angeben"}else{"Select timber and enter the virtual table, fence and clamp in the command palette"}); }
    if screw_gun { summary = format!("{} · {summary}",if labels.is_de(){"Vorgebohrtes Holz wählen und virtuellen Tisch und Spannung über die Befehlspalette angeben"}else{"Select piloted timber and enter the virtual table and clamp in the command palette"}); }
    if nail_gun { summary = format!("{} · {summary}", if labels.is_de() {"Holz wählen und Unterlage, Auflagen und Auslösung in der Befehlspalette bestätigen"} else {"Select timber and confirm the backing, fixtures and trigger in the command palette"}); }
    if grinder { summary = format!("{} · {summary}",if labels.is_de(){"Stahl wählen und virtuelle Spannung über die Befehlspalette bestätigen"}else{"Select steel and confirm the virtual clamp in the command palette"}); }
    if rotary_hammer {summary=format!("{} · {summary}",if labels.is_de(){"Auflage, Spannung und Absaugung bestätigen"}else{"Confirm support, clamp and extraction"});}
    if cnc_slot {summary=format!("{} · {summary}",if labels.is_de(){"Vakuumtisch und drei Sauger bestätigen"}else{"Confirm vacuum bed and three cups"});}
    if floor_saw {summary=format!("{} · {summary}",if labels.is_de(){"Angenommene Radauflagen angeben"}else{"Provide assumed wheel-support strips"});}
    if spray { summary = format!("{} · {summary}", if labels.is_de() {"Frischbeton wählen, die bereite Oberfläche bestätigen und eine passende Sprühbahn wählen."} else {"Select fresh concrete, confirm the ready surface and choose a spray path that fits."}); }
    if diamond_power { summary = format!("{} · {summary}",if labels.is_de(){"Auflagen über die Befehlspalette angeben"}else{"Enter supports from the command palette"}); }
    if wall_saw { summary = format!("{} · {summary}", labels.wall_saw_pick.as_str()); }
    if palletizer { summary = format!("{} · {summary}", if labels.is_de(){"Auflagen und Masse über Befehlspalette angeben"}else{"Enter supports and mass in the command palette"}); }
    if planer { summary = format!("{} · {summary}", labels.planer_pick.as_str()); }
    if circular { summary = format!("{} · {summary}", labels.circular_pick.as_str()); }
    if orbital { summary = format!("{} · {summary}",if labels.is_de(){"Vakuumannahmen über die Befehlspalette eingeben"}else{"Enter vacuum assumptions from the command palette"}); }
    if miter { summary = format!("{} · {summary}", labels.sliding_miter_pick.as_str()); }
    if wall_chaser { summary = format!("{} · {summary}",labels.wall_chaser_pick.as_str()); }
    if biscuit { summary = format!("{} · {summary}",if labels.is_de(){"Die Holzkante auf Blatthöhe wählen."}else{"Choose the timber edge at the blade height."}); }
    if forstner { summary = format!("{} · {summary}",if labels.is_de(){"Eine freie Position auf der Holzoberseite wählen."}else{"Choose an unobstructed position on the timber top face."}); }
    if twist_drill { summary = format!("{} · {summary}", labels.requires_twist_entry.as_str()); }
    if blind_rivet { summary = format!("{} · {summary}", labels.requires_rivet_bores.as_str()); }
    if spot_weld { summary = format!("{} · {summary}", labels.requires_weld_contact.as_str()); }
    if countersink { summary = format!("{} · {summary}", labels.requires_open_bore.as_str()); }
    let (marker, status, description) = match state {
        PreviewState::Ok => ("", None, summary),
        PreviewState::Warning => ("⚠ ", Some(labels.validation_warning.as_str()), format!("{} · {summary}", reason(&preview.outcomes, RuleSeverity::Warning, labels))),
        PreviewState::Blocked => {
            let why = if let Some(requirement) = unmet_stock { requirement.to_owned() }
                else if !geometry_checked && ctx.is_none() { labels.no_valid_stock.as_str().to_owned() }
                else { reason(&preview.outcomes, RuleSeverity::Error, labels) };
            ("✕ ", Some(labels.placement_blocked.as_str()), format!("{why} · {summary}"))
        }
    };
    let label = format!("{marker}{} — {}", machine.label.resolve(locale), capability.label.resolve(locale));
    let description = fit(&description);
    let mut item = if state == PreviewState::Blocked {
        tree_item_desc(&id, semio_s_artifact_process_process3d_kit::ui_label(&label)?, Some(description.clone()))?
    } else {
        let args = semio_s_artifact_process_process3d_kit::ui_value_map([("capabilityId", semio_s_artifact_process_process3d_kit::ui_value_text(&capability.id)?), ("machineId", semio_s_artifact_process_process3d_kit::ui_value_text(&machine.id)?)])?;
        let action = if needs_position { "placeCapability" } else { "addStep" };
        let mut item = iconed_tree_item_with_action(&id, &label, &capability.icon_id, process3d_action(action, Some(args)))?;
        if let semio_plugin::Component::TreeItem(props) = &mut item.component {
            props.description = semio_plugin::UiText::try_from_str(&description);
            if !needs_position {
                props.row_actions.try_push(row_action("crosshair", labels.place_capability.as_str(), "placeCapability", RowActionPlacement::Row)?)
                    .map_err(|_| semio_plugin::PluginAssemblyError::new("ui.catalogue.row-actions", "capability placement action admission failed"))?;
            }
        }
        item
    };
    if let semio_plugin::Component::TreeItem(props) = &mut item.component {
        props.icon = Some(semio_plugin::UiText::try_from_str(&capability.icon_id).ok_or_else(|| semio_plugin::PluginAssemblyError::new("ui.catalogue.icon", "fixed capability icon admission failed"))?);
        props.default_open = Some(state != PreviewState::Ok);
    }
    item.disabled = state == PreviewState::Blocked;
    item.accessibility.label = Some(semio_s_artifact_process_process3d_kit::ui_label(fit(&format!("{} — {}", machine.label.resolve(locale), capability.label.resolve(locale))))?);
    if let Some(status) = status {
        item.accessibility.description = Some(semio_s_artifact_process_process3d_kit::ui_label(fit(&format!("{status}: {description}")))?);
    }
    let rows = checklist(capability, &preview.outcomes, labels)
        .into_iter()
        .map(|line| tree_item(format!("{id}.rule.{}", line.rule_id), fit(&line.text).as_str()))
        .collect::<semio_plugin::UiAssemblyResult<Vec<_>>>()?;
    item.try_with_children(rows).map_err(|_| semio_plugin::PluginAssemblyError::new("ui.catalogue.rules", "capability rule rows admission failed"))
}

/// 🏭️ Groups capability rows by catalog and shows why unavailable operations cannot be added.
pub fn render(snapshot: &Process3dSnapshot, workshop_catalog: &[semio_s_artifact_process_process3d_kit::SharedUtf8], labels: &Process3dLabels, windows: &TreeWindows<'_>) -> semio_plugin::UiAssemblyResult<semio_plugin::BuiltNode> {
    let ctx = validation_context_for_stock(&snapshot.stock_payload);
    let installed = installed_catalogs(workshop_catalog);
    let mut builder = PanelTreeBuilder::new("process3d-play-catalogue")?;
    let mut workshop_machines: Vec<&WorkshopMachine> = Vec::new();
    let mut catalog_sections: Vec<(&str, Vec<&WorkshopMachine>)> = Vec::new();
    for machine in &snapshot.workshop.machines {
        let Some(catalog_id) = machine.catalog_id.as_deref() else {
            workshop_machines.push(machine);
            continue;
        };
        match catalog_sections.iter_mut().find(|(existing, _)| *existing == catalog_id) {
            Some((_, machines)) => machines.push(machine),
            None => catalog_sections.push((catalog_id, vec![machine])),
        }
    }
    if !workshop_machines.is_empty() {
        let entries = capability_entries(workshop_machines.iter().copied());
        builder = builder.window_section(windows, PROCESS_3D_PLAY_CATALOGUE_WORKSHOP, Some(semio_s_artifact_process_process3d_kit::ui_label(labels.workshop.as_str())?), true, &entries, |(machine, capability)| {
            capability_row(machine, capability, snapshot, ctx.as_ref(), labels)
        })?;
    }
    for (catalog_id, machines) in catalog_sections.iter() {
        let section_id = format!("process3d-play-catalogue.{catalog_id}");
        let section_label = semio_s_artifact_process_process3d_kit::ui_label(catalog_label(&installed, catalog_id, labels))?;
        let entries = capability_entries(machines.iter().copied());
        builder = builder.window_section(windows, &section_id, Some(section_label), false, &entries, |(machine, capability)| capability_row(machine, capability, snapshot, ctx.as_ref(), labels))?;
    }
    let stock_kinds = [
        ("process3d-catalogue.stock-box", labels.stock_kind_box.as_str(), "box", Some(("box", "unspecified"))),
        ("process3d-catalogue.stock-cylinder", labels.stock_kind_cylinder.as_str(), "cylinder", Some(("cylinder", "unspecified"))),
        ("process3d-catalogue.stock-sphere", labels.stock_kind_sphere.as_str(), "circle", Some(("sphere", "unspecified"))),
        ("process3d-catalogue.stock-fresh-concrete", labels.fresh_concrete_stock.as_str(), "box", Some(("box", "freshConcrete"))),
        ("process3d-catalogue.stock-mild-steel", labels.mild_steel_sheet.as_str(), "box", Some(("box", "mildSteel"))),
            ("process3d-catalogue.stock-mild-steel-plate", labels.mild_steel_plate.as_str(), "box", Some(("plate", "mildSteel"))),
            ("process3d-catalogue.stock-cured-concrete", labels.cured_concrete_stock.as_str(), "box", Some(("box", "concrete"))),
            ("process3d-catalogue.stock-timber", labels.timber_stock.as_str(), "box", Some(("box", "timber"))),
        ("process3d-catalogue.stock-import", labels.import_model.as_str(), "folder-open", None),
    ];
    builder
        .window_section(windows, PROCESS_3D_PLAY_CATALOGUE_STOCK, Some(semio_s_artifact_process_process3d_kit::ui_label(labels.stock.as_str())?), false, &stock_kinds, |(id, label, icon, kind)| {
            let action = match kind {
                Some((kind, material)) => process3d_action("setStock", Some(semio_s_artifact_process_process3d_kit::ui_value_map([
                    ("kind", semio_s_artifact_process_process3d_kit::ui_value_text(kind)?),
                    ("material", semio_s_artifact_process_process3d_kit::ui_value_text(material)?),
                ])?)),
                None => process3d_action("loadModelRequest", None),
            };
            iconed_tree_item_with_action(id, label, icon, action)
        })?
        .build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
