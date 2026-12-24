//! 🧊️ VDI 3805 parametric geometry to the semio mesh hub. Convention: metres, axes unchanged. VDI 3805 states only bounding boxes and connection points, so each mesh is the bounding box, never the product shape.

use semio_os_kernel::io::io_mechanism::{ArchiveChildren, IoRunControl, Serializer};
use semio_os_kernel::io_schema::{IoError, IoFidelity, IoPayload, IoResult};
use semio_s_artifact_norm_vdi3805_model::Vdi3805Snapshot;
use semio_s_plugin_norm_io::mesh::{cuboid, exact_product, loss, payload, MESH};

/// 📤️ Lossy export of the bounding boxes of a VDI 3805 catalogue.
pub struct MeshHub;
impl Serializer<Vdi3805Snapshot> for MeshHub {
    const INTO: semio_framework_artifact_reference::Dialect = MESH;
    const FIDELITY: IoFidelity = IoFidelity::Lossy;
    async fn serialize(from: &Vdi3805Snapshot, _: &ArchiveChildren, control: &mut IoRunControl<'_, '_>) -> IoResult<IoPayload> {
        let mut meshes = Vec::new();
        let mut losses = vec![loss("norm.mesh.bounds", "only bounding boxes are carried, not product shapes, catalogue records or characteristic curves")];
        for id in from.geometry.keys() {
            control.checkpoint().map_err(IoError::from_value_error)?;
            let Some(geometry) = from.geometry.get(id) else { continue };
            if !geometry.connections.is_empty() {
                losses.push(loss("norm.mesh.omitted", format!("connection points of geometry {id} are not carried")));
            }
            if geometry.parameters.keys().any(|key| key != "scale") {
                losses.push(loss("norm.mesh.omitted", format!("parameters of geometry {id} other than scale are not carried")));
            }
            let scale = geometry.parameters.get(&"scale".to_string()).copied().unwrap_or(1.0);
            let bounds = geometry.bbox;
            let min = [bounds.min_x, bounds.min_y, bounds.min_z].map(|value| exact_product(value, scale));
            let max = [bounds.max_x, bounds.max_y, bounds.max_z].map(|value| exact_product(value, scale));
            match (min, max) {
                ([Some(a), Some(b), Some(c)], [Some(d), Some(e), Some(f)]) if a < d && b < e && c < f => meshes.push(cuboid(id.clone(), [a, b, c], [d, e, f])),
                _ => losses.push(loss("norm.mesh.rounding", format!("geometry {id} has no positive box that can be stated without rounding"))),
            }
        }
        payload(meshes, losses, control)
    }
}
