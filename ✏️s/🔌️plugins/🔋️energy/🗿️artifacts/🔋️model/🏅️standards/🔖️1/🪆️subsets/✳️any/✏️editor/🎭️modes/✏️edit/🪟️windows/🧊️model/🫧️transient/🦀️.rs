//! 🫧️ The ephemeral gesture state of one exact 3D model window: the armed tool it belongs to, the placed and hovered
//! points (xyz triples), what a press grabbed, the typed height and level of drawn zones and the last refusal. Nothing
//! of it is persisted or shared, and a cancelled gesture leaves only the typed height and level behind.

use semio_framework_value_derive::{FromValue, ToValue};

/// 🧵️ One window's open gesture.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase", deny_unknown_fields)]
pub struct EnergyModelWindowTransient {
    pub tool: String,
    pub points: Vec<f64>,
    pub cursor: Vec<f64>,
    pub held: bool,
    pub grab: String,
    pub target: u32,
    pub corner: u32,
    pub height: f64,
    pub base: f64,
    pub problem: String,
}

semio_framework_value::artifact_retire_struct!(EnergyModelWindowTransient { tool, points, cursor, held, grab, target, corner, height, base, problem });

semio_plugin::transient_root! {
    state: EnergyModelWindowTransient,
    mutation: EnergyModelWindowTransientMutation,
    diff: EnergyModelWindowTransientDiff,
    owner: "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️model/🫧️transient",
    kind: "set-window-transient",
    display_name: "Set Energy Model Window Transient",
    payload_schema: "energy.model.3d.window.transient",
    envelope: "s.energy.model.3d.window.transient",
    extension: "energymodel3dtransient",
    fields: { tool: String, points: Vec<f64>, cursor: Vec<f64>, held: bool, grab: String, target: u32, corner: u32, height: f64, base: f64, problem: String },
}

semio_plugin::window_transient_owners! {
    state: EnergyModelWindowTransient,
    mutation: EnergyModelWindowTransientMutation,
    windows: {
        EnergyModelWindowTransientOwner => crate::windows::model::WINDOW_KIND_ID,
    },
}
