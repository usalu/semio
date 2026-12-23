//! 🧲️ Faces, edges and vertices of geometry with names that follow their direction and position, and the selection of
//! faces by direction or size.
//!
//! A name reads `<kind>.<direction>.<rank>`: the direction is `+x` … `-z` for a flat face or an axis parallel edge,
//! `oblique` or `curved` otherwise, and the rank orders equals by position along x, then y, then z.

use crate::paths::{read_count, read_path};
use crate::staged::{deferred, each, listed, number, object, text, triple, Ledger, Stages};
use flow::authoring::read_number;
use neural_engine::{Dictionary, EvalError};
use semio_framework_3d_brep_analysis::{CurveKind, SurfaceKind};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, BrepTopology, GeometryHandle, ShapeRoot};
use semio_framework_3d_brep_vector::{Pnt3, Vec3};
use semio_framework_value::DslValue;
use semio_s_spatial_kernel_semio_session::{map_kernel_error, read_geometry, read_xyz};

const AXIAL: f64 = 1.0 - 1e-9;
const FLATNESS: f64 = 1e-4;

fn invalid(message: &str) -> EvalError {
    EvalError::InvalidInput(message.into())
}

/// 🔬️ One face, edge or vertex with what names and selects it.
struct Element {
    handle: GeometryHandle,
    direction: Option<Vec3>,
    curved: bool,
    position: [f64; 3],
    size: f64,
}

fn face_element(kernel: &mut Brep, handle: GeometryHandle) -> Result<Element, EvalError> {
    let rows = kernel.face_table_sync(&handle, FLATNESS).map_err(|error| map_kernel_error(&error))?;
    let row = rows.first().ok_or_else(|| invalid("a face has no properties"))?;
    let curved = row.surface_kind != SurfaceKind::Plane;
    Ok(Element { direction: row.normal.filter(|_| !curved).map(Vec3::from_array), curved, position: row.centroid, size: row.area, handle })
}

fn edge_element(kernel: &mut Brep, handle: GeometryHandle) -> Result<Option<Element>, EvalError> {
    let rows = kernel.edge_table_sync(&handle).map_err(|error| map_kernel_error(&error))?;
    let row = rows.first().ok_or_else(|| invalid("an edge has no properties"))?;
    if row.degenerate {
        return Ok(None);
    }
    let curved = row.curve_kind != CurveKind::Line;
    let (start, end) = (Pnt3::from_array(row.start), Pnt3::from_array(row.end));
    let position = if curved {
        let path = read_path(kernel, &handle)?;
        let piece = &path.pieces[0];
        piece.curve.eval((piece.from + piece.to) * 0.5).to_array()
    } else {
        start.lerp(end, 0.5).to_array()
    };
    let direction = (end - start).normalized().filter(|_| !curved).map(|along| {
        let leading = [along.x, along.y, along.z].into_iter().find(|component| component.abs() > 1e-9).unwrap_or(1.0);
        along * leading.signum()
    });
    Ok(Some(Element { handle, direction, curved, position, size: row.length }))
}

fn vertex_element(kernel: &mut Brep, handle: GeometryHandle) -> Result<Element, EvalError> {
    let shape = kernel.export_shape(&handle).map_err(|error| map_kernel_error(&error))?;
    let ShapeRoot::Vertex(id) = shape.root else { return Err(invalid("expected a vertex")) };
    let position = shape.body.vertices.get(id).ok_or_else(|| invalid("a vertex is missing"))?.position.to_array();
    Ok(Element { handle, direction: None, curved: false, position, size: 0.0 })
}

fn label(kind: &str, element: &Element) -> String {
    if kind == "vertex" {
        return kind.to_string();
    }
    if element.curved {
        return format!("{kind}.curved");
    }
    let Some(direction) = element.direction else { return format!("{kind}.oblique") };
    let signed = kind == "face";
    for (axis, component) in ["x", "y", "z"].into_iter().zip(direction.to_array()) {
        if component.abs() >= AXIAL {
            return match (signed, component > 0.0) {
                (true, true) => format!("{kind}.+{axis}"),
                (true, false) => format!("{kind}.-{axis}"),
                (false, _) => format!("{kind}.{axis}"),
            };
        }
    }
    format!("{kind}.oblique")
}

/// 🪪️ Sorts elements by group and position and names each one.
fn named(kind: &str, elements: Vec<Element>) -> Vec<(String, Element)> {
    let rounded = |position: [f64; 3]| position.map(|value| (value * 1e6).round() as i64);
    let mut grouped: Vec<(String, Element)> = elements.into_iter().map(|element| (label(kind, &element), element)).collect();
    grouped.sort_by(|(first, a), (second, b)| first.cmp(second).then_with(|| rounded(a.position).cmp(&rounded(b.position))));
    let mut rank = 0;
    let mut previous = String::new();
    grouped
        .into_iter()
        .map(|(group, element)| {
            rank = if group == previous { rank + 1 } else { 0 };
            previous = group;
            (format!("{previous}.{rank}"), element)
        })
        .collect()
}

