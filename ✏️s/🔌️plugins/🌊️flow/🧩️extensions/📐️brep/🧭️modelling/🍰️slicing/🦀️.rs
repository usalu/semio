//! 🍰️ Plane sections as closed curves, contours at a list of heights, point grids on surfaces, the union of a list of
//! solids and copies carried along a curve.

use crate::paths::{create_path, frames_along, read_count, read_path, surface_handle, Path, Piece, COUNT_LIMIT};
use crate::planes::{align, read_frame};
use crate::staged::{deferred, each, listed, number, object, triple, Ledger, Stages};
use flow::authoring::{read_boolean, read_items, read_number};
use neural_engine::{Dictionary, EvalError};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle, ShapeRoot};
use semio_framework_3d_brep_surface::Surface;
use semio_framework_3d_brep_vector::{Pnt3, Vec3};
use semio_framework_value::DslValue;
use semio_s_spatial_kernel_semio_session::{map_kernel_error, read_geometry, read_geometry_list, read_xyz};

fn invalid(message: impl Into<String>) -> EvalError {
    EvalError::InvalidInput(message.into())
}

/// ➰️ Publishes every boundary loop of the faces of one section and answers their enclosed area.
fn outlines(kernel: &mut Brep, ledger: &mut Ledger, faces: Vec<GeometryHandle>) -> Result<(Vec<DslValue>, f64), EvalError> {
    let (mut curves, mut area) = (Vec::new(), 0.0);
    for face in faces {
        let face = ledger.scratch(face);
        area += kernel.area(&face).map_err(|error| map_kernel_error(&error))?;
        let shape = kernel.export_shape(&face).map_err(|error| map_kernel_error(&error))?;
        let ShapeRoot::Face(id) = shape.root else { return Err(invalid("a section did not produce a face")) };
        let body = &shape.body;
        for ring in body.face_loops(id) {
            let mut pieces = Vec::new();
            for coedge in body.loop_coedges(ring) {
                let broken = || invalid("the section outline is incomplete");
                let coedge = body.coedges.get(coedge).ok_or_else(broken)?;
                let edge = body.edges.get(coedge.edge).ok_or_else(broken)?;
                let curve = body.curves3.get(edge.curve).ok_or_else(broken)?.clone();
                let (from, to) = if coedge.forward { edge.range } else { (edge.range.1, edge.range.0) };
                pieces.push(Piece { curve, from, to });
            }
            let handle = create_path(kernel, &Path { pieces, closed: true })?;
            curves.push(ledger.publish(kernel, handle)?);
        }
    }
    Ok((curves, area))
}

/// 🔪️ The closed curves in which a plane cuts a solid, with the enclosed area.
pub fn section_curves(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let solid = read_geometry(input, "solid")?;
    let plane = read_frame(input, "plane")?;
    Ok(crate::staged::once(move |kernel, ledger| {
        let faces = kernel.section(&solid, plane.origin.to_array(), plane.z.to_array()).map_err(|error| map_kernel_error(&error))?;
        if faces.is_empty() {
            return Err(invalid("the plane does not cut the solid"));
        }
        let (curves, area) = outlines(kernel, ledger, faces)?;
        Ok(object([("curves", listed(curves)), ("area", number(area)?)]))
    }))
}

struct Contours {
    curves: Vec<DslValue>,
    levels: Vec<DslValue>,
    heights: Vec<DslValue>,
    areas: Vec<DslValue>,
}

