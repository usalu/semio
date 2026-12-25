//! 🌍️ What the commit families of the CAD interaction engine work on: the scene and its operands, the result types,
//! the refusals, the outcome a commit answers and the families that need no computed edit.
//! @see `semio-s-artifact-cad-cad-interaction-commits`

use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::{CadObject, CadObjectName};
use std::collections::HashMap;

#[path = "../🧵️wires/🦀️.rs"]
pub mod wires;
#[path = "../🧲️scene/🦀️.rs"]
pub mod scene;
#[path = "../🎯️operands/🦀️.rs"]
pub mod operands;
#[path = "../🧱️results/🦀️.rs"]
pub mod results;
#[path = "../〰️curves/🦀️.rs"]
pub mod curves;
#[path = "../🔀️solids/🦀️.rs"]
pub mod solids;
#[path = "../📏️measures/🦀️.rs"]
pub mod measures;
#[path = "../🗒️annotations/🦀️.rs"]
pub mod annotations;
#[path = "../🧭️work-plane/🦀️.rs"]
pub mod work_plane;
#[path = "../🏗️construct/🦀️.rs"]
pub mod construct;
#[path = "../📐️quantities/🦀️.rs"]
pub mod quantities;
#[path = "../🚫️refusal/🦀️.rs"]
pub mod refusal;
#[path = "../🔄️transforms/🦀️.rs"]
pub mod transforms;
#[path = "../🧊️parts/🦀️.rs"]
pub mod parts;
#[path = "../🏠️hosts/🦀️.rs"]
pub mod hosts;

pub use measures::{Measurement, Quantity};
pub use refusal::{CommitRefusal, RefusalReason};
pub use results::{Copied, CreatedObject, Replacement};
pub use scene::CommitScene;

/// 📍️ A point as its `[x, y, z]` value.
pub fn vec3_json(point: [f64; 3]) -> DslValue {
    DslValue::Array(vec![DslValue::float(point[0]), DslValue::float(point[1]), DslValue::float(point[2])])
}

/// 📍️ The point an `[x, y, z, …]` value names.
pub fn parse_vec3(value: &DslValue) -> Option<[f64; 3]> {
    let array = value.as_array()?;
    if array.len() < 3 {
        return None;
    }
    Some([array[0].as_f64()?, array[1].as_f64()?, array[2].as_f64()?])
}

/// 🏷️ The object id a selection target names: an `{ id, kind }` record or a bare id string.
pub fn target_id(target: &DslValue) -> Option<String> {
    target.as_str().map(str::to_string).or_else(|| target.get("id").and_then(|id| id.as_str()).map(str::to_string))
}

/// 📏️ The distance between two points.
pub fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}

/// 🎯️ What a committed session asks the document to do.
#[derive(Clone, Debug, PartialEq)]
pub enum CommitOutcome {
    /// 🧱️ New parametric objects for the session's pane.
    Objects(Vec<CadObject>),
    /// 🧵️ New curves for the session's pane, each carrying its exact wire.
    Curves(Vec<CreatedObject>),
    /// 🚚️ Move the selected `targets` by `delta`.
    Move { targets: Vec<String>, delta: [f64; 3] },
    /// 📋️ Duplicate the selected `targets` `count` times, the n-th copy offset by n times `delta`.
    Copy { targets: Vec<String>, delta: [f64; 3], count: u32 },
    /// 🌀️ Turn each of the `targets` about `axis` by `angle` (radians), then move it by its entry of `offsets`.
    Rotate { targets: Vec<String>, axis: [f64; 3], angle: f64, offsets: Vec<(String, [f64; 3])> },
    /// ⚖️ Scale each of the `targets` by `factors` along its own axes, then move it by its entry of `offsets`.
    Scale { targets: Vec<String>, factors: [f64; 3], offsets: Vec<(String, [f64; 3])> },
    /// 🔁️ A topology edit: objects created (parametric or carrying exact owned topology) and objects consumed.
    Replace(Replacement),
    /// 📏️ A measure: nothing changes in the document, the HUD shows the value.
    Measured(Measurement),
    /// 🗒️ A dimension or note to persist; the caller names its model.
    Annotate(Box<semio_s_artifact_cad_cad_model::snapshot::CadAnnotation>),
    /// 🧭️ A construction plane to persist and draw on.
    Plane(Box<semio_s_artifact_cad_cad_model::snapshot::CadConstructionPlane>),
    /// 📞️ A caller whose result is the one its callee already committed.
    Delegated,
    /// 🚫️ The operands cannot take this commit (a cutter that misses, a kernel refusal); the session closes and the HUD says why.
    Rejected(CommitRefusal),
}

/// 🎯️ The selected object ids under context field `field`: `{ id, kind }` records or bare id strings.
pub fn context_ids(context: &HashMap<String, DslValue>, field: &str) -> Vec<String> {
    context.get(field).and_then(|value| value.as_array()).map(|targets| targets.iter().filter_map(target_id).collect()).unwrap_or_default()
}

/// 📨️ Everything a commit family reads: the scene, the session context, the evaluated commit params, the typology
/// and name a result takes, and the id source.
pub struct Request<'a, F: Fn(&str) -> String> {
    pub scene: &'a CommitScene,
    pub context: &'a HashMap<String, DslValue>,
    pub params: &'a HashMap<String, DslValue>,
    pub typology: &'a str,
    pub name: &'a CadObjectName,
    pub next_id: &'a F,
}
