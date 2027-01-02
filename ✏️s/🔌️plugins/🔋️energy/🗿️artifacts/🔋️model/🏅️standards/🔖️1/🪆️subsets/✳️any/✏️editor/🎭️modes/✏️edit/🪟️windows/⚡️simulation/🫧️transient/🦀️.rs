//! 🫧️ Window-local station reads for the selected linked or captured weather source.

use super::epw_binding::Station;
use semio_framework_value_derive::{FromValue, ToValue};

/// 📎️ One pinned station answer bound to the committed revision that asked for it.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::RetireOwned)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct CapturedStation {
    pub revision: [u8; 32],
    pub station: Station,
}

/// 🛰️ One window's station.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct EnergySimulationWindowTransient {
    pub station: String,
    pub captured_station: Option<CapturedStation>,
}

semio_framework_value::artifact_retire_struct!(EnergySimulationWindowTransient { station, captured_station });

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
    fields: { station: String, captured_station: Option<CapturedStation> },
}

semio_plugin::window_transient_owners! {
    state: EnergySimulationWindowTransient,
    mutation: EnergySimulationWindowTransientMutation,
    windows: {
        EnergySimulationWindowTransientOwner => crate::windows::simulation::WINDOW_KIND_ID,
    },
}