/// 🗻️ The closed curves in which level planes at several heights along a direction cut a solid.
///
/// Heights that miss the solid contribute nothing. `levels` names the height of every curve.
pub fn contours(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let solid = read_geometry(input, "solid")?;
    let direction = Vec3::from_array(read_xyz(input, "direction")?).normalized().ok_or_else(|| invalid("the direction must not be zero"))?;
    let heights = read_items(input, "heights")?
        .into_iter()
        .map(|value| flow::authoring::atom_of(value).and_then(|atom| atom.as_f64()).filter(|height| height.is_finite()).ok_or_else(|| invalid("every height must be a number")))
        .collect::<Result<Vec<_>, _>>()?;
    if heights.is_empty() {
        return Err(invalid("at least one height is needed"));
    }
    if heights.len() > COUNT_LIMIT as usize {
        return Err(invalid(format!("at most {COUNT_LIMIT} heights are possible")));
    }
    let state = Contours { curves: Vec::new(), levels: Vec::new(), heights: Vec::new(), areas: Vec::new() };
    Ok(each(
        heights.len(),
        state,
        move |state, index, kernel, ledger| {
            let height = heights[index];
            let faces = kernel.section(&solid, (direction * height).to_array(), direction.to_array()).map_err(|error| map_kernel_error(&error))?;
            let (curves, area) = outlines(kernel, ledger, faces)?;
            if !curves.is_empty() {
                for curve in curves {
                    state.curves.push(curve);
                    state.levels.push(number(height)?);
                }
                state.heights.push(number(height)?);
                state.areas.push(number(area)?);
            }
            Ok(())
        },
        |state, _, _| {
            if state.curves.is_empty() {
                return Err(invalid("no height cuts the solid"));
            }
            Ok(object([("curves", listed(state.curves)), ("levels", listed(state.levels)), ("cutHeights", listed(state.heights)), ("areas", listed(state.areas))]))
        },
    ))
}

/// ➡️ The surface normal, taken just inside the grid where the surface has none, as at the pole of a sphere.
fn normal_at(surface: &Surface, bounds: [(f64, f64); 2], u: f64, v: f64) -> Result<Vec3, EvalError> {
    let inward = |value: f64, (low, high): (f64, f64)| value + ((low + high) / 2.0 - value) * 1e-6;
    surface.normal(u, v).or_else(|| surface.normal(inward(u, bounds[0]), inward(v, bounds[1]))).ok_or_else(|| invalid("the surface has a point without a normal"))
}

struct Grid {
    points: Vec<DslValue>,
    normals: Vec<DslValue>,
}

