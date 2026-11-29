//! 🌀️ Surface and solid construction from curves of the commit runner: lofts, one- and two-rail sweeps, network
//! patches, curve and wire extrusion, and surface offsets — computed by the framework brep kernel from the polylines
//! the document persists, and persisted as exact topology.
//! @see [`super::commit_session`]

use super::results::{derived_results, Replacement};
use super::scene::{scale, unit, CommitScene, Point, Wire};
use super::{context_ids, parse_vec3, CommitOutcome, Request};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, GeometryHandle};

fn single_wire(scene: &CommitScene, ids: &[String], role: &str) -> Result<Wire, String> {
    scene.wires(ids).into_iter().next().ok_or_else(|| format!("select a curve as {role}"))
}

/// 〰️ The curve as a kernel wire; a closed polyline repeats its first point exactly, as the kernel closes wires.
fn wire_handle(kernel: &mut Brep, wire: &Wire) -> Result<GeometryHandle, String> {
    let mut points = wire.points.clone();
    if wire.closed() {
        let first = points[0];
        if let Some(last) = points.last_mut() {
            *last = first;
        }
    }
    kernel.polyline_wire(&points).map_err(|error| error.to_string())
}

/// 🟦️ The planar face a closed polyline bounds.
fn face_handle(kernel: &mut Brep, wire: &Wire) -> Result<GeometryHandle, String> {
    if !wire.closed() {
        return Err("a face needs a closed curve".into());
    }
    kernel.planar_face_from_points(&wire.points[..wire.points.len() - 1]).map_err(|error| error.to_string())
}

fn created(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>, shape: GeometryHandle, consumed: Vec<String>) -> Result<CommitOutcome, String> {
    let results = derived_results(kernel, &[shape], request.typology, request.name, request.next_id)?;
    Ok(CommitOutcome::Replace(Replacement::new(results, consumed)))
}

