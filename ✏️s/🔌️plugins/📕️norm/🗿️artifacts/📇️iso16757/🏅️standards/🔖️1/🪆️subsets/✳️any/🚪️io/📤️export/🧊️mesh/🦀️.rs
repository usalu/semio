//! 🧊️ ISO 16757 product geometry to the semio mesh hub. Convention: metres, catalogue axes unchanged (x width, y height, z depth). Only unrotated box bodies are exact; everything else is named.

use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_os_kernel::io_schema::{IoError, IoFidelity, IoPayload, IoResult};
use semio_s_artifact_norm_iso16757_model::part_2::{GeometryCatalogue, GeometryNode};
use semio_s_artifact_norm_iso16757_model::Iso16757Snapshot;
use semio_s_plugin_norm_io::mesh::{cuboid, exact_sum, loss, payload, MESH};

const MAX_NODES: usize = 4096;
const MAX_REFERENCE_DEPTH: usize = 16;

/// 📤️ Lossy export of the product bodies of an ISO 16757 catalogue.
pub struct MeshHub;
impl Serializer<Iso16757Snapshot> for MeshHub {
    const INTO: semio_framework_artifact_reference::Dialect = MESH;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &Iso16757Snapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let catalogue = &from.geometry;
        let mut meshes = Vec::new();
        let mut losses = vec![loss("norm.mesh.catalogue", "catalogue, dictionary, selection, part numbers and exchange process are not geometry and are not carried")];
        let mut budget = MAX_NODES;
        for id in catalogue.objects.keys() {
            control.checkpoint().map_err(IoError::from_value_error)?;
            let Some(object) = catalogue.objects.get(id) else { continue };
            for (present, what) in [(object.symbolic.is_some(), "symbolic geometry"), (!object.spaces.is_empty(), "space envelopes"), (!object.surfaces.is_empty(), "semantic surfaces"), (!object.ports.is_empty(), "ports"), (!object.parameter_bindings.is_empty(), "parameter bindings")] {
                if present {
                    losses.push(loss("norm.mesh.omitted", format!("{what} of geometry object {id} are not carried")));
                }
            }
            let Some(shape) = &object.shape else {
                losses.push(loss("norm.mesh.shape", format!("geometry object {id} states no shape")));
                continue;
            };
            body(catalogue, id, shape, &mut budget, &mut meshes, &mut losses);
        }
        payload(meshes, losses, control)
    }
}

fn body(catalogue: &GeometryCatalogue, id: &str, shape: &GeometryNode, budget: &mut usize, meshes: &mut Vec<semio_s_plugin_norm_io::mesh::Mesh>, losses: &mut Vec<semio_framework_diagnostic::Diagnostic>) {
    let mut pending = vec![(shape, [0.0_f64; 3], 0_usize)];
    let mut boxes = 0_usize;
    while let Some((node, origin, depth)) = pending.pop() {
        let Some(left) = budget.checked_sub(1) else {
            losses.push(loss("norm.mesh.limit", format!("geometry object {id} exceeds the node limit")));
            return;
        };
        *budget = left;
        match node {
            GeometryNode::Primitive { kind, parameters } if kind == "box" => {
                let size = ["width", "height", "depth"].map(|key| parameters.get(&key.to_string()).copied().filter(|value| value.is_finite() && *value > 0.0));
                let [Some(width), Some(height), Some(deep)] = size else {
                    losses.push(loss("norm.mesh.parameter", format!("a box of geometry object {id} lacks a positive width, height or depth")));
                    continue;
                };
                let size = [width, height, deep];
                match [0, 1, 2].map(|axis| exact_sum(origin[axis], size[axis])) {
                    [Some(x), Some(y), Some(z)] => {
                        meshes.push(cuboid(format!("{id}/{boxes}"), origin, [x, y, z]));
                        boxes += 1;
                    }
                    _ => losses.push(loss("norm.mesh.rounding", format!("a box of geometry object {id} has a corner that cannot be stated without rounding"))),
                }
            }
            GeometryNode::Primitive { kind, .. } => losses.push(loss("norm.mesh.curved", format!("{kind} of geometry object {id} is not carried: tessellating it would round its dimensions"))),
            GeometryNode::Transform { translation, rotation_deg, child } => {
                if rotation_deg.iter().any(|angle| *angle != 0.0) {
                    losses.push(loss("norm.mesh.rotation", format!("a rotated body of geometry object {id} is not carried: its corners would be rounded")));
                    continue;
                }
                match [0, 1, 2].map(|axis| exact_sum(origin[axis], translation[axis])) {
                    [Some(x), Some(y), Some(z)] => pending.push((child, [x, y, z], depth)),
                    _ => losses.push(loss("norm.mesh.rounding", format!("a translation of geometry object {id} cannot be applied without rounding"))),
                }
            }
            GeometryNode::Boolean { .. } => losses.push(loss("norm.mesh.boolean", format!("a boolean body of geometry object {id} is not evaluated and is not carried"))),
            GeometryNode::Reference { geometry_id } => match catalogue.objects.get(geometry_id).and_then(|object| object.shape.as_ref()) {
                Some(shape) if depth < MAX_REFERENCE_DEPTH => pending.push((shape, origin, depth + 1)),
                _ => losses.push(loss("norm.mesh.reference", format!("reference {geometry_id} of geometry object {id} is missing or cyclic"))),
            },
        }
    }
}
