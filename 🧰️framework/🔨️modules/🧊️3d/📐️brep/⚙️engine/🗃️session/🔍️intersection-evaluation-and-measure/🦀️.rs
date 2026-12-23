//! 🔍️ Intersection, evaluation and measure: the curve and surface intersections, the curve and surface evaluation, the measures, the closest point, the classification, the validation and the vertex, face and sew constructors. See [`super`].

use super::*;
use semio_framework_3d_brep_analysis::{self as analysis, nearest_analytic};
use semio_framework_value::{ValueError, ValueRefusalKind};
use semio_framework_3d_brep_intersect::EvaluationRefusal;

#[path = "🎯️nearest-planar/🦀️.rs"]
mod nearest_planar;
pub use nearest_planar::PlanarClosestJob;

#[path = "✂️line-intersections/🦀️.rs"]
mod line_intersections;

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;

fn refused(refusal: EvaluationRefusal) -> BrepError { BrepError::InvalidInput(refusal.message().into()) }

fn refused_value(refusal: EvaluationRefusal) -> ValueError { ValueError::literal(ValueRefusalKind::InvalidValue, refusal.message()) }

/// 🎚️ The curve parameter to evaluate, so that no evaluation extrapolates past the domain.
fn admit_curve(curve: &Curve3, parameter: f64) -> Result<(f64, Option<EvaluationAdjustment>), EvaluationRefusal> {
    let periodic = curve.is_periodic();
    let used = EvaluationRefusal::admit_parameter(parameter, curve.domain(), periodic)?;
    Ok((used, (!periodic && used != parameter).then_some(EvaluationAdjustment::ParameterClamped { used })))
}

/// 🎚️ The surface parameters to evaluate, so that no evaluation extrapolates past the domain.
fn admit_surface(surface: &Surface, u: f64, v: f64) -> Result<(f64, f64, Option<EvaluationAdjustment>), EvaluationRefusal> {
    let (along_u, along_v) = surface.domain();
    let used_u = EvaluationRefusal::admit_parameter(u, along_u, surface.is_u_periodic())?;
    let used_v = EvaluationRefusal::admit_parameter(v, along_v, surface.is_v_periodic())?;
    let clamped = (!surface.is_u_periodic() && used_u != u) || (!surface.is_v_periodic() && used_v != v);
    Ok((used_u, used_v, clamped.then_some(EvaluationAdjustment::SurfaceParametersClamped { u: used_u, v: used_v })))
}

/// ➡️ Scales a curve derivative to the unit tangent.
fn unit_tangent([x, y, z]: EVec3) -> Result<EVec3, EvaluationRefusal> {
    let length = x.hypot(y).hypot(z);
    if !(length.is_finite() && length > f64::EPSILON) { return Err(EvaluationRefusal::UndefinedTangent); }
    Ok([x / length, y / length, z / length])
}

/// ➡️ The unit tangent at `parameter`; where the derivative vanishes, the one of the adjacent side (forward, backward
/// at the domain end). A curve whose derivative vanishes on both sides has none.
fn tangent_at(curve: &Curve3, parameter: f64) -> Result<(EVec3, bool), EvaluationRefusal> {
    let along = |at: f64| {
        let derivative = curve.d1(at);
        unit_tangent([derivative.x, derivative.y, derivative.z])
    };
    if let Ok(tangent) = along(parameter) {
        return Ok((tangent, false));
    }
    let (lo, hi) = curve.domain();
    let span = if (hi - lo).is_finite() { hi - lo } else { 1.0 };
    for step in [1e-7, 1e-4, 1e-2] {
        let offset = step * span;
        let beside = if parameter + offset <= hi { parameter + offset } else { parameter - offset };
        if let Ok(tangent) = along(beside) {
            return Ok((tangent, true));
        }
    }
    Err(EvaluationRefusal::UndefinedTangent)
}

// #region 🔖️SyncApi
impl BrepSession {
    pub fn curve_curve_intersect_sync(&mut self, a: &GeometryHandle, b: &GeometryHandle, tolerance: f64) -> Result<CurveCurveReport, BrepError> {
        let ca = self.native.curve_ref(a)?;
        let cb = self.native.curve_ref(b)?;
        let found = intersect_curve_curve(ca, cb, tolerance).map_err(|e| BrepError::Operation(e.to_string()))?;
        Ok(CurveCurveReport { points: found.hits.into_iter().map(|h| evec(h.point)).collect(), overlaps: found.overlaps, unresolved: found.unresolved })
    }
    pub fn curve_surface_intersect_sync(&mut self, curve: &GeometryHandle, surface: &GeometryHandle, tolerance: f64) -> Result<Vec<EVec3>, BrepError> {
        let c = self.native.curve_ref(curve)?;
        let s = self.native.surface_ref(surface)?;
        let hits = intersect_curve_surface(c, s, tolerance).map_err(|e| BrepError::Operation(e.to_string()))?;
        Ok(hits.into_iter().map(|h| evec(h.point)).collect())
    }
    pub fn curve_point_sync(&self, curve: &GeometryHandle, parameter: f64) -> Result<(EVec3, Option<EvaluationAdjustment>), BrepError> {
        let curve = self.native.curve_ref(curve)?;
        let (used, adjusted) = admit_curve(curve, parameter).map_err(refused)?;
        Ok((evec(curve.eval(used)), adjusted))
    }
    pub fn curve_tangent_sync(&self, curve: &GeometryHandle, parameter: f64) -> Result<(EVec3, Option<EvaluationAdjustment>), BrepError> {
        let curve = self.native.curve_ref(curve)?;
        let (used, adjusted) = admit_curve(curve, parameter).map_err(refused)?;
        let (tangent, one_sided) = tangent_at(curve, used).map_err(refused)?;
        Ok((tangent, if one_sided { Some(EvaluationAdjustment::OneSidedTangent { parameter: used }) } else { adjusted }))
    }

    fn original_curve(&self, handle: &str) -> Result<&Curve3, ValueError> {
        match self.native.original_query_entity(handle)? {
            Entity::Curve(curve, _) => Ok(curve),
            _ => Err(ValueError::literal(ValueRefusalKind::InvalidValue, "curve evaluation requires a curve")),
        }
    }

    /// 📍️ Evaluates the point, or the unit tangent, of a curve without staging a temporary handle or spline work.
    pub fn original_curve_sample(&self, handle: &str, parameter: f64, tangent: bool) -> Result<(EVec3, Option<EvaluationAdjustment>), ValueError> {
        let curve = self.original_curve(handle)?;
        let (used, adjusted) = admit_curve(curve, parameter).map_err(refused_value)?;
        let sample = analysis::analytic_curve_sample(curve, used, tangent)?;
        Ok((if tangent { unit_tangent(sample).map_err(refused_value)? } else { sample }, adjusted))
    }

    /// 📏️ Reads the bounded parameter span without evaluating or cloning the curve.
    pub fn original_curve_span(&self, handle: &str) -> Result<f64, ValueError> {
        analysis::analytic_curve_span(self.original_curve(handle)?)
    }

    /// 🪝️ Reads curvature from an analytic curve's fixed derivatives.
    pub fn original_curve_curvature(&self, handle: &str, parameter: f64) -> Result<(f64, Option<EvaluationAdjustment>), ValueError> {
        let curve = self.original_curve(handle)?;
        let (used, adjusted) = admit_curve(curve, parameter).map_err(refused_value)?;
        Ok((analysis::analytic_curve_curvature(curve, used)?, adjusted))
    }

    /// 📐️ Measures vertices, analytic line or circular edges, and complete ellipses with fixed work.
    pub fn original_geometry_length(&self, handle: &str) -> Result<f64, ValueError> {
        let (curve, trim) = match self.native.original_query_entity(handle)? {
            Entity::Vertex(_) => return Ok(0.0),
            Entity::Curve(..) | Entity::Edge(..) => self.native.original_intersection_curve(handle)?,
            _ => return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "boundary length requires an original topology traversal")),
        };
        analysis::analytic_curve_length(curve, trim.unwrap_or_else(|| curve.domain()))
    }

    pub fn curve_domain_sync(&self, curve: &GeometryHandle) -> Result<ParamDomain, BrepError> {
        let c = self.native.curve_ref(curve)?;
        let (min, max) = c.domain();
        Ok(ParamDomain { min, max })
    }
    pub fn curve_curvature_sync(&self, curve: &GeometryHandle, parameter: f64) -> Result<(f64, Option<EvaluationAdjustment>), BrepError> {
        let curve = self.native.curve_ref(curve)?;
        let (used, adjusted) = admit_curve(curve, parameter).map_err(refused)?;
        Ok((curve.curvature(used), adjusted))
    }
    pub fn surface_point_sync(&self, surface: &GeometryHandle, u: f64, v: f64) -> Result<(EVec3, Option<EvaluationAdjustment>), BrepError> {
        let s = self.native.surface_ref(surface)?;
        let (u, v, adjusted) = admit_surface(s, u, v).map_err(refused)?;
        Ok((evec(s.eval(u, v)), adjusted))
    }
    pub fn surface_normal_sync(&self, surface: &GeometryHandle, u: f64, v: f64) -> Result<(EVec3, Option<EvaluationAdjustment>), BrepError> {
        let s = self.native.surface_ref(surface)?;
        let (u, v, adjusted) = admit_surface(s, u, v).map_err(refused)?;
        let n = s.normal(u, v).ok_or_else(|| BrepError::Operation("surface normal undefined".into()))?;
        Ok(([n.x, n.y, n.z], adjusted))
    }
    /// 🧭️ Evaluates one analytic surface point or normal without copying spline control nets.
    pub fn original_surface_sample(&self, handle: &str, u: f64, v: f64, normal: bool) -> Result<(EVec3, Option<EvaluationAdjustment>), ValueError> {
        let Entity::Surface(surface, _) = self.native.original_query_entity(handle)? else {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "surface evaluation requires a surface"));
        };
        let (u, v, adjusted) = admit_surface(surface, u, v).map_err(refused_value)?;
        Ok((analysis::analytic_surface_sample(surface, u, v, normal)?, adjusted))
    }

    /// 🎯️ Certified closest parameter on `curve` to `point` — see [`BrepKernel::curve_closest_parameter`].
    pub fn curve_closest_parameter_sync(&self, curve: &GeometryHandle, point: EVec3) -> Result<(f64, EVec3, f64), BrepError> {
        let c = self.native.curve_ref(curve)?;
        let cp = curve_closest_parameter_fn(c, c.domain(), pnt(point), 1e-9);
        Ok((cp.t, evec(cp.point), cp.distance))
    }
    /// 🧲️ Certified closest `(u, v)` on `surface` to `point` — see [`BrepKernel::surface_closest_uv`].
    pub fn surface_closest_uv_sync(&self, surface: &GeometryHandle, point: EVec3) -> Result<(f64, f64, EVec3, f64), BrepError> {
        let s = self.native.surface_ref(surface)?;
        let cp = surface_closest_uv_fn(s, s.domain(), pnt(point), 1e-9);
        Ok((cp.u, cp.v, evec(cp.point), cp.distance))
    }
    /// 🎯️ Finds the original nearest parameter on a supported native curve or edge.
    pub fn original_curve_closest_parameter(&self,handle:&str,target:EVec3)->Result<(f64,EVec3,f64),ValueError>{
        let ([parameter],point,distance)=nearest_analytic::curve_nearest(self.native.original_intersection_curve(handle)?,pnt(target))?;
        Ok((parameter,evec(point),distance))
    }

    fn vertex_distance_source<'a>(&self, a: &'a str, b: &'a str) -> Result<Option<(&'a str, Pnt3)>, ValueError> {
        let (id, source) = match (self.native.original_query_entity(a)?, self.native.original_query_entity(b)?) {
            (Entity::Vertex(id), Entity::Curve(..) | Entity::Edge(..) | Entity::Surface(..) | Entity::Face(..)) => (*id, b),
            (Entity::Curve(..) | Entity::Edge(..) | Entity::Surface(..) | Entity::Face(..), Entity::Vertex(id)) => (*id, a),
            _ => return Ok(None),
        };
        let point = self.native.body.vertices.get(id).ok_or_else(|| ValueError::invariant("live distance vertex is missing"))?.position;
        Ok(Some((source, point)))
    }

    /// 📏️ Measures original vertex, linear pair, and certified box separations.
    pub fn original_measure_distance(&self, a: &str, b: &str) -> Result<f64, ValueError> {
        let Some((source, target)) = self.vertex_distance_source(a, b)? else {
            if [a, b].into_iter().all(|handle| matches!(self.native.original_query_entity(handle), Ok(Entity::Curve(..) | Entity::Edge(..)))) {
                return analysis::original_linear_distance(self.native.original_intersection_curve(a)?, self.native.original_intersection_curve(b)?);
            }
            return self.native.original_solid_distance(a, b);
        };
        let delta = pnt(self.original_geometry_closest_point(source, evec(target))?) - target;
        let distance = delta.x.hypot(delta.y).hypot(delta.z);
        if distance.is_finite() { Ok(distance) }
        else { Err(ValueError::literal(ValueRefusalKind::InvalidValue, "vertex distance exceeds finite range")) }
    }

    /// 🪜️ Quotes the original retained geometry rows used by a measurement.
    pub fn original_measure_source_depth(&self, handle: &str) -> Result<usize, ValueError> {
        match self.native.original_query_entity(handle)? {
            Entity::Vertex(_) | Entity::Edge(_) | Entity::Face(_) => self.original_closest_point_depth_demand(handle),
            _ => self.certified_solid_depth(handle),
        }
    }

    /// 🏄️ Finds the original nearest UV on a native analytic surface.
    pub fn original_surface_closest_uv(&self,handle:&str,target:EVec3)->Result<(f64,f64,EVec3,f64),ValueError>{
        let Entity::Surface(surface,_)=self.native.original_query_entity(handle)? else{
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"nearest UV requires a surface"));
        };
        let ([u,v],point,distance)=nearest_analytic::surface_nearest(surface,pnt(target))?;
        Ok((u,v,evec(point),distance))
    }

    /// 🧪️ Reads exact volume from a live constructor-certified solid under bounded original work.
    pub fn original_primitive_volume(&self, handle: &str) -> Result<f64, semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError, ValueRefusalKind};
        let volume = self.live_certified_volume(handle)
            .ok_or_else(|| ValueError::literal(ValueRefusalKind::UnsupportedOwner, "original volume requires a constructor-certified solid"))?;
        if !volume.is_finite() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "primitive volume exceeds finite numeric range")); }
        Ok(volume)
    }

    /// 📏️ Measures a certified solid or a single complete planar conic trim without resampling.
    pub fn original_analytic_area(&self, handle:&str) -> Result<Option<f64>,semio_framework_value::ValueError> {
        use semio_framework_value::{ValueError,ValueRefusalKind};
        let area = match self.native.original_query_entity(handle)? {
            Entity::Face(id) => match self.conic_face_preview_source(*id).map(|(curve,_,_)| curve) {
                Some(Curve3::Circle{radius,..}) => std::f64::consts::PI * radius.powi(2),
                Some(Curve3::Ellipse{major_radius,minor_radius,..}) => std::f64::consts::PI * major_radius * minor_radius,
                _ => return Ok(None),
            },
            _ => match self.native.live_circular_prism_area(handle).or_else(|| self.live_curved_solid_properties(handle).map(|(area, _)| area)).or_else(|| self.live_solid_primitive(handle).map(|shape| shape.area())) {
                Some(area) => area, None => return Ok(None),
            },
        };
        if !area.is_finite() { return Err(ValueError::literal(ValueRefusalKind::InvalidValue,"analytic area exceeds finite numeric range")); }
        Ok(Some(area))
    }

    /// 🕳️ Whether a plane misses or only touches a certified solid, so its section holds no face. `false` where this query cannot decide and the section planner must.
    pub fn original_section_is_empty(&self, handle: &str, origin: EVec3, normal: EVec3) -> Result<bool, ValueError> {
        Ok(self.original_plane_side(handle, origin, normal)?.is_some())
    }

    /// 🧭️ The side that holds the whole certified solid when a plane misses or only touches it: `0` along the normal, `1` against it. `None` when the plane crosses it or this query cannot decide.
    pub fn original_plane_side(&self, handle: &str, origin: EVec3, normal: EVec3) -> Result<Option<usize>, ValueError> {
        let scale = normal.into_iter().map(f64::abs).fold(0.0, f64::max);
        if !origin.into_iter().chain(normal).all(f64::is_finite) || !(scale > 0.0) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "a cutting plane requires finite values and a nonzero normal"));
        }
        let Some(axis) = vec3(normal.map(|value| value / scale)).normalized() else { return Ok(None); };
        let anchor = pnt(origin);
        let Entity::Solid(id, source) = self.native.original_query_entity(handle)? else { return Ok(None); };
        let height = |point: Pnt3| (point - anchor).dot(axis);
        let radial = |direction: NativeVec3| { let along = direction.dot(axis); (1.0 - along * along).max(0.0).sqrt() };
        let disk = |frame: &Frame3, radius: f64, at: f64| { let centre = height(frame.origin) + at * frame.z.dot(axis); let reach = radius * radial(frame.z); (centre - reach, centre + reach) };
        let join = |first: (f64, f64), second: (f64, f64)| (first.0.min(second.0), first.1.max(second.1));
        let analytic = match source {
            Some(SolidProvenance::Frustum(shape, _)) => Some(join(disk(&shape.frame, shape.radii[0], 0.0), disk(&shape.frame, shape.radii[1], shape.height))),
            Some(SolidProvenance::Primitive(source)) => match source.primitive {
                SolidPrimitive::Sphere { frame, radius } => Some((height(frame.origin) - radius, height(frame.origin) + radius)),
                SolidPrimitive::Cylinder { frame, radius, height: length } => Some(join(disk(&frame, radius, 0.0), disk(&frame, radius, length))),
                SolidPrimitive::Cone { frame, radius, height: length } => Some(join(disk(&frame, radius, 0.0), disk(&frame, 0.0, length))),
                SolidPrimitive::Torus { frame, major, minor } => { let reach = major * radial(frame.z) + minor; Some((height(frame.origin) - reach, height(frame.origin) + reach)) }
                SolidPrimitive::Box { .. } => None,
            },
            _ => None,
        };
        let extent = match analytic { Some(extent) => Some(extent), None => self.polyhedron_extent(*id, height)? };
        let tolerance = Tol::DEFAULT.value();
        Ok(extent.and_then(|(low, high)| if low >= -tolerance { Some(0) } else { (high <= tolerance).then_some(1) }))
    }

    /// 📐️ Signed heights spanned by the vertices of a solid with only planar faces and straight edges; `None` for any curved solid.
    fn polyhedron_extent(&self, id: SolidId, height: impl Fn(Pnt3) -> f64) -> Result<Option<(f64, f64)>, ValueError> {
        let body = &self.native.body;
        let missing = || ValueError::invariant("section solid lost live topology");
        let shell = body.shells.get(body.solids.get(id).ok_or_else(missing)?.outer).ok_or_else(missing)?;
        let mut extent = (f64::INFINITY, f64::NEG_INFINITY);
        for &face in &shell.faces {
            let face = body.faces.get(face).ok_or_else(missing)?;
            if !matches!(body.surfaces.get(face.surface).ok_or_else(missing)?, Surface::Plane { .. }) { return Ok(None); }
            for loop_id in face.outer.into_iter().chain(face.inners.iter().copied()) {
                let first = body.loops.get(loop_id).ok_or_else(missing)?.first;
                let mut current = first;
                for _ in 0..=body.coedges.len() {
                    let coedge = body.coedges.get(current).ok_or_else(missing)?;
                    let edge = body.edges.get(coedge.edge).ok_or_else(missing)?;
                    if !matches!(body.curves3.get(edge.curve).ok_or_else(missing)?, Curve3::Line { .. }) { return Ok(None); }
                    for vertex in [edge.v0, edge.v1] {
                        let value = height(body.vertices.get(vertex).ok_or_else(missing)?.position);
                        extent = (extent.0.min(value), extent.1.max(value));
                    }
                    current = coedge.next;
                    if current == first { break; }
                }
            }
        }
        Ok((extent.0 <= extent.1).then_some(extent))
    }

    pub fn volume_sync(&self, shape: &GeometryHandle) -> Result<f64, BrepError> {
        match self.native.entity(shape)? {
            Entity::Solid(id, _) => solid_volume(&self.native.body, *id, 1e-6).map_err(|error| map_err(&error)),
            entity @ Entity::Compound(_, _) => {
                let mut solids: Vec<_> = self.native.body.reachable_from(&entity_roots(entity)).solids.into_iter().collect();
                solids.sort_unstable_by_key(|id| id.raw_index());
                solids.into_iter().try_fold(0.0, |total, id| solid_volume(&self.native.body, id, 1e-6).map(|value| total + value).map_err(|error| map_err(&error)))
            }
            _ => Err(BrepError::InvalidInput("volume requires a solid or compound".into())),
        }
    }
    /// 🙃️ The notice of a measured solid that is inside out; empty for every other shape.
    pub fn measure_notices_sync(&self, shape: &GeometryHandle) -> Result<Vec<semio_framework_diagnostic::notice::Notice>, BrepError> {
        for solid in self.measured_solids(shape)? {
            let (_, inside_out) = semio_framework_3d_brep_queries::mass_properties::solid_volume_oriented(&self.native.body, solid, 1e-6).map_err(|error| map_err(&error))?;
            if inside_out {
                return Ok(vec![semio_framework_3d_brep_queries::mass_properties::INSIDE_OUT.notice()]);
            }
        }
        Ok(Vec::new())
    }
    pub fn area_sync(&self, shape: &GeometryHandle) -> Result<f64, BrepError> {
        match self.native.entity(shape)? {
            Entity::Solid(id, _) => solid_surface_area(&self.native.body, *id, 1e-4).map_err(|error| map_err(&error)),
            Entity::Face(id) => face_area(&self.native.body, *id, 1e-4).map_err(|error| map_err(&error)),
            Entity::Shell(id)=>self.native.body.shells.get(*id).ok_or_else(||BrepError::InvalidInput("missing shell".into()))?.faces.iter().try_fold(0.0,|area,face|face_area(&self.native.body,*face,1e-4).map(|value|area+value).map_err(|error|map_err(&error))),
            entity @ Entity::Compound(_, _) => {
                let mut faces: Vec<_> = self.native.body.reachable_from(&entity_roots(entity)).faces.into_iter().collect();
                faces.sort_unstable_by_key(|id| id.raw_index());
                faces.into_iter().try_fold(0.0, |total, id| face_area(&self.native.body, id, 1e-4).map(|value| total + value).map_err(|error| map_err(&error)))
            }
            _ => Err(BrepError::InvalidInput("area requires a face, shell, solid, or compound".into())),
        }
    }
    /// 🧩️ The solids a measure ranges over: a solid itself, or every solid a compound reaches, in arena order.
    pub fn measured_solids(&self, shape: &GeometryHandle) -> Result<Vec<SolidId>, BrepError> {
        match self.native.entity(shape)? {
            Entity::Solid(id, _) => Ok(vec![*id]),
            entity @ Entity::Compound(_, _) => {
                let mut solids: Vec<_> = self.native.body.reachable_from(&entity_roots(entity)).solids.into_iter().collect();
                if solids.is_empty() { return Err(BrepError::InvalidInput("the compound holds no solid to measure".into())); }
                solids.sort_unstable_by_key(|id| id.raw_index());
                Ok(solids)
            }
            _ => Err(BrepError::InvalidInput(format!("{} is not a solid or a compound of solids", shape.as_str()))),
        }
    }
    pub fn center_of_mass_sync(&self, shape: &GeometryHandle) -> Result<EVec3, BrepError> {
        let solids = self.measured_solids(shape)?;
        if let [solid] = solids[..] {
            return Ok(evec(solid_center_of_mass(&self.native.body, solid, 1e-4).map_err(|error| map_err(&error))?));
        }
        let (mut volume, mut moment) = (0.0, [0.0; 3]);
        for solid in solids {
            let own = solid_volume(&self.native.body, solid, 1e-6).map_err(|error| map_err(&error))?;
            let centre = evec(solid_center_of_mass(&self.native.body, solid, 1e-4).map_err(|error| map_err(&error))?);
            volume += own;
            moment = std::array::from_fn(|axis| moment[axis] + own * centre[axis]);
        }
        Ok(moment.map(|value| value / volume))
    }
    pub fn distance_sync(&self, a: &GeometryHandle, b: &GeometryHandle) -> Result<f64, BrepError> {
        let sa = self.native.solid_id(a)?;
        let sb = self.native.solid_id(b)?;
        distance_solid_solid(&self.native.body, sa, sb).map_err(|error| map_err(&error))
    }
    /// 🪜️ Quotes the topology rows needed for the bounded closest-point query.
    pub fn original_closest_point_depth_demand(&self,handle:&str)->Result<usize,ValueError>{
        let depth=self.native.tessellation_source_depth_demand(handle)?;
        let body=&self.native.body;
        let shape_depth=match self.native.original_query_entity(handle)?{
            Entity::Vertex(id)=>body.vertices.next_remove_depth_demand(*id)?,
            Entity::Edge(id)=>{
                let edge=body.edges.get(*id).ok_or_else(||ValueError::invariant("live edge is missing"))?;
                body.edges.next_remove_depth_demand(*id)?.max(body.curves3.next_remove_depth_demand(edge.curve)?)
            },
            Entity::Face(id)=>analysis::closest_face_depth(body,*id)?,
            _=>1,
        };
        Ok(depth.max(shape_depth))
    }

    /// 📌️ Projects onto analytic geometry, fitted circular trims and their native planar disks.
    pub fn original_geometry_closest_point(&self, handle: &str, target: EVec3) -> Result<EVec3, ValueError> {
        if target.iter().any(|value| !value.is_finite()) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "closest point requires finite coordinates"));
        }
        let target = pnt(target);
        let result = match self.native.original_query_entity(handle)? {
            Entity::Vertex(id) => self.native.body.vertices.get(*id).ok_or_else(|| ValueError::invariant("live vertex is missing"))?.position,
            Entity::Curve(..) | Entity::Edge(..)=>nearest_analytic::curve_nearest(self.native.original_intersection_curve(handle)?,target)?.1,
            Entity::Face(id)=>{
                let (curve,_,_)=self.conic_face_preview_source(*id).ok_or_else(||
                    ValueError::literal(ValueRefusalKind::UnsupportedOwner,"closest point on a trimmed face requires original boundary traversal"))?;
                nearest_analytic::conic_disk_nearest(curve,target)?
            }
            Entity::Surface(surface,_)=>nearest_analytic::surface_nearest(surface,target)?.1,
            Entity::Solid(_,Some(SolidProvenance::Primitive(provenance)))=>nearest_analytic::primitive_nearest(provenance.primitive,target)?,
            Entity::Solid(_,Some(SolidProvenance::SphericalShell(shell,_)))=>nearest_analytic::spherical_shell_nearest(*shell,target)?,
            Entity::Solid(_,Some(SolidProvenance::SphericalCaps(caps,_)))=>nearest_analytic::spherical_caps_nearest(*caps,target)?,
            Entity::Solid(_,Some(SolidProvenance::Frustum(shape,_)))=>nearest_analytic::frustum_nearest(shape.frame,shape.radii,shape.height,target)?,
            Entity::Solid(_,Some(source))=>self.native.original_orthogonal_nearest(source,target)?,
            _ => return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "geometry requires original closest-point traversal")),
        };
        let axes = evec(result);
        if axes.iter().any(|value| !value.is_finite()) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "closest point must have finite coordinates"));
        }
        Ok(axes)
    }

    pub fn classify_point_sync(&self, solid: &GeometryHandle, point: EVec3) -> Result<PointClassification, BrepError> {
        let id = self.native.solid_id(solid)?;
        point_in_solid(&self.native.body, id, pnt(point), 1e-6).map_err(|error| map_err(&error))
    }
    pub fn vertex_sync(&mut self, point: EVec3) -> Result<GeometryHandle, BrepError> {
        let mut rec = OpRecorder::new();
        let id = make_vertex(&mut self.native.body, pnt(point), Tol::DEFAULT, &mut rec);
        Ok(self.native.mint(GeometryKind::Vertex, Entity::Vertex(id)))
    }
}
// #endregion 🔖️SyncApi
