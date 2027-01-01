//! 🕹️ Energy model editor — the framework-owned interaction domain: its definition, the
//! selection/hover snapshot every render reads, and the one lookup that tells which entity family a
//! raw target id belongs to. A target id is the raw `EntityId` (`id.0.to_string()`), so the artifact
//! tree, the inspector and the 3d model window all agree on one vocabulary. Picking itself is
//! framework-owned: a World3d scene stamped with this domain lets the react host dispatch
//! `interactionSelect`/`interactionHover` without any plugin command.

#![allow(async_fn_in_trait)]
#![allow(clippy::too_many_arguments)]

extern crate semio_os_kernel as protocol;
extern crate semio_s_artifact_energy_model_mutations as mutations;
extern crate semio_s_plugin_energy_engine_geometry as geometry;
extern crate semio_s_plugin_energy_engine_kernel as kernel;
extern crate semio_s_plugin_energy_engine_model as model;
extern crate semio_s_artifact_energy_model_snapshot as snapshot;
#[cfg(test)]
extern crate semio_s_artifact_energy_model_examples as examples;

use crate::kernel::coverage;
use crate::snapshot::EnergyModelSnapshot;
use semio_plugin::app::InteractionView;
use semio_plugin::GranularityDefinition;
use semio_plugin::HierarchyProvider;
use semio_plugin::HoverSpec;
use semio_plugin::InteractionDefinition;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::MergeMode;
use semio_plugin::SelectionMethod;
use semio_plugin::SelectionMode;
use semio_plugin::SelectionSpec;

#[path = "🗂️catalogue/🦀️.rs"]
pub mod catalogue;

#[path = "🧺️multi-selection/🦀️.rs"]
pub mod multi_selection;

//#region 🔖️Constants
pub const ENERGY_MODEL_INTERACTION_DOMAIN: &str = "energyModel";
pub const ENERGY_GRANULARITY_ZONE: &str = "zone";
pub const ENERGY_GRANULARITY_SPACE: &str = "space";
pub const ENERGY_GRANULARITY_SURFACE: &str = "surface";
pub const ENERGY_GRANULARITY_FENESTRATION: &str = "fenestration";
pub const ENERGY_GRANULARITY_DOOR: &str = "door";
pub const ENERGY_GRANULARITY_SHADING: &str = "shading";
pub const ENERGY_GRANULARITY_MATERIAL: &str = "material";
pub const ENERGY_GRANULARITY_GLAZING_MATERIAL: &str = "glazingMaterial";
pub const ENERGY_GRANULARITY_GAS_MATERIAL: &str = "gasMaterial";
pub const ENERGY_GRANULARITY_CONSTRUCTION: &str = "construction";
pub const ENERGY_GRANULARITY_THERMOSTAT: &str = "thermostat";
pub const ENERGY_GRANULARITY_LOAD: &str = "load";
pub const ENERGY_GRANULARITY_HVAC: &str = "hvac";
pub const ENERGY_GRANULARITY_SCHEDULE: &str = "schedule";
pub const ENERGY_POINTER_CHANNEL: &str = "pointer";
//#endregion 🔖️Constants

//#region 🔖️Definition
/// 🏷️ The granularities several families pick at, named for what they share.
fn shared_granularity_label(granularity: &str) -> Option<(&'static str, &'static str)> {
    match granularity {
        ENERGY_GRANULARITY_LOAD => Some(("Internal load", "Innere Last")),
        ENERGY_GRANULARITY_HVAC => Some(("HVAC", "Anlagentechnik")),
        ENERGY_GRANULARITY_SCHEDULE => Some(("Schedule", "Zeitplan")),
        _ => None,
    }
}

/// 🕹️ The one energy interaction domain: every document entity family is a granularity.
pub fn energy_model_interaction_definition() -> InteractionDefinition {
    let mut granularities: Vec<GranularityDefinition> = Vec::new();
    for family in catalogue::families() {
        if !granularities.iter().any(|granularity| granularity.id == family.granularity) {
            let shared = shared_granularity_label(&family.granularity);
            let (en, de) = shared.unwrap_or((family.label.en.as_str(), family.label.de.as_str()));
            granularities.push(GranularityDefinition { id: family.granularity.as_str().into(), label: LocalizedLabel::native(en, de), icon_id: family.icon.as_str().into() });
        }
    }
    if !granularities.iter().any(|entry| entry.id == ENERGY_GRANULARITY_DOOR) {
        granularities.push(GranularityDefinition { id: ENERGY_GRANULARITY_DOOR.into(), label: LocalizedLabel::native("Door", "Tür"), icon_id: "frame".into() });
    }
    InteractionDefinition {
        id: ENERGY_MODEL_INTERACTION_DOMAIN.into(),
        label: LocalizedLabel::native("Energy model", "Energiemodell"),
        granularities,
        hierarchy: HierarchyProvider::Flat,
        hover: HoverSpec { enabled: true, transitive: false, channels: vec![ENERGY_POINTER_CHANNEL.to_string()], broadcast: true },
        selection: SelectionSpec {
            modes: vec![SelectionMode::Multiple, SelectionMode::Single],
            methods: vec![SelectionMethod::Pick, SelectionMethod::Rectangle],
            merges: vec![MergeMode::Replace, MergeMode::Additive, MergeMode::Subtractive, MergeMode::Invertive],
            transitive: false,
            broadcast: true,
        },
    }
}
//#endregion 🔖️Definition

//#region 🔖️Snapshot
/// 🕹️ The immutable interaction snapshot one render reads: selected and pointer-hovered entity ids.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct EnergyModelInteractionSnapshot {
    pub selected_ids: Vec<String>,
    pub hovered_ids: Vec<String>,
}

impl EnergyModelInteractionSnapshot {
    pub fn from_interaction(interaction: &InteractionView<'_>) -> Self {
        Self { selected_ids: interaction.selection(ENERGY_MODEL_INTERACTION_DOMAIN).ids.clone(), hovered_ids: interaction.hover(ENERGY_MODEL_INTERACTION_DOMAIN, ENERGY_POINTER_CHANNEL).ids.clone() }
    }
}
//#endregion 🔖️Snapshot

//#region 🔖️Identity
/// 🪪️ One entity family's target id — the raw `EntityId`, spelled once here.
pub fn energy_target_id(id: crate::model::EntityId) -> String {
    id.0.to_string()
}

/// 🚪️ A door target is distinct from numeric targets of other families.
pub fn energy_door_target_id(id: crate::model::EntityId) -> String { format!("d{}", id.0) }

/// 🔎️ Parses the typed door target.
pub fn energy_door_target_entity(target: &str) -> Option<crate::model::EntityId> {
    let id = target.strip_prefix('d')?.parse::<u32>().ok()?;
    (energy_door_target_id(crate::model::EntityId(id)) == target).then_some(crate::model::EntityId(id))
}

/// 🪪️ The granularity a target id belongs to, resolved over every catalogue family.
pub fn energy_entity_kind(snapshot: &EnergyModelSnapshot, id: &str) -> Option<&'static str> {
    let view = snapshot.model.read();
    if let Some(door) = energy_door_target_entity(id) { return view.doors.iter().any(|row| row.id == door).then_some(ENERGY_GRANULARITY_DOOR); }
    catalogue::resolve(&view, id).map(|(family, _)| family.granularity.as_str())
}
//#endregion 🔖️Identity

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests
