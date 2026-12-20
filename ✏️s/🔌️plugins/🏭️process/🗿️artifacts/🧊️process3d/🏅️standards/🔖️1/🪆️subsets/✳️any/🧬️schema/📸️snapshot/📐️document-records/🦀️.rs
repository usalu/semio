//! 📐️ Document records of the process3d snapshot: the axis and flag defaults, the pose and step origin, the working solid, the stock, the process measure and step with their patches and the working scene. See [`super`].

extern crate semio_os_kernel as protocol;

use protocol::{Identified, Patchable};
pub use semio_s_artifact_process_process3d_measure_records::{AssumedVacuumHold, ChainBarFamily, Pose, ProcessMeasure, ProfileProcess, StockMaterial, WorkingSolid};
use semio_framework_value_derive::{FromValue, ToValue};

//#region 🔖️Document
/// 🪪️ The id of the `index`-th output piece of step `step_id`.
pub fn piece_id(step_id: &str, index: usize) -> String {
    format!("{step_id}#{index}")
}

/// 📎️ The id of the component an attach step `step_id` fuses on.
pub fn attachment_id(step_id: &str) -> String {
    format!("{step_id}@component")
}

/// 🔎️ The `(producer step id, output index)` a piece id names; `None` for the stock (or any id without an output suffix).
pub fn piece_producer(piece_id: &str) -> Option<(&str, usize)> {
    let (step, index) = piece_id.rsplit_once('#')?;
    Some((step, index.parse().ok()?))
}

fn default_true() -> bool {
    true
}

/// 🏭️ Provenance: which workshop machine/capability produced a step (display + future re-validation).
/// Purely informational — kernel replay only ever reads `ProcessMeasure`, never resolves this back to a
/// workshop entry, so editing or removing the machine/capability can never retroactively change
/// already-authored geometry.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeJsonBorrow)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct StepOrigin {
    pub machine_id: String,
    pub capability_id: String,
}
//#endregion 🔖️Document

//#region 🔖️Document
//#region 🔖️WorkingScene
/// 🪵️ The raw workpiece the process starts from — ephemeral working-scene counterpart of the
/// persisted `stock_id`/`stock_label`/`stock_pose`/`stock_solid` fields on `Process3dSnapshot`.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Stock {
    pub id: String,
    pub label: String,
    pub solid: WorkingSolid,
    pub pose: Pose,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub material: Option<StockMaterial>,
}

impl Default for Stock {
    fn default() -> Self {
        Self { id: "stock".into(), label: "Stock".into(), material: None, solid: WorkingSolid::default(), pose: Pose::default() }
    }
}

/// 📏️ Bounds of the centered flat-end cutter swept between the two surveyed endpoints.
pub fn routed_pass_bounds(diameter: f64, depth: f64, path: &[[f64; 2]; 2], pose: &Pose) -> Option<([f64; 3], [f64; 3])> {
    if !diameter.is_finite() || diameter <= 0.0 || !depth.is_finite() || depth <= 0.0 || pose.angle != 0.0
        || !pose.position.iter().chain(&pose.axis).chain(path.iter().flatten()).all(|value| value.is_finite()) {
        return None;
    }
    let distance = (path[1][0] - path[0][0]).hypot(path[1][1] - path[0][1]);
    if !distance.is_finite() || distance <= 0.0 {
        return None;
    }
    let radius = diameter / 2.0;
    let min = [
        pose.position[0] + path[0][0].min(path[1][0]) - radius,
        pose.position[1] + path[0][1].min(path[1][1]) - radius,
        pose.position[2] - depth,
    ];
    let max = [
        pose.position[0] + path[0][0].max(path[1][0]) + radius,
        pose.position[1] + path[0][1].max(path[1][1]) + radius,
        pose.position[2],
    ];
    (0..3).all(|axis| min[axis].is_finite() && max[axis].is_finite() && min[axis] < max[axis]).then_some((min, max))
}

/// 🛤️ Validates the durable route against the original stock before mutation or replay.
pub fn validate_routed_step(stock_id: &str, solid: &WorkingSolid, stock_pose: &Pose, input: &str, measure: &ProcessMeasure) -> Result<(), &'static str> {
    let ProcessMeasure::RoutedPass { diameter, depth, path, pose } = measure else { return Ok(()); };
    if input != stock_id {
        return Err("A routed pass must target the original stock.");
    }
    let WorkingSolid::Box { width, depth: stock_depth, height } = solid else {
        return Err("A routed pass requires rectangular stock.");
    };
    if stock_pose.angle != 0.0 || !stock_pose.position.iter().all(|coordinate| coordinate.is_finite()) {
        return Err("Routed stock must be aligned with the machine bed.");
    }
    let size = [*width, *stock_depth, *height];
    if !size.into_iter().all(|value| value.is_finite() && value > 0.0) {
        return Err("Routed stock must have positive finite dimensions.");
    }
    let (min, max) = routed_pass_bounds(*diameter, *depth, path, pose).ok_or("The routed pass has an invalid cutter, depth, or path.")?;
    let stock_min: [f64; 3] = std::array::from_fn(|axis| stock_pose.position[axis] - size[axis] / 2.0);
    let stock_max: [f64; 3] = std::array::from_fn(|axis| stock_pose.position[axis] + size[axis] / 2.0);
    if (0..3).any(|axis| !stock_min[axis].is_finite() || !stock_max[axis].is_finite() || stock_min[axis] >= stock_max[axis]) {
        return Err("Routed stock bounds are invalid.");
    }
    let level_tolerance = 16.0 * f64::EPSILON * stock_max[2].abs().max(size[2]);
    if (max[2] - stock_max[2]).abs() > level_tolerance || min[2] < stock_min[2] - level_tolerance {
        return Err("The routed pass must start on the stock top and stay within its depth.");
    }
    if (0..2).any(|axis| min[axis] < stock_min[axis] || max[axis] > stock_max[axis]) {
        return Err("The routed cutter footprint extends outside the stock.");
    }
    Ok(())
}

/// 🎞️ One ordered step of the process timeline — ephemeral working-scene counterpart of one
/// `SemioFlowSnapshot` `FlowNode` (see `flow_node_from_process_step`/`process_step_from_flow_node`).
#[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::NativeReceive, semio_framework_value::CanonicalJsonTree, semio_framework_value_derive::NativeJsonBorrow)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct ProcessStep {
    pub id: String,
    pub label: String,
    pub input: String,
    #[value(default = "default_true")]
    pub enabled: bool,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<StepOrigin>,
    pub measure: ProcessMeasure,
}

impl Identified<String> for ProcessStep {
    fn id(&self) -> &String {
        &self.id
    }
}

/// 🩹️ Sparse edit for a `ProcessStep` — `None` fields are left untouched.
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct ProcessStepPatch {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub enabled: Option<bool>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub measure: Option<ProcessMeasure>,
    /// 🏭️ Outer `Option` = "this patch touches origin"; inner `Option` = the new value (`None` clears it).
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<Option<StepOrigin>>,
}

impl Patchable<ProcessStepPatch> for ProcessStep {
    fn apply_patch(&mut self, patch: &ProcessStepPatch) {
        if let Some(label) = &patch.label {
            self.label = label.clone();
        }
        if let Some(enabled) = patch.enabled {
            self.enabled = enabled;
        }
        if let Some(input) = &patch.input {
            self.input = input.clone();
        }
        if let Some(measure) = &patch.measure {
            self.measure = measure.clone();
        }
        if let Some(origin) = &patch.origin {
            self.origin = origin.clone();
        }
    }
}

/// 🧱️ The full ephemeral working scene: current stock + ordered step timeline, exactly the shape
/// `Process3dSnapshot` used to carry inline before this migration. Lives beside the persisted
/// document — populated at mutation-diff-build time (`process_working_scene_to_snapshot`, the WRITE
/// direction — the only place literal content is in hand) or at fixture-construction time; the READ
/// direction (`process_working_scene_from_snapshot`, resolving a persisted document's composed
/// children back into a working scene) is a documented gap until a real `LinkResolver`/
/// `ChildStoreFactory` seam reaches `ArtifactApp::handle` (checked directly against
/// `🔌️plugin/🦀️.rs`, W1-owned, confirmed still absent as of this wave — see
/// `process_working_scene_from_snapshot`'s own doc comment).
#[derive(Clone, Debug, Default, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct ProcessWorkingScene {
    pub stock: Stock,
    pub steps: Vec<ProcessStep>,
}
//#endregion 🔖️WorkingScene
//#endregion 🔖️Document