#[derive(Clone, Copy)]
enum Kind {
    Face,
    Edge,
    Vertex,
}

impl Kind {
    fn word(self) -> &'static str {
        match self {
            Kind::Face => "face",
            Kind::Edge => "edge",
            Kind::Vertex => "vertex",
        }
    }
}

/// 🔭️ Measures every element of one kind, one per step, and hands them named to `finish`.
fn survey(
    geometry: GeometryHandle,
    kind: Kind,
    finish: impl FnOnce(Vec<(String, Element)>, &mut Brep, &mut Ledger) -> Result<DslValue, EvalError> + Send + 'static,
) -> Box<dyn Stages> {
    deferred(move |kernel, ledger| {
        let BrepTopology { vertices, edges, faces, shells } = kernel.deconstruct_sync(&geometry).map_err(|error| map_kernel_error(&error))?;
        let [vertices, edges, faces, _] = [vertices, edges, faces, shells].map(|handles| handles.into_iter().map(|handle| ledger.scratch(handle)).collect::<Vec<_>>());
        let handles = match kind {
            Kind::Face => faces,
            Kind::Edge => edges,
            Kind::Vertex => vertices,
        };
        Ok(each(
            handles.len(),
            Vec::new(),
            move |elements: &mut Vec<Element>, index, kernel, _| {
                let handle = handles[index].clone();
                match kind {
                    Kind::Face => elements.push(face_element(kernel, handle)?),
                    Kind::Edge => elements.extend(edge_element(kernel, handle)?),
                    Kind::Vertex => elements.push(vertex_element(kernel, handle)?),
                }
                Ok(())
            },
            move |elements, kernel, ledger| finish(named(kind.word(), elements), kernel, ledger),
        ))
    })
}

/// 🗃️ The published handles, names and count of a selection.
fn selection(key: &'static str, chosen: Vec<(String, Element)>, kernel: &mut Brep, ledger: &mut Ledger, extra: Option<(&'static str, DslValue)>) -> Result<DslValue, EvalError> {
    let count = number(chosen.len() as f64)?;
    let (mut handles, mut names) = (Vec::new(), Vec::new());
    for (name, element) in chosen {
        handles.push(ledger.publish(kernel, element.handle)?);
        names.push(text(name));
    }
    let mut members = vec![(key.to_string(), listed(handles)), ("names".to_string(), listed(names)), ("count".to_string(), count)];
    members.extend(extra.map(|(key, value)| (key.to_string(), value)));
    Ok(DslValue::Object(members))
}

/// ⬜️ All faces of a geometry with their names.
pub fn faces(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let geometry = read_geometry(input, "geometry")?;
    Ok(survey(geometry, Kind::Face, |named, kernel, ledger| selection("faces", named, kernel, ledger, None)))
}

/// 📏️ All edges of a geometry with their names.
pub fn edges(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let geometry = read_geometry(input, "geometry")?;
    Ok(survey(geometry, Kind::Edge, |named, kernel, ledger| selection("edges", named, kernel, ledger, None)))
}

/// 📍️ All vertices of a geometry with their names and positions.
pub fn vertices(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let geometry = read_geometry(input, "geometry")?;
    Ok(survey(geometry, Kind::Vertex, |named, kernel, ledger| {
        let points = named.iter().map(|(_, element)| triple("point", element.position)).collect::<Result<_, _>>()?;
        selection("vertices", named, kernel, ledger, Some(("points", listed(points))))
    }))
}

/// 🧭️ The flat faces whose outward normal points in a direction, within an angle in radians.
pub fn faces_by_direction(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let geometry = read_geometry(input, "geometry")?;
    let direction = Vec3::from_array(read_xyz(input, "direction")?).normalized().ok_or_else(|| invalid("the direction must not be zero"))?;
    let tolerance = read_number(input, "tolerance")?;
    if !(0.0..=std::f64::consts::PI).contains(&tolerance) {
        return Err(invalid("the tolerance must be an angle between 0 and pi"));
    }
    Ok(survey(geometry, Kind::Face, move |named, kernel, ledger| {
        let chosen = named.into_iter().filter(|(_, element)| element.direction.is_some_and(|normal| normal.angle_to(direction) <= tolerance + 1e-9)).collect();
        selection("faces", chosen, kernel, ledger, None)
    }))
}

/// 🐘️ The largest faces by area, largest first.
pub fn largest_faces(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let geometry = read_geometry(input, "geometry")?;
    let count = read_count(input, "count", 1)?;
    Ok(survey(geometry, Kind::Face, move |mut named, kernel, ledger| {
        named.sort_by(|(_, a), (_, b)| b.size.total_cmp(&a.size));
        named.truncate(count);
        let areas = named.iter().map(|(_, element)| number(element.size)).collect::<Result<_, _>>()?;
        selection("faces", named, kernel, ledger, Some(("areas", listed(areas))))
    }))
}