/// 🎢️ Lofts through the selected curves in selection order; the curves stay.
pub fn loft(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, String> {
    let wires = request.scene.wires(&context_ids(request.context, "curves"));
    if wires.len() < 2 {
        return Err("a loft needs at least two curves".into());
    }
    let profiles = wires.iter().map(|wire| if wire.closed() { face_handle(kernel, wire) } else { wire_handle(kernel, wire) }).collect::<Result<Vec<_>, _>>()?;
    let shape = kernel.loft(&profiles, false).map_err(|error| error.to_string())?;
    created(kernel, request, shape, Vec::new())
}

/// 🌀️ Sweeps the first cross section along the rail.
pub fn sweep1(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, String> {
    let rail = single_wire(request.scene, &context_ids(request.context, "rail"), "the rail")?;
    let section = single_wire(request.scene, &context_ids(request.context, "sections"), "the cross section")?;
    let path = wire_handle(kernel, &rail)?;
    let profile = if section.closed() { face_handle(kernel, &section)? } else { wire_handle(kernel, &section)? };
    let shape = kernel.sweep(&profile, &path).map_err(|error| error.to_string())?;
    created(kernel, request, shape, Vec::new())
}

/// 🌪️ Sweeps the first cross section along the first rail, steered by the second rail.
pub fn sweep2(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, String> {
    let first = single_wire(request.scene, &context_ids(request.context, "railA"), "the first rail")?;
    let second = single_wire(request.scene, &context_ids(request.context, "railB"), "the second rail")?;
    let section = single_wire(request.scene, &context_ids(request.context, "sections"), "the cross section")?;
    let (path, guide) = (wire_handle(kernel, &first)?, wire_handle(kernel, &second)?);
    let profile = if section.closed() { face_handle(kernel, &section)? } else { wire_handle(kernel, &section)? };
    let shape = kernel.pipe(&profile, &path, Some(&guide)).map_err(|error| error.to_string())?;
    created(kernel, request, shape, Vec::new())
}

/// 🕸️ A Coons patch over four boundary curves.
pub fn network(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, String> {
    let wires = request.scene.wires(&context_ids(request.context, "curves"));
    if wires.len() != 4 {
        return Err(format!("a network surface needs four boundary curves, got {}", wires.len()));
    }
    let mut remaining: Vec<Vec<Point>> = wires.into_iter().map(|wire| wire.points).collect();
    let mut ring = vec![remaining.remove(0)];
    while !remaining.is_empty() {
        let end = ring[ring.len() - 1][ring[ring.len() - 1].len() - 1];
        let next = remaining.iter().position(|points| super::distance(points[0], end) <= 1e-6 || super::distance(points[points.len() - 1], end) <= 1e-6).ok_or("the four curves do not form a closed loop")?;
        let mut points = remaining.remove(next);
        if super::distance(points[0], end) > 1e-6 {
            points.reverse();
        }
        ring.push(points);
    }
    let reversed = |points: &Vec<Point>| points.iter().rev().copied().collect::<Vec<_>>();
    let boundaries = vec![ring[0].clone(), ring[1].clone(), reversed(&ring[2]), reversed(&ring[3])];
    let shape = coons_shell(kernel, &boundaries)?;
    created(kernel, request, shape, Vec::new())
}

/// 🧱️ Extrudes a closed curve by `distance` along `direction` into a solid.
pub fn extrude_wire_to_solid(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, String> {
    let wire_id = request.context.get("wireId").and_then(|value| value.as_str()).ok_or("select a closed curve")?.to_string();
    let wire = single_wire(request.scene, &[wire_id], "the profile")?;
    let distance = request.context.get("distance").and_then(|value| value.as_f64()).filter(|distance| *distance > 0.0).ok_or("enter a positive distance")?;
    let direction = request.params.get("direction").and_then(parse_vec3).and_then(unit).unwrap_or([0.0, 0.0, 1.0]);
    let face = face_handle(kernel, &wire)?;
    let shape = kernel.extrude(&face, direction, distance).map_err(|error| error.to_string())?;
    created(kernel, request, shape, Vec::new())
}

/// 🚀️ Extrudes each selected curve by `distance` along `direction` into a surface (one planar quad per segment, sewn; the
/// kernel's wire extrusion needs a closed profile); the curves stay.
pub fn extrude_curves(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, String> {
    let wires = request.scene.wires(&context_ids(request.context, "curves"));
    if wires.is_empty() {
        return Err("select at least one curve".into());
    }
    let distance = request.context.get("distance").and_then(|value| value.as_f64()).filter(|distance| *distance > 0.0).ok_or("enter a positive distance")?;
    let direction = request.context.get("direction").and_then(parse_vec3).and_then(unit).unwrap_or([0.0, 0.0, 1.0]);
    let mut sheets = Vec::new();
    for (index, wire) in wires.iter().enumerate() {
        let mut sheet_kernel = Brep::new();
        let lift = scale(direction, distance);
        let quads = wire.points.windows(2).map(|pair| sheet_kernel.planar_face_from_points(&[pair[0], pair[1], super::scene::add(pair[1], lift), super::scene::add(pair[0], lift)]).map_err(|error| error.to_string())).collect::<Result<Vec<_>, _>>()?;
        let shape = if quads.len() == 1 { quads[0].clone() } else { sheet_kernel.sew_faces(&quads, 1e-6).map_err(|error| error.to_string())? };
        let name = request.name.with_part(u32::try_from(index + 1).unwrap_or(u32::MAX));
        sheets.extend(derived_results(&mut sheet_kernel, &[shape], request.typology, if wires.len() == 1 { request.name } else { &name }, request.next_id)?);
    }
    Ok(CommitOutcome::Replace(Replacement::new(sheets, Vec::new())))
}

/// 🧭️ Offsets each picked plane by `distance` along its normal; the planes stay.
pub fn offset_surfaces(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, String> {
    let ids = request.params.get("faceIds").and_then(|value| value.as_array()).map(|ids| ids.iter().filter_map(|id| id.as_str().map(str::to_string)).collect::<Vec<_>>()).unwrap_or_default();
    let distance = request.params.get("distance").and_then(|value| value.as_f64()).ok_or("enter an offset distance")?;
    if ids.is_empty() {
        return Err("select a surface".into());
    }
    let mut sheets = Vec::new();
    for (index, id) in ids.iter().enumerate() {
        let corners = request.scene.plane_corners(id).ok_or_else(|| format!("{id} is not a plane surface"))?;
        let mut kernel = Brep::new();
        let face = kernel.planar_face_from_points(&corners).map_err(|error| error.to_string())?;
        let shape = kernel.offset_face(&face, distance).map_err(|error| error.to_string())?;
        let name = request.name.with_part(u32::try_from(index + 1).unwrap_or(u32::MAX));
        sheets.extend(derived_results(&mut kernel, &[shape], request.typology, if ids.len() == 1 { request.name } else { &name }, request.next_id)?);
    }
    Ok(CommitOutcome::Replace(Replacement::new(sheets, Vec::new())))
}

/// 📏️ The point at fraction `t` of a polyline's length.
fn along(points: &[Point], t: f64) -> Point {
    let lengths: Vec<f64> = points.windows(2).map(|pair| super::distance(pair[0], pair[1])).collect();
    let mut remaining = t.clamp(0.0, 1.0) * lengths.iter().sum::<f64>();
    for (pair, length) in points.windows(2).zip(lengths) {
        if remaining <= length || length <= 0.0 {
            let k = if length > 0.0 { remaining / length } else { 0.0 };
            return super::scene::add(pair[0], scale(super::scene::sub(pair[1], pair[0]), k));
        }
        remaining -= length;
    }
    points[points.len() - 1]
}

/// 🕸️ The bilinearly blended Coons patch over `[bottom, right, top, left]` boundaries (bottom and top run along u, left and
/// right along v), as a shell of planar triangles sewn over an 8×8 grid — exact on planar patches, the kernel's face
/// constructors being planar.
fn coons_shell(kernel: &mut Brep, boundaries: &[Vec<Point>]) -> Result<GeometryHandle, String> {
    use super::scene::{add, sub};
    const GRID: usize = 8;
    let (bottom, right, top, left) = (&boundaries[0], &boundaries[1], &boundaries[2], &boundaries[3]);
    let corner = |u: f64, v: f64| add(add(scale(bottom[0], (1.0 - u) * (1.0 - v)), scale(bottom[bottom.len() - 1], u * (1.0 - v))), add(scale(top[0], (1.0 - u) * v), scale(top[top.len() - 1], u * v)));
    let patch = |u: f64, v: f64| {
        let ruled = add(scale(along(bottom, u), 1.0 - v), scale(along(top, u), v));
        let sides = add(scale(along(left, v), 1.0 - u), scale(along(right, v), u));
        sub(add(ruled, sides), corner(u, v))
    };
    let grid: Vec<Vec<Point>> = (0..=GRID).map(|j| (0..=GRID).map(|i| patch(i as f64 / GRID as f64, j as f64 / GRID as f64)).collect()).collect();
    let mut faces = Vec::new();
    for j in 0..GRID {
        for i in 0..GRID {
            let (a, b, c, d) = (grid[j][i], grid[j][i + 1], grid[j + 1][i + 1], grid[j + 1][i]);
            for triangle in [[a, b, c], [a, c, d]] {
                faces.push(kernel.planar_face_from_points(&triangle).map_err(|error| error.to_string())?);
            }
        }
    }
    kernel.sew_faces(&faces, 1e-6).map_err(|error| error.to_string())
}
