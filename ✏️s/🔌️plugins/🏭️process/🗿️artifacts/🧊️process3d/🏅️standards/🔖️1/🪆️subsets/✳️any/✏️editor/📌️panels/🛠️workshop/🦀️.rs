//! 🛠️ Process 3d play app panel — the workshop configurator: installed machines (select, remove) plus
//! one section per installed catalog that still has something left to add — a catalog fully installed,
//! or a machine already installed from it, renders no duplicate row here (it stays visible above, in
//! the installed-machines section, where remove lives).

use semio_s_artifact_process_process3d_kit::iconed_tree_item_with_action;
use semio_s_artifact_process_process3d_kit::installed_catalogs;
use semio_s_artifact_process_process3d_kit::process3d_action;
use semio_s_artifact_process_process3d_kit::editor::process3d::terminology::Process3dLabels;
use semio_s_artifact_process_process3d_kit::{PROCESS3D_GRANULARITY_OBJECT, PROCESS3D_INTERACTION_DOMAIN, PROCESS_3D_PLAY_CONTROLLER_ID};
use semio_s_artifact_process_process3d_model::{snapshot::MachineCatalog, snapshot::Process3dSnapshot, snapshot::WorkshopMachine};
use semio_plugin::row_action;
use semio_plugin::row_target;
use semio_plugin::tree_item;
use semio_plugin::BuiltNode;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::RowActionPlacement;
use semio_plugin::TreeWindows;
use semio_plugin::UiAssemblyResult;

//#region 🔖️Constants
pub const PROCESS_3D_PLAY_BODY_WORKSHOP: &str = "process.play.workshop";
pub const PROCESS_3D_PLAY_WORKSHOP_MACHINES: &str = "process3d-play-workshop.machines";
const PROCESS_3D_PLAY_PANEL_WORKSHOP: &str = "workshop";
//#endregion 🔖️Constants

//#region 🔖️Definition
pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition {
        kind: PanelTabKind::App(PROCESS_3D_PLAY_PANEL_WORKSHOP.into()),
        label: LocalizedLabel::native("Workshop", "Werkstatt"),
        group: PanelGroup::Workbench,
        body_key: Some(PROCESS_3D_PLAY_BODY_WORKSHOP.into()),
        children: Vec::new(),
    }
}
//#endregion 🔖️Definition

//#region 🔖️Render
fn workshop_error(scope: &'static str) -> semio_plugin::PluginAssemblyError {
    semio_plugin::PluginAssemblyError::new("ui.workshop", scope)
}

fn ui_text(value: &str) -> UiAssemblyResult<semio_plugin::UiText> {
    semio_plugin::UiText::try_from_str(value).ok_or_else(|| workshop_error("text"))
}

/// 🛠️ One installed-machine row: ONE target `{id}` and `removeWorkshopMachine` as its own menu row action naming only
/// the verb; selection is the tree's — the row declares the `object` granularity and picks through the tree's single
/// `interactionSelect` binding.
fn machine_row(machine: &WorkshopMachine, labels: &Process3dLabels) -> UiAssemblyResult<BuiltNode> {
    let args = semio_s_artifact_process_process3d_kit::ui_value_map([("id", semio_s_artifact_process_process3d_kit::ui_value_text(&machine.id)?)])?;
    let target = row_target(PROCESS_3D_PLAY_CONTROLLER_ID, Some(args), None)?;
    let mut row_actions = semio_plugin::UiFixedList::default();
    row_actions.try_push(row_action("trash", labels.remove_machine.as_str(), "removeWorkshopMachine", RowActionPlacement::Menu)?).map_err(|_| workshop_error("row-actions"))?;
    let mut item = tree_item(format!("machine:{}", machine.id), semio_s_artifact_process_process3d_kit::ui_label(machine.label.resolve(labels.locale()))?)?;
    if let semio_plugin::Component::TreeItem(props) = &mut item.component {
        props.icon = Some(ui_text(&machine.icon_id)?);
        props.description = semio_plugin::UiText::try_from_str(&crate::preview::fit(machine.description.resolve(labels.locale())));
        props.granularity = Some(ui_text(PROCESS3D_GRANULARITY_OBJECT)?);
        props.row_actions = row_actions;
        props.target = Some(target);
    }
    Ok(item)
}

