//! 🟦️ The surface and array tools of the commit runner: planar faces from closed curves (nested curves become holes),
//! trimming a surface by a curve, plane or solid, and polar and grid arrays.
//! @see [`super::perform`]

use super::results::{derived_results, shape_bounds, Copied, CreatedObject, Replacement};
use super::scene::{add, cross, dot, operand_kind, scale, sub, unit, OperandKind, Point};
use super::solid_tools::{number, operands, place};
use super::transforms::rotate_selection;
use super::wires::{run_closed, sampled, Run};
use super::{vec3_json, CommitOutcome, CommitRefusal, RefusalReason, Request};
use semio_framework_3d_brep_engine::{Brep, BrepKernel, CurvePiece, GeometryHandle, PointClassification};
use semio_framework_value::DslValue;
use semio_s_artifact_cad_cad_model::geometry::CadObject;
use std::collections::HashMap;

const MOST_INSTANCES: f64 = 256.0;

/// 🧭️ A closed planar curve: its run, its sampled outline and the unit normal of its plane.
struct Loop {
    run: Run,
    points: Vec<Point>,
    normal: Point,
}

fn closed_loop(run: Run) -> Result<Loop, CommitRefusal> {
    if !run_closed(&run) {
        return Err(RefusalReason::FaceNeedsClosedCurve.into());
    }
    let points = sampled(&run);
    let normal = unit(points.windows(2).fold([0.0; 3], |sum, pair| add(sum, cross(sub(pair[0], points[0]), sub(pair[1], points[0]))))).ok_or(RefusalReason::FaceNeedsClosedCurve)?;
    if points.iter().any(|point| dot(sub(*point, points[0]), normal).abs() > 1e-5) {
        return Err(RefusalReason::CurvesNotCoplanar.into());
    }
    Ok(Loop { run, points, normal })
}

impl Loop {
    /// 🎯️ Whether `point`, projected along the normal, lies inside the outline.
    fn surrounds(&self, point: Point) -> bool {
        let u = unit(sub(self.points[1], self.points[0])).unwrap_or([1.0, 0.0, 0.0]);
        let v = cross(self.normal, u);
        let flat = |at: Point| [dot(sub(at, self.points[0]), u), dot(sub(at, self.points[0]), v)];
        let [x, y] = flat(point);
        self.points.windows(2).filter(|pair| {
            let ([ax, ay], [bx, by]) = (flat(pair[0]), flat(pair[1]));
            (ay > y) != (by > y) && x < ax + (y - ay) / (by - ay) * (bx - ax)
        })
        .count()
            % 2
            == 1
    }

    fn face(&self, kernel: &mut Brep) -> Result<GeometryHandle, CommitRefusal> {
        let ring: Run = match self.run.as_slice() {
            [piece] => {
                let (head, tail): (CurvePiece, CurvePiece) = piece.split(0.5);
                vec![head, tail]
            }
            run => run.to_vec(),
        };
        let wire = kernel.curve_wire_sync(&ring)?;
        Ok(kernel.face_from_wire_sync(&wire)?)
    }

    /// 🧱️ The prism of the outline reaching `reach` to both sides of its plane.
    fn prism(&self, kernel: &mut Brep, reach: f64) -> Result<GeometryHandle, CommitRefusal> {
        let face = self.face(kernel)?;
        let face = kernel.translate(&face, scale(self.normal, -reach))?;
        Ok(kernel.extrude(&face, self.normal, reach * 2.0)?)
    }
}

