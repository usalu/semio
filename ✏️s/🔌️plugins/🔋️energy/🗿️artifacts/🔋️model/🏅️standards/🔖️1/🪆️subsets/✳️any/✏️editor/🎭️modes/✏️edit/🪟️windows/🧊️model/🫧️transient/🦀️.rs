//! 🫧️ The ephemeral gesture state of one exact 3D model window: the armed tool it belongs to, the placed and hovered
//! points (xyz triples), what a press grabbed, the typed height and level of drawn zones, the last refusal and the stamp of the building an open gesture started on. Nothing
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
    pub stamp: u32,
    /// 🗓️ The month of the results the window shows, `0` the whole run.
    pub period: u32,
}

semio_framework_value::artifact_retire_struct!(EnergyModelWindowTransient { tool, points, cursor, held, grab, target, corner, height, base, problem, stamp, period });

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
    fields: { tool: String, points: Vec<f64>, cursor: Vec<f64>, held: bool, grab: String, target: u32, corner: u32, height: f64, base: f64, problem: String, stamp: u32, period: u32 },
}

semio_plugin::window_transient_owners! {
    state: EnergyModelWindowTransient,
    mutation: EnergyModelWindowTransientMutation,
    windows: {
        EnergyModelWindowTransientOwner => crate::WINDOW_KIND_ID,
    },
}
