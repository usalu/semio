//! 📏️ Measures and anchors of the commit runner: the distance between two vertices, the area of a face, the volume of a solid, and the anchor
//! marker a pick on a host leaves. A measure changes nothing in the document — it answers a [`Measurement`].
//! @see [`super::commit_session`]

use super::results::CreatedObject;
use super::scene::{add, norm, operand_kind, rotate, sub, CommitScene, OperandKind, Point};
use super::{parse_vec3, CommitOutcome, Request};
use semio_framework_3d_brep_engine::{Brep, BrepKernel};
use semio_s_artifact_cad_cad_model::geometry::{CadObject, CadPrimitiveSlot};

/// 📏️ What a measure answers; shown in the engagement HUD, never persisted.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Measurement {
    pub quantity: Quantity,
    pub value: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Quantity {
    Distance,
    Area,
    Volume,
}

impl Quantity {
    pub fn key(self) -> &'static str {
        match self {
            Self::Distance => "distance",
            Self::Area => "area",
            Self::Volume => "volume",
        }
    }
}

/// 📍️ A vertex id: `<object>#<n>` is the n-th polyline point of a curve or the n-th corner of an object's extent box
/// (bit 0 = x, bit 1 = y, bit 2 = z); a bare object id is the curve's first point or the object's origin.
pub fn vertex_position(scene: &CommitScene, id: &str) -> Option<Point> {
    let (object_id, index) = match id.split_once('#') {
        Some((object_id, index)) => (object_id, Some(index.parse::<usize>().ok()?)),
        None => (id, None),
    };
    let object = scene.object(object_id)?;
    if operand_kind(object) == OperandKind::Curve {
        let wire = scene.wire_of(object_id)?;
        return wire.points.get(index.unwrap_or(0)).copied();
    }
    let Some(mask) = index else { return Some(object.origin) };
    if mask > 7 {
        return None;
    }
    let extent = object.extent?;
    let local = [if mask & 1 == 0 { 0.0 } else { extent[0] }, if mask & 2 == 0 { 0.0 } else { extent[1] }, if mask & 4 == 0 { 0.0 } else { extent[2] }];
    Some(add(object.origin, rotate(object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]), local)))
}

/// 📏️ The straight distance between the two picked vertices.
pub fn vertex_distance(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, String> {
    let position = |key: &str| request.params.get(key).and_then(|value| value.as_str()).and_then(|id| vertex_position(request.scene, id)).ok_or_else(|| format!("vertex {key} is not in the document"));
    let (a, b) = (position("a")?, position("b")?);
    Ok(CommitOutcome::Measured(Measurement { quantity: Quantity::Distance, value: norm(sub(a, b)) }))
}

fn triangle_area(positions: &[f32], indices: &[u32]) -> f64 {
    let vertex = |index: u32| {
        let at = index as usize * 3;
        [f64::from(positions[at]), f64::from(positions[at + 1]), f64::from(positions[at + 2])]
    };
    indices.chunks_exact(3).map(|triangle| norm(super::scene::cross(sub(vertex(triangle[1]), vertex(triangle[0])), sub(vertex(triangle[2]), vertex(triangle[0])))) * 0.5).sum()
}

/// 🟨️ The area of the picked face: a plane's rectangle, a sheet's tessellated surface or a solid's boundary.
pub fn face_area(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, String> {
    let id = request.params.get("faceId").and_then(|value| value.as_str()).ok_or("select a face")?;
    let scene = request.scene;
    let object = scene.object(id).ok_or_else(|| format!("{id} is not in the document"))?;
    let value = if let Some([a, b, _, d]) = scene.plane_corners(id) {
        norm(super::scene::cross(sub(b, a), sub(d, a)))
    } else if let Some(mesh) = object.solid_handle.as_ref().and_then(|handle| scene.geometry.as_ref()?.owned_meshes.get(handle)?.0.as_deref()) {
        triangle_area(&mesh.positions, &mesh.indices)
    } else {
        let solid = scene.solids(kernel, id).into_iter().next().ok_or_else(|| format!("{id} has no surface"))?;
        kernel.area(&solid).map_err(|error| error.to_string())?
    };
    Ok(CommitOutcome::Measured(Measurement { quantity: Quantity::Area, value }))
}

/// 🧴️ The volume of the picked solid object: the kernel solids of the object, fused when it holds several.
pub fn solid_volume(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, String> {
    let id = request.params.get("solidId").and_then(|value| value.as_str()).ok_or("select a solid")?;
    let solid = request.scene.solid_operands(kernel, &[id.to_string()])?.into_iter().next().ok_or_else(|| format!("{id} has no kernel solid"))?;
    let value = kernel.volume(&solid).map_err(|error| error.to_string())?;
    Ok(CommitOutcome::Measured(Measurement { quantity: Quantity::Volume, value }))
}

/// ⚓️ The anchor marker for a pick on a host: a small sphere at the hit point that names its host in a `host.<kind>` slot.
pub fn create_anchor(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, String> {
    let host_kind = request.params.get("hostKind").and_then(|value| value.as_str()).ok_or("pick a host")?;
    let host_id = request.params.get("hostId").and_then(|value| value.as_str()).ok_or("pick a host")?;
    let hit = request.params.get("hitPoint").and_then(parse_vec3).ok_or("pick a point on the host")?;
    if request.scene.object(host_id).is_none() {
        return Err(format!("host {host_id} is not in the document"));
    }
    let object = CadObject {
        id: (request.next_id)("object"),
        label: request.name.clone(),
        typology: ANCHOR_TYPOLOGY.into(),
        visible: true,
        locked: false,
        origin: hit,
        orientation: Some([0.0, 0.0, 0.0, 1.0]),
        scale: None,
        mesh_url: None,
        extent: Some([ANCHOR_SIZE; 3]),
        solid_handle: None,
        primitives: vec![CadPrimitiveSlot { slot: format!("host.{host_kind}"), primitive_id: host_id.into(), kind: "host".into() }],
    };
    Ok(CommitOutcome::Replace(super::results::Replacement::new(vec![CreatedObject { object, geometry: None }], Vec::new())))
}

/// ⚓️ The typology of an anchor marker.
pub const ANCHOR_TYPOLOGY: &str = "spatial.shape.entity.anchor";

/// ⚓️ Diameter of the anchor marker, metres.
pub const ANCHOR_SIZE: f64 = 0.1;