/// 🟦️ One planar face per selected closed curve; a curve drawn inside another one in its plane is a hole of it.
pub fn planar(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let loops = request.scene.runs(&operands(request, "curves")).into_iter().map(|(_, run)| closed_loop(run)).collect::<Result<Vec<_>, _>>()?;
    if loops.is_empty() {
        return Err(RefusalReason::SelectClosedCurve.into());
    }
    let inside = |inner: &Loop, outer: &Loop| dot(sub(inner.points[0], outer.points[0]), outer.normal).abs() <= 1e-5 && dot(cross(inner.normal, outer.normal), cross(inner.normal, outer.normal)) <= 1e-9 && outer.surrounds(inner.points[0]);
    let depth: Vec<usize> = loops.iter().enumerate().map(|(at, inner)| loops.iter().enumerate().filter(|(other, outer)| *other != at && inside(inner, outer)).count()).collect();
    let mut created = Vec::new();
    let faces = depth.iter().filter(|depth| *depth % 2 == 0).count();
    for (at, outer) in loops.iter().enumerate().filter(|(at, _)| depth[*at] % 2 == 0) {
        let mut kernel = Brep::new();
        let mut shape = outer.face(&mut kernel)?;
        for (hole, inner) in loops.iter().enumerate() {
            if depth[hole] == depth[at] + 1 && inside(inner, outer) {
                let prism = inner.prism(&mut kernel, 1.0)?;
                shape = kernel.cut(&shape, &prism)?;
            }
        }
        let name = request.name.with_part(u32::try_from(created.len() + 1).unwrap_or(u32::MAX));
        created.extend(derived_results(&mut kernel, &[shape], request.typology, if faces == 1 { request.name } else { &name }, request.next_id)?);
    }
    Ok(CommitOutcome::Replace(Replacement::new(created, Vec::new())))
}

/// 🟨️ The kernel sheet of a surface object.
fn sheet(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>, id: &str) -> Result<GeometryHandle, CommitRefusal> {
    let object = request.scene.object(id).filter(|object| operand_kind(object) == OperandKind::Surface).ok_or(RefusalReason::SelectSurface)?;
    if let Some(corners) = request.scene.plane_corners(&object.id) {
        return Ok(kernel.planar_face_from_points(&corners)?);
    }
    request.scene.solids(kernel, id).into_iter().next().ok_or_else(|| RefusalReason::SelectSurface.into())
}

/// ✂️ `target` without the part `keep` lies away from: inside a closed cutter or a solid, or on one side of a plane.
fn trimmed(kernel: &mut Brep, request: &Request<'_, impl Fn(&str) -> String>, target: GeometryHandle, cutter: &str, keep: Point) -> Result<GeometryHandle, CommitRefusal> {
    let object = request.scene.object(cutter).ok_or_else(|| RefusalReason::NotInDocument.of(cutter))?;
    let (low, high) = shape_bounds(kernel, &target)?;
    let reach = (0..3).map(|axis| high[axis] - low[axis]).sum::<f64>() + 1.0;
    let kind = operand_kind(object);
    let run = if kind == OperandKind::Curve { request.scene.curve_run(cutter).filter(|run| run_closed(run)) } else { None };
    if let Some(run) = run {
        let outline = closed_loop(run)?;
        let offset = (0..3).map(|axis| (low[axis] - outline.points[0][axis]).abs().max((high[axis] - outline.points[0][axis]).abs())).sum::<f64>();
        let prism = outline.prism(kernel, reach + offset)?;
        return Ok(if outline.surrounds(keep) { kernel.intersect(&target, &prism)? } else { kernel.cut(&target, &prism)? });
    }
    if kind == OperandKind::Solid {
        let solid = request.scene.solid_operands(kernel, &[cutter.to_string()])?.into_iter().next().ok_or_else(|| RefusalReason::NoKernelSolid.of(cutter))?;
        let within = matches!(kernel.classify_point(&solid, keep)?, PointClassification::Inside);
        return Ok(if within { kernel.intersect(&target, &solid)? } else { kernel.cut(&target, &solid)? });
    }
    let (origin, normal) = super::solids::cutting_plane(request.scene, cutter)?;
    let (above, below) = kernel.split(&target, origin, normal)?;
    let side = dot(sub(keep, origin), normal);
    Ok(if side >= 0.0 { above } else { below })
}

/// ✂️ Trims every selected surface by every cutter, keeping the part the `keep` point lies on.
pub fn trim(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let (targets, cutters) = (request.scene.operand_objects(operands(request, "targets")), request.scene.operand_objects(operands(request, "cutters")));
    if targets.is_empty() {
        return Err(RefusalReason::SelectSurface.into());
    }
    if cutters.is_empty() {
        return Err(RefusalReason::SelectCutter.into());
    }
    let keep = place(request, "keep")?;
    let mut created = Vec::new();
    for (index, id) in targets.iter().enumerate() {
        let mut kernel = Brep::new();
        let mut shape = sheet(&mut kernel, request, id)?;
        let before = kernel.area(&shape)?;
        for cutter in &cutters {
            shape = trimmed(&mut kernel, request, shape, cutter, keep)?;
        }
        if (kernel.area(&shape)? - before).abs() <= 1e-9 * before.max(1.0) {
            return Err(RefusalReason::CuttersMiss.into());
        }
        let name = request.name.with_part(u32::try_from(index + 1).unwrap_or(u32::MAX));
        created.extend(derived_results(&mut kernel, &[shape], request.typology, if targets.len() == 1 { request.name } else { &name }, request.next_id)?);
    }
    Ok(CommitOutcome::Replace(Replacement::new(created, targets)))
}

