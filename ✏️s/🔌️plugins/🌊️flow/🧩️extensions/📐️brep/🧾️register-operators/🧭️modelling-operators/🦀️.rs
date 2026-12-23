//! 🧭️ Modelling operators: planes and frames, primitives on planes, curve division and editing, sections and grids,
//! named topology, face selection, list unions and arrays along curves. See [`super`].

use super::*;
use crate::staged::{Plan, Staged};
use crate::{holes, paths, planes, selection, slicing};

const GEOMETRY: &str = "geometry";
const NUMBER: &str = "number";
const POINT: &str = "point";
const VECTOR: &str = "vector";
const TEXT: &str = "text";
const PLANE: &str = "plane";

fn output(name: &str, value_type: &str) -> ChannelSpec {
    ChannelSpec::named("", "", name, "").with_value_types(&[value_type])
}

fn outputs(name: &str, item_type: &str) -> ChannelSpec {
    ChannelSpec::list_output(name, vec![]).with_item_types(&[item_type])
}

fn geometry(name: &str, id: &str) -> ChannelSpec {
    geometry_channel(name, id)
}

fn number(name: &str, id: &str, default: f64) -> ChannelSpec {
    number_channel(name, id, default)
}

fn point(name: &str, id: &str, default: [f64; 3]) -> ChannelSpec {
    point_channel(name, id).with_default(Value::Dictionary(point_dictionary(default)))
}

fn vector(name: &str, id: &str, default: [f64; 3]) -> ChannelSpec {
    vector_channel(name, id, default)
}

/// 🗺️ A plane input that defaults to the world XY plane.
fn plane(name: &str, id: &str) -> ChannelSpec {
    let world = Dictionary::with_schema("plane")
        .insert("origin", Value::Dictionary(point_dictionary([0.0; 3])))
        .insert("xAxis", Value::Dictionary(vector_dictionary([1.0, 0.0, 0.0])))
        .insert("yAxis", Value::Dictionary(vector_dictionary([0.0, 1.0, 0.0])))
        .insert("normal", Value::Dictionary(vector_dictionary([0.0, 0.0, 1.0])));
    ChannelSpec::requires(name, &[id]).with_value_types(&[PLANE]).with_default(Value::Dictionary(world))
}

fn geometries(name: &str, id: &str) -> ChannelSpec {
    list_channel(name, id).with_item_types(&[GEOMETRY])
}

fn add(registry: &mut Registry, session: &Session, id: &str, inputs: Vec<ChannelSpec>, results: Vec<ChannelSpec>, group: &str, plan: Plan, produces: &str) {
    register_typed(registry, operator_info(id, inputs, results, &[group]), Box::new(Staged::new(session, plan)), &[produces]);
}

/// 🗺️ Registers the plane and frame operators.
fn register_planes(registry: &mut Registry, session: &Session) {
    let id = "brep.plane.construct";
    add(registry, session, id, vec![point("origin", id, [0.0; 3]), vector("normal", id, [0.0, 0.0, 1.0]), vector("xAxis", id, [0.0; 3])], vec![output("plane", PLANE)], "Planes", planes::construct, PLANE);
    let id = "brep.plane.fromPoints";
    add(registry, session, id, vec![point("a", id, [0.0; 3]), point("b", id, [1.0, 0.0, 0.0]), point("c", id, [0.0, 1.0, 0.0])], vec![output("plane", PLANE)], "Planes", planes::from_points, PLANE);
    let id = "brep.plane.offset";
    add(registry, session, id, vec![plane("plane", id), number("distance", id, 1.0)], vec![output("plane", PLANE)], "Planes", planes::offset, PLANE);
    let id = "brep.plane.rotate";
    add(registry, session, id, vec![plane("plane", id), vector("axis", id, [1.0, 0.0, 0.0]), number("angle", id, std::f64::consts::FRAC_PI_2)], vec![output("plane", PLANE)], "Planes", planes::rotate, PLANE);
    let id = "brep.plane.deconstruct";
    add(registry, session, id, vec![plane("plane", id)], vec![output("origin", POINT), output("xAxis", VECTOR), output("yAxis", VECTOR), output("normal", VECTOR)], "Planes", planes::deconstruct, VECTOR);
    let id = "brep.plane.fromFace";
    add(registry, session, id, vec![geometry("face", id)], vec![output("plane", PLANE)], "Planes", planes::from_face, PLANE);
}

/// 🧱️ Registers the primitives placed on planes and the alignment between planes.
fn register_placements(registry: &mut Registry, session: &Session) {
    let id = "brep.prim3d.boxOnPlane";
    add(registry, session, id, vec![plane("plane", id), number("width", id, 1.0), number("depth", id, 1.0), number("height", id, 1.0)], vec![output("solid", GEOMETRY)], "Primitives", planes::box_on_plane, GEOMETRY);
    let id = "brep.prim3d.cylinderOnPlane";
    add(registry, session, id, vec![plane("plane", id), number("radius", id, 1.0), number("height", id, 1.0)], vec![output("solid", GEOMETRY)], "Primitives", planes::cylinder_on_plane, GEOMETRY);
    let id = "brep.prim3d.sphereOnPlane";
    add(registry, session, id, vec![plane("plane", id), number("radius", id, 1.0)], vec![output("solid", GEOMETRY)], "Primitives", planes::sphere_on_plane, GEOMETRY);
    let id = "brep.prim3d.coneOnPlane";
    add(registry, session, id, vec![plane("plane", id), number("radius", id, 1.0), number("height", id, 1.0)], vec![output("solid", GEOMETRY)], "Primitives", planes::cone_on_plane, GEOMETRY);
    let id = "brep.prim3d.torusOnPlane";
    add(registry, session, id, vec![plane("plane", id), number("major", id, 2.0), number("minor", id, 0.5)], vec![output("solid", GEOMETRY)], "Primitives", planes::torus_on_plane, GEOMETRY);
    let id = "brep.xform.orient";
    add(registry, session, id, vec![geometry("geometry", id), plane("from", id), plane("to", id)], vec![output("result", GEOMETRY)], "Transforms", planes::orient, GEOMETRY);
    let id = "brep.xform.curveArray";
    add(registry, session, id, vec![geometry("geometry", id), geometry("curve", id), number("count", id, 5.0), ChannelSpec::boolean_default("align", true, &[id])], vec![outputs("copies", GEOMETRY)], "Transforms", slicing::curve_array, "list");
}

/// ➰️ Registers the curve division, editing and projection operators.
fn register_curve_tools(registry: &mut Registry, session: &Session) {
    let id = "brep.curve.divide";
    add(registry, session, id, vec![geometry("curve", id), number("count", id, 10.0)], vec![outputs("points", POINT), outputs("tangents", VECTOR), outputs("parameters", NUMBER)], "Curves", paths::divide, "list");
    let id = "brep.curve.frames";
    add(registry, session, id, vec![geometry("curve", id), number("count", id, 10.0)], vec![outputs("planes", PLANE)], "Curves", paths::frames, "list");
    let id = "brep.curve.offset";
    add(registry, session, id, vec![geometry("curve", id), number("distance", id, 0.1), vector("normal", id, [0.0; 3])], vec![output("result", GEOMETRY)], "Curves", paths::offset, GEOMETRY);
    let id = "brep.curve.trim";
    add(registry, session, id, vec![geometry("curve", id), number("start", id, 0.0), number("end", id, 0.5)], vec![output("result", GEOMETRY)], "Curves", paths::trim, GEOMETRY);
    let id = "brep.curve.split";
    let halfway = Value::Dictionary(Dictionary::with_schema("list").insert("0", Value::Dictionary(number_dictionary(0.5))));
    add(registry, session, id, vec![geometry("curve", id), list_channel("at", id).with_item_types(&[NUMBER]).with_default(halfway)], vec![outputs("curves", GEOMETRY)], "Curves", paths::split, "list");
    let id = "brep.curve.extend";
    add(registry, session, id, vec![geometry("curve", id), number("start", id, 0.0), number("end", id, 1.0), ChannelSpec::boolean_default("smooth", false, &[id])], vec![output("result", GEOMETRY)], "Curves", paths::extend, GEOMETRY);
    let id = "brep.curve.join";
    add(registry, session, id, vec![geometries("curves", id)], vec![output("wire", GEOMETRY)], "Curves", paths::join, GEOMETRY);
    let id = "brep.curve.project";
    add(registry, session, id, vec![geometry("curve", id), geometry("surface", id)], vec![output("result", GEOMETRY)], "Curves", paths::project, GEOMETRY);
}