/// 🌐️ Points and normals on an even parameter grid of a surface or face, without the points outside the face.
///
/// `size` gives the extent of a parameter direction that the surface does not bound and the face does not limit.
pub fn surface_grid(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let target = read_geometry(input, "surface")?;
    let (columns, rows) = (read_count(input, "countU", 2)?, read_count(input, "countV", 2)?);
    let size = read_number(input, "size")?;
    if columns * rows > COUNT_LIMIT as usize {
        return Err(invalid("the grid has too many points"));
    }
    if size <= 0.0 {
        return Err(invalid("the size must be positive"));
    }
    Ok(deferred(move |kernel, ledger| {
        let shape = kernel.export_shape(&target).map_err(|error| map_kernel_error(&error))?;
        let missing = || invalid("the input must be a surface or a face");
        let (surface, face) = match &shape.root {
            ShapeRoot::Surface { surface, .. } => (surface.clone(), None),
            ShapeRoot::Face(id) => {
                let face = shape.body.faces.get(*id).ok_or_else(missing)?;
                (shape.body.surfaces.get(face.surface).ok_or_else(missing)?.clone(), Some((*id, face.flipped)))
            }
            _ => return Err(missing()),
        };
        let mut bounds = [surface.domain().0, surface.domain().1];
        if bounds.iter().any(|(low, high)| !low.is_finite() || !high.is_finite()) {
            let mut limits = [(f64::INFINITY, f64::NEG_INFINITY); 2];
            if let Some((id, _)) = face {
                let handle = surface_handle(kernel, ledger, &target)?;
                for ring in shape.body.face_loops(id) {
                    for coedge in shape.body.loop_coedges(ring) {
                        let Some(edge) = shape.body.coedges.get(coedge).and_then(|coedge| shape.body.edges.get(coedge.edge)) else { continue };
                        let curve = shape.body.curves3.get(edge.curve).ok_or_else(missing)?;
                        for step in 0..=16 {
                            let point = curve.eval(edge.range.0 + (edge.range.1 - edge.range.0) * f64::from(step) / 16.0);
                            let (u, v, _, _) = kernel.surface_closest_uv(&handle, point.to_array()).map_err(|error| map_kernel_error(&error))?;
                            limits = [(limits[0].0.min(u), limits[0].1.max(u)), (limits[1].0.min(v), limits[1].1.max(v))];
                        }
                    }
                }
            }
            for (bound, limit) in bounds.iter_mut().zip(limits) {
                if !bound.0.is_finite() || !bound.1.is_finite() {
                    *bound = if limit.0 < limit.1 { limit } else { (-size / 2.0, size / 2.0) };
                }
            }
        }
        let flipped = face.is_some_and(|(_, flipped)| flipped);
        let trimmed = face.map(|_| target.clone());
        let at = |(low, high): (f64, f64), index: usize, count: usize| low + (high - low) * index as f64 / (count - 1) as f64;
        Ok(each(
            columns * rows,
            Grid { points: Vec::new(), normals: Vec::new() },
            move |grid, index, kernel, _| {
                let (u, v) = (at(bounds[0], index % columns, columns), at(bounds[1], index / columns, rows));
                let point: Pnt3 = surface.eval(u, v);
                if let Some(face) = &trimmed {
                    let near = kernel.point_distance_sync(face, point.to_array()).map_err(|error| map_kernel_error(&error))?;
                    if near.distance > 1e-6 {
                        return Ok(());
                    }
                }
                let normal = normal_at(&surface, bounds, u, v)?;
                grid.points.push(triple("point", point.to_array())?);
                grid.normals.push(triple("vector", (if flipped { -normal } else { normal }).to_array())?);
                Ok(())
            },
            |grid, _, _| Ok(object([("points", listed(grid.points)), ("normals", listed(grid.normals))])),
        ))
    }))
}

/// 🤝️ The union of all solids of a list, one fusion per step.
pub fn union_all(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let solids = read_geometry_list(input, "solids")?;
    if solids.is_empty() {
        return Err(invalid("at least one solid is needed"));
    }
    let count = solids.len() - 1;
    let first = solids[0].clone();
    Ok(each(
        count,
        None,
        move |union: &mut Option<GeometryHandle>, index, kernel, ledger| {
            let left = union.clone().unwrap_or_else(|| solids[0].clone());
            let fused = kernel.fuse(&left, &solids[index + 1]).map_err(|error| map_kernel_error(&error))?;
            *union = Some(ledger.scratch(fused));
            Ok(())
        },
        move |union, kernel, ledger| {
            let union = match union {
                Some(union) => union,
                None => kernel.copy_shape(&first).map_err(|error| map_kernel_error(&error))?,
            };
            Ok(object([("solid", ledger.publish(kernel, union)?)]))
        },
    ))
}

/// 🚃️ Copies of a geometry placed at equal distances along a curve, turned with the curve when `align` is set.
pub fn curve_array(input: &Dictionary) -> Result<Box<dyn Stages>, EvalError> {
    let geometry = read_geometry(input, "geometry")?;
    let curve = read_geometry(input, "curve")?;
    let count = read_count(input, "count", 1)?;
    let turn = read_boolean(input, "align")?;
    Ok(deferred(move |kernel, _| {
        let frames = frames_along(read_path(kernel, &curve)?, count)?;
        Ok(each(
            frames.len(),
            Vec::new(),
            move |copies: &mut Vec<DslValue>, index, kernel, ledger| {
                let (first, mut here) = (frames[0], frames[index]);
                if !turn {
                    (here.x, here.y, here.z) = (first.x, first.y, first.z);
                }
                let copy = align(kernel, ledger, &geometry, &first, &here)?;
                copies.push(ledger.publish(kernel, copy)?);
                Ok(())
            },
            |copies, _, _| Ok(object([("copies", listed(copies))])),
        ))
    }))
}
