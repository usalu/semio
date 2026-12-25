//! 🚪️ The door rows of the artifact tree, nested under their host surface after its windows.

use super::*;
use crate::model::Door;

/// 🏷️ The tree label of a door.
pub fn door_label(door: &Door) -> String {
    format!("{} · {} m²", door.name, scalar(door.area_m2))
}

/// 🌳️ One door row.
pub(super) fn door_row(door: &Door, interaction: &EnergyModelInteractionSnapshot, locale: Locale) -> UiAssemblyResult<BuiltNode> {
    let id = energy_target_id(door.id);
    entity_row(&id, ENERGY_GRANULARITY_DOOR, &door_label(door), say(locale, "Door", "Tür"), "frame", false, MarkedAs::of(interaction, &id))
}