fn instances(request: &Request<'_, impl Fn(&str) -> String>, key: &str) -> Result<u32, CommitRefusal> {
    number(request, key).filter(|count| count.fract() == 0.0 && (1.0..=MOST_INSTANCES).contains(count)).map(|count| count as u32).ok_or_else(|| RefusalReason::CopyCount.into())
}

/// 🌸️ `count` instances of the selection (itself included) turned about the vertical through `center`, spread over
/// `angle` degrees: a full turn is divided by the count, a smaller angle ends on the last instance.
pub fn polar_array(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let count = instances(request, "count")?;
    if count < 2 {
        return Err(RefusalReason::CopyCount.into());
    }
    let center = place(request, "center")?;
    let angle = number(request, "angle").filter(|angle| angle.abs() > 1e-6 && angle.abs() <= 360.0).ok_or(RefusalReason::TurnAngle)?;
    let step = angle.to_radians() / f64::from(if angle.abs() >= 360.0 - 1e-9 { count } else { count - 1 });
    let (mut created, mut copies) = (Vec::new(), Vec::new());
    for index in 1..count {
        let params: HashMap<String, DslValue> = [
            ("targets".to_string(), request.params.get("targets").cloned().unwrap_or(DslValue::Null)),
            ("center".to_string(), vec3_json(center)),
            ("angle".to_string(), DslValue::float(step * f64::from(index))),
            ("keepOriginal".to_string(), DslValue::Bool(true)),
        ]
        .into();
        if let CommitOutcome::Replace(replacement) = rotate_selection(&Request { scene: request.scene, context: request.context, params: &params, typology: request.typology, name: request.name, next_id: request.next_id })? {
            created.extend(replacement.created);
            copies.extend(replacement.copies);
        }
    }
    Ok(CommitOutcome::Replace(Replacement { copies, ..Replacement::new(created, Vec::new()) }))
}

/// ▦️ `countX` by `countY` instances of the selection (itself the first) a cell `spacing` apart.
pub fn grid_array(request: &Request<'_, impl Fn(&str) -> String>) -> Result<CommitOutcome, CommitRefusal> {
    let (columns, rows) = (instances(request, "countX")?, instances(request, "countY")?);
    if columns * rows < 2 || columns * rows > MOST_INSTANCES as u32 {
        return Err(RefusalReason::CopyCount.into());
    }
    let spacing = place(request, "spacing")?;
    if (columns > 1 && spacing[0].abs() <= 1e-6) || (rows > 1 && spacing[1].abs() <= 1e-6) {
        return Err(RefusalReason::InvalidSpacing.into());
    }
    let ids = operands(request, "targets");
    if ids.is_empty() {
        return Err(RefusalReason::SelectToTransform.into());
    }
    let (mut created, mut copies) = (Vec::new(), Vec::new());
    for id in request.scene.operand_objects(ids) {
        let source = request.scene.object(&id).ok_or_else(|| RefusalReason::NotInDocument.of(&id))?;
        for (column, row) in (0..columns).flat_map(|column| (0..rows).map(move |row| (column, row))).skip(1) {
            let origin = add(source.origin, [spacing[0] * f64::from(column), spacing[1] * f64::from(row), 0.0]);
            let attributes = request.scene.openings.get(&source.id).filter(|openings| !openings.is_empty()).map(|openings| super::scene::openings_attribute(openings)).into_iter().collect();
            let copy = (request.next_id)("object");
            copies.push(Copied { id: copy.clone(), source: source.id.clone(), reflected: false });
            created.push(CreatedObject { object: CadObject { id: copy, origin, ..source.clone() }, geometry: None, attributes });
        }
    }
    Ok(CommitOutcome::Replace(Replacement { copies, ..Replacement::new(created, Vec::new()) }))
}
