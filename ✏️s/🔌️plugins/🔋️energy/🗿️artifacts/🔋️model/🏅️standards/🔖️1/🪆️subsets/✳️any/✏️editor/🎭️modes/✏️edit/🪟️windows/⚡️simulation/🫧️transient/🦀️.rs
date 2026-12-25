//! 🫧️ The ephemeral state of one exact simulation window: the station read from its linked EPW artifact, as the JSON of
//! one [`crate::windows::simulation::epw_binding::Station`]. Nothing of it is persisted or shared.

use semio_framework_value_derive::{FromValue, ToValue};

/// 🛰️ One window's station.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct EnergySimulationWindowTransient {
    pub station: String,
}

semio_framework_value::artifact_retire_struct!(EnergySimulationWindowTransient { station });

semio_plugin::transient_root! {
    state: EnergySimulationWindowTransient,
    mutation: EnergySimulationWindowTransientMutation,
    diff: EnergySimulationWindowTransientDiff,
    owner: "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/⚡️simulation/🫧️transient",
    kind: "set-window-transient",
    display_name: "Set Energy Simulation Window Transient",
    payload_schema: "energy.model.simulation.window.transient",
    envelope: "s.energy.model.simulation.window.transient",
    extension: "energymodelsimulationtransient",
    fields: { station: String },
}

semio_plugin::window_transient_owners! {
    state: EnergySimulationWindowTransient,
    mutation: EnergySimulationWindowTransientMutation,
    windows: {
        EnergySimulationWindowTransientOwner => crate::windows::simulation::WINDOW_KIND_ID,
    },
}
