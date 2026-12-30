//! 🧊️ Objects: every geometry object stands in the scene as its product body (the primitives of its shape tree), its space envelopes as translucent boxes, its ports as small markers and its semantic surfaces as thin sheets; coloured by the utilisation of the checks that name the object.

use super::kit::*;
use super::layout::{drawable, Layout, Pose};
use super::model::part_2::{solid, BoundingBox, GeometryObject, PortDefinition};
use super::scene::*;
use super::words;
use super::SceneInput;

const PORT_HALF: f64 = 0.01;
const SHEET: f64 = 0.002;

fn corners(bounds: &BoundingBox, pose: &Pose) -> Vec<Vec3> {
    vec![pose.at(bounds.min[0], bounds.min[1], bounds.min[2]), pose.at(bounds.max[0], bounds.max[1], bounds.max[2])]
}

fn body(input: &SceneInput, id: &str, object: &GeometryObject, layout: &Layout, pose: &Pose) -> Option<(Spec, Vec<Vec3>)> {
    let found = layout.body(id);
    let mut mesh = MeshBuilder::default();
    for leaf in found {
        mesh.primitive(pose, leaf, layout.roundness());
    }
    if mesh.is_empty() {
        return None;
    }
    let points = mesh.points().to_vec();
    let mut spec = Spec::new(id, format!("geometry.objects.{id}"), mesh.solid(), MaterialRole::Neutral, LAYER_BODY, loc(&format!("Geometry object {id}"), &format!("Geometrieobjekt {id}")));
    spec.binding = binding(input.report, &[id]);
    let parts = [words::primitives(found.len()), words::spaces(object.spaces.len()), words::ports(object.ports.len())];
    spec.detail = loc(&parts.each_ref().map(|part| part.0.as_str()).join(", "), &parts.each_ref().map(|part| part.1.as_str()).join(", "));
    Some((spec, points))
}

fn port(id: &str, port: &PortDefinition, pose: &Pose) -> (Spec, Vec<Vec3>) {
    let [x, y, z] = port.position;
    let mut mesh = MeshBuilder::default();
    mesh.cuboid(pose, [x - PORT_HALF, y - PORT_HALF, z - PORT_HALF], [x + PORT_HALF, y + PORT_HALF, z + PORT_HALF]);
    let points = mesh.points().to_vec();
    let (en, de) = words::both(words::medium(&port.medium), &port.medium);
    let name = loc(&format!("Port {} ({en})", port.id), &format!("Anschluss {} ({de})", port.id));
    (Spec::new(format!("{id}:{PORT_TAG}{}", port.id), format!("geometry.objects.{id}.ports[id={}]", port.id), mesh.solid(), MaterialRole::Steel, LAYER_PORTS, name), points)
}

/// 🎬️ Every geometry object of the document as scene entities; what lies outside the range of our model is left out and named by the scene description.
pub(crate) fn project(input: &SceneInput, layout: &Layout, out: &mut Out) {
    for (id, object) in input.document.geometry.objects.iter() {
        let Some(pose) = layout.pose(id).filter(|_| out.wants(id)) else { continue };
        if let Some((spec, points)) = body(input, id, object, layout, pose) {
            out.push(spec, &points);
        }
        for space in object.spaces.iter().filter(|space| drawable(&space.bounds)) {
            let mut mesh = MeshBuilder::default();
            mesh.cuboid(pose, space.bounds.min, space.bounds.max);
            let (en, de) = words::space(space.kind);
            let mut spec = Spec::new(format!("{id}:{SPACE_TAG}{}", space.id), format!("geometry.objects.{id}.spaces[id={}]", space.id), mesh.solid(), MaterialRole::Support, LAYER_SPACES, loc(&format!("{en} {} of {id}", space.id), &format!("{de} {} von {id}", space.id)));
            spec.opacity = 0.25;
            spec.binding = binding(input.report, &[id.as_str()]);
            out.push(spec, &corners(&space.bounds, pose));
        }
        for p in object.ports.iter().filter(|port| solid::within_model(&port.position)) {
            let (spec, points) = port(id, p, pose);
            out.push(spec, &points);
        }
        for surface in object.surfaces.iter().filter(|surface| drawable(&surface.bounds)) {
            let mut mesh = MeshBuilder::default();
            let b = &surface.bounds;
            mesh.cuboid(pose, [b.min[0], b.min[1], b.min[2]], [b.max[0].max(b.min[0] + SHEET), b.max[1].max(b.min[1] + SHEET), b.max[2].max(b.min[2] + SHEET)]);
            let mut spec = Spec::new(format!("{id}:{SURFACE_TAG}{}", surface.id), format!("geometry.objects.{id}.surfaces[id={}]", surface.id), mesh.solid(), MaterialRole::Glass, LAYER_SURFACES, loc(&format!("Surface {} ({})", surface.id, surface.purpose), &format!("Fläche {} ({})", surface.id, surface.purpose)));
            spec.opacity = 0.6;
            spec.binding = binding(input.report, &[id.as_str()]);
            out.push(spec, &corners(&surface.bounds, pose));
        }
    }
}