/// 🍰️ Registers the section, contour, grid and union operators.
fn register_slicing(registry: &mut Registry, session: &Session) {
    let id = "brep.intersect.sectionCurves";
    add(registry, session, id, vec![geometry("solid", id), plane("plane", id)], vec![outputs("curves", GEOMETRY), output("area", NUMBER)], "Intersections", slicing::section_curves, "list");
    let id = "brep.intersect.contours";
    let level = Value::Dictionary(Dictionary::with_schema("list").insert("0", Value::Dictionary(number_dictionary(0.5))));
    add(
        registry,
        session,
        id,
        vec![geometry("solid", id), list_channel("heights", id).with_item_types(&[NUMBER]).with_default(level), vector("direction", id, [0.0, 0.0, 1.0])],
        vec![outputs("curves", GEOMETRY), outputs("levels", NUMBER), outputs("cutHeights", NUMBER), outputs("areas", NUMBER)],
        "Intersections",
        slicing::contours,
        "list",
    );
    let id = "brep.surf.grid";
    add(registry, session, id, vec![geometry("surface", id), number("countU", id, 5.0), number("countV", id, 5.0), number("size", id, 1.0)], vec![outputs("points", POINT), outputs("normals", VECTOR)], "Surfaces", slicing::surface_grid, "list");
    let id = "brep.bool.unionAll";
    add(registry, session, id, vec![geometries("solids", id)], vec![output("solid", GEOMETRY)], "Booleans", slicing::union_all, GEOMETRY);
}

/// 🧲️ Registers the named topology and face selection operators.
fn register_selection(registry: &mut Registry, session: &Session) {
    let count = || output("count", NUMBER);
    let id = "brep.topology.faces";
    add(registry, session, id, vec![geometry("geometry", id)], vec![outputs("faces", GEOMETRY), outputs("names", TEXT), count()], "Topology", selection::faces, "list");
    let id = "brep.topology.edges";
    add(registry, session, id, vec![geometry("geometry", id)], vec![outputs("edges", GEOMETRY), outputs("names", TEXT), count()], "Topology", selection::edges, "list");
    let id = "brep.topology.vertices";
    add(registry, session, id, vec![geometry("geometry", id)], vec![outputs("vertices", GEOMETRY), outputs("names", TEXT), count(), outputs("points", POINT)], "Topology", selection::vertices, "list");
    let id = "brep.select.facesByDirection";
    add(registry, session, id, vec![geometry("geometry", id), vector("direction", id, [0.0, 0.0, 1.0]), number("tolerance", id, 0.01)], vec![outputs("faces", GEOMETRY), outputs("names", TEXT), count()], "Selection", selection::faces_by_direction, "list");
    let id = "brep.select.largestFace";
    add(registry, session, id, vec![geometry("geometry", id), number("count", id, 1.0)], vec![outputs("faces", GEOMETRY), outputs("names", TEXT), count(), outputs("areas", NUMBER)], "Selection", selection::largest_faces, "list");
}

/// 🕳️ Registers the hole operators.
fn register_holes(registry: &mut Registry, session: &Session) {
    let inputs = |id: &str, head: Vec<ChannelSpec>| {
        let mut inputs = vec![geometry("geometry", id), geometry("face", id), list_channel("points", id).with_item_types(&[POINT]).with_default(Value::Dictionary(Dictionary::with_schema("list"))), vector("direction", id, [0.0; 3]), number("diameter", id, 0.25), number("depth", id, 0.0), number("tipAngle", id, 0.0)];
        inputs.extend(head);
        inputs
    };
    let id = "brep.solid.hole";
    add(registry, session, id, inputs(id, Vec::new()), vec![output("solid", GEOMETRY)], "Features", holes::simple, GEOMETRY);
    let id = "brep.solid.counterbore";
    add(registry, session, id, inputs(id, vec![number("headDiameter", id, 0.5), number("headDepth", id, 0.1)]), vec![output("solid", GEOMETRY)], "Features", holes::counterbore, GEOMETRY);
    let id = "brep.solid.countersink";
    add(registry, session, id, inputs(id, vec![number("headDiameter", id, 0.5), number("headAngle", id, std::f64::consts::FRAC_PI_2)]), vec![output("solid", GEOMETRY)], "Features", holes::countersink, GEOMETRY);
}

/// 🧭️ Registers every modelling operator.
pub(super) fn register_modelling(registry: &mut Registry, session: &Session) {
    register_planes(registry, session);
    register_placements(registry, session);
    register_curve_tools(registry, session);
    register_slicing(registry, session);
    register_selection(registry, session);
    register_holes(registry, session);
}