/// 🕹️ FIRST-CLASS-HOVER-AND-SELECTION-MECHANISM (26/08/14): installed-machine item ids are
/// `"machine:{id}"` — the SAME canonical `"geometry"` domain target the old `selected_id` used for a
/// machine pick — so `.interaction_domain` binding plus the row's own `granularity` make a click a
/// framework pick; the catalog sections' rows stay install ACTIONS, not domain targets, so they
/// declare no granularity.
///
/// 🪟️ Every section is WINDOWED: the installed-machine section states its full count and the per-
/// catalog install sections author themselves closed, so a workshop with a dozen contributed catalogs
/// costs one viewport of rows on first paint (ticket 26/09/16/ARTIFACT-TREE-VIRTUALISED-STREAMING).
pub fn render(snapshot: &Process3dSnapshot, workshop_catalog: &[semio_s_artifact_process_process3d_kit::SharedUtf8], labels: &Process3dLabels, windows: &TreeWindows<'_>) -> UiAssemblyResult<BuiltNode> {
    let mut builder = PanelTreeBuilder::new("process3d-play-workshop")?
        .window_section(windows, PROCESS_3D_PLAY_WORKSHOP_MACHINES, Some(semio_s_artifact_process_process3d_kit::ui_label(labels.machines.as_str())?), true, &snapshot.workshop.machines, |machine| {
            machine_row(machine, labels)
        })?
        .interaction_domain(PROCESS_3D_PLAY_CONTROLLER_ID, PROCESS3D_INTERACTION_DOMAIN)?;
    let capabilities: Vec<_> = snapshot.workshop.machines.iter().flat_map(|machine| machine.capabilities.iter().map(move |capability| (machine, capability))).collect();
    builder = builder.window_section(windows, "process3d-play-workshop.capabilities", Some(semio_s_artifact_process_process3d_kit::ui_label(labels.capability_field.as_str())?), true, &capabilities, |(machine, capability)| {
        let label = format!("{} — {}", machine.label.resolve(labels.locale()), capability.label.resolve(labels.locale()));
        let mut item = tree_item(semio_s_artifact_process_process3d_kit::process3d_capability_row_id(&machine.id, &capability.id), semio_s_artifact_process_process3d_kit::ui_label(&label)?)?;
        if let semio_plugin::Component::TreeItem(props) = &mut item.component {
            props.icon = Some(ui_text(&capability.icon_id)?);
            props.description = semio_plugin::UiText::try_from_str(&crate::preview::fit(capability.description.resolve(labels.locale())));
            props.granularity = Some(ui_text(PROCESS3D_GRANULARITY_OBJECT)?);
        }
        Ok(item)
    })?;
    let installed_ids: std::collections::BTreeSet<&str> = snapshot.workshop.machines.iter().map(|machine| machine.id.as_str()).collect();
    for catalog in installed_catalogs(workshop_catalog).iter() {
        let catalog_id = catalog.catalog_id();
        let installable: Vec<_> = catalog.machines().into_iter().filter(|machine| !installed_ids.contains(machine.id.as_str())).collect();
        if installable.is_empty() {
            continue;
        }
        let section_id = format!("process3d-play-workshop.catalog.{catalog_id}");
        builder = builder.window_section(windows, &section_id, Some(semio_s_artifact_process_process3d_kit::ui_label(catalog.label().resolve(labels.locale()))?), false, &installable, |machine| {
            let id = format!("process3d-workshop.catalog.{catalog_id}.{}", machine.id);
            let args = semio_s_artifact_process_process3d_kit::ui_value_map([("catalogId", semio_s_artifact_process_process3d_kit::ui_value_text(catalog_id)?), ("machineId", semio_s_artifact_process_process3d_kit::ui_value_text(&machine.id)?)])?;
            let mut item = iconed_tree_item_with_action(id, machine.label.resolve(labels.locale()), &machine.icon_id, process3d_action("addWorkshopMachine", Some(args)))?;
            if let semio_plugin::Component::TreeItem(props) = &mut item.component {
                props.description = semio_plugin::UiText::try_from_str(&crate::preview::fit(machine.description.resolve(labels.locale())));
            }
            Ok(item)
        })?;
    }
    builder.build()
}
//#endregion 🔖️Render

//#region 🧪️Tests
//#endregion 🧪️Tests
