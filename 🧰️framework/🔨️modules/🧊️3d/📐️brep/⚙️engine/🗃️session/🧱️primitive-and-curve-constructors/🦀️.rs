//! 🧱️ Primitive and curve constructors: the revision bookkeeping and the synchronous primitive, curve, wire and surface constructors of the session. See [`super`].

use super::*;
use semio_framework_3d_brep_construction::primitives::{fit_helix_turns, fit_polygon_sides, flat_helix_circle, PointRun, PrimitiveAdjustment, PrimitiveRefusal};
use semio_framework_3d_brep_curve::bspline::KnotVector;
use semio_framework_3d_brep_curve::curve_ops::{eval_nurbs_curve3, parameterize, periodic_parameters, COINCIDENT_POINTS};
use semio_framework_3d_brep_curve::helix::{helix_nurbs, helix_nurbs_coarsest};
use semio_framework_3d_brep_sweep::loft_ring;

/// 🚫️ A constructor refusal as the engine reports invalid input.
fn refused(refusal: PrimitiveRefusal) -> BrepError {
    BrepError::InvalidInput(refusal.to_string())
}

/// 📐️ Admits finite, strictly positive radii and semi-axes.
fn require_sizes(sizes: &[f64]) -> Result<(), BrepError> {
    if sizes.iter().all(|size| size.is_finite() && *size > 0.0) { Ok(()) } else { Err(refused(PrimitiveRefusal::SizeNotPositive)) }
}

// #region 🔖️SyncApi
impl BrepSession {
    /// 📎️ Reconstructs a recognized box from a single untransformed GLB attachment; imported labels are not retained.
    pub fn import_recognized_box_glb_sync(&mut self, bytes:&[u8])->Result<GeometryHandle,BrepError> {
        let payload=semio_framework_3d_brep_representation::topology::solid_exchange::unaccompanied_exact_glb_payload(bytes).map_err(|_|BrepError::InvalidInput("unsupported exact box GLB".into()))?;
        self.import_recognized_box_sync(payload)
    }
    /// 🧊️ Reconstructs supported canonical solids from an untransformed exact GLB attachment.
    pub fn import_recognized_solid_glb_sync(&mut self, bytes: &[u8]) -> Result<GeometryHandle, BrepError> {
        let payload = semio_framework_3d_brep_representation::topology::solid_exchange::unaccompanied_exact_glb_payload(bytes).map_err(|_| BrepError::InvalidInput("unsupported exact solid GLB".into()))?;
        self.import_recognized_solid_sync(payload)
    }
    /// 📥️ Reconstructs a canonical solid directly from bounded exact topology bytes.
    pub fn import_recognized_solid_sync(&mut self, bytes: &[u8]) -> Result<GeometryHandle, BrepError> {
        if bytes.is_empty() || bytes.len() > 262_144 { return Err(BrepError::InvalidInput("exact solid exchange exceeds input bound".into())); }
        let imported = semio_framework_3d_brep_representation::topology::solid_exchange::decode_json(bytes).map_err(|_| BrepError::InvalidInput("invalid exact solid exchange".into()))?;
        if let Some([width, depth, height]) = imported.recognized_axis_box() {
            return self.box_prim_sync(width, depth, height);
        }
        if let Some(radius) = imported.recognized_origin_sphere() {
            return self.sphere_prim_sync(radius);
        }
        if let Some((radius, height)) = imported.recognized_origin_cylinder() {
            return self.cylinder_prim_sync(radius, height);
        }
        Err(BrepError::InvalidInput("exchange is not a supported exact solid".into()))
    }
    #[allow(dead_code)]
    fn plan_recognized_sphere_glb(&mut self,bytes:&[u8],center:EVec3)->Result<SolidPublication,semio_framework_value::ValueError> {
        let invalid=||semio_framework_value::ValueError::invariant("unsupported exact sphere exchange");
        let payload=semio_framework_3d_brep_representation::topology::solid_exchange::exact_box_glb_payload(bytes).map_err(|_|invalid())?;
        let sphere=semio_framework_3d_brep_representation::topology::solid_exchange::decode_json(payload).map_err(|_|invalid())?;
        let radius=sphere.recognized_origin_sphere().ok_or_else(invalid)?;
        self.plan_solid_primitive(SolidPrimitive::Sphere{frame:Frame3{origin:pnt(center),..Frame3::WORLD},radius})
    }
    /// 📥️ Reconstructs a recognized integer-grid box with fresh constructor labels.
    pub fn import_recognized_box_sync(&mut self, bytes:&[u8])->Result<GeometryHandle,BrepError> {
        let imported=semio_framework_3d_brep_representation::topology::solid_exchange::decode_json(bytes).map_err(|_|BrepError::InvalidInput("invalid exact box exchange".into()))?;
        let [width,depth,height]=imported.recognized_axis_box().ok_or_else(||BrepError::InvalidInput("exchange is not a supported exact box".into()))?;
        self.box_prim_sync(width,depth,height)
    }
    pub fn box_prim_sync(&mut self, width: f64, depth: f64, height: f64) -> Result<GeometryHandle, BrepError> {
        let mut rec = OpRecorder::new();
        let solid = make_box(&mut self.native.body, width, depth, height, &mut rec).map_err(|error| map_err(&error))?;
        Ok(self.native.register_solid_primitive(solid, SolidPrimitive::axis_box(width, depth, height)))
    }
    pub fn sphere_prim_sync(&mut self, radius: f64) -> Result<GeometryHandle, BrepError> {
        let mut rec = OpRecorder::new();
        let solid = make_sphere(&mut self.native.body, radius, &mut rec).map_err(|error| map_err(&error))?;
        Ok(self.native.register_solid_primitive(solid, SolidPrimitive::sphere(radius)))
    }
    pub fn cylinder_prim_sync(&mut self, radius: f64, height: f64) -> Result<GeometryHandle, BrepError> {
        let mut rec = OpRecorder::new();
        let solid = make_cylinder(&mut self.native.body, radius, height, &mut rec).map_err(|error| map_err(&error))?;
        Ok(self.native.register_solid_primitive(solid, SolidPrimitive::cylinder(radius, height)))
    }
    pub fn cone_prim_sync(&mut self, radius: f64, height: f64) -> Result<GeometryHandle, BrepError> {
        let mut rec = OpRecorder::new();
        let solid = make_cone(&mut self.native.body, radius, height, &mut rec).map_err(|error| map_err(&error))?;
        Ok(self.native.register_solid_primitive(solid, SolidPrimitive::cone(radius, height)))
    }
    pub fn torus_prim_sync(&mut self, major: f64, minor: f64) -> Result<GeometryHandle, BrepError> {
        let mut rec = OpRecorder::new();
        let solid = make_torus(&mut self.native.body, major, minor, &mut rec).map_err(|error| map_err(&error))?;
        Ok(self.native.register_solid_primitive(solid, SolidPrimitive::torus(major, minor)))
    }
    pub fn line_curve_sync(&mut self, start: EVec3, end: EVec3) -> Result<GeometryHandle, BrepError> {
        if !start.iter().chain(&end).all(|coordinate| coordinate.is_finite()) {
            return Err(refused(PrimitiveRefusal::PointNotFinite));
        }
        let dir = pnt(end) - pnt(start);
        if !(dir.norm().is_finite() && dir.norm() > 1e-9) {
            return Err(refused(PrimitiveRefusal::LineLength));
        }
        Ok(self.native.register_curve(Curve3::Line { origin: pnt(start), dir }))
    }
    pub fn circle_curve_sync(&mut self, center: EVec3, normal: EVec3, radius: f64) -> Result<GeometryHandle, BrepError> {
        require_sizes(&[radius])?;
        let frame = Frame3::from_normal(pnt(center), vec3(normal)).ok_or_else(|| BrepError::InvalidInput("bad circle frame".into()))?;
        Ok(self.native.register_curve(Curve3::Circle { frame, radius }))
    }
    pub fn arc_curve_sync(&mut self, center: EVec3, normal: EVec3, radius: f64, start_angle: f64, end_angle: f64) -> Result<GeometryHandle, BrepError> {
        let recipe=analytic_arc_recipe(center,normal,radius,start_angle,end_angle).map_err(|error|BrepError::InvalidInput(error.to_string()))?;
        let (controls,weights)=(0..recipe.control_count()).map(|i|recipe.control(i)).unzip();
        let knots=(0..recipe.knot_count()).map(|i|recipe.knot(i)).collect();
        let knots=semio_framework_3d_brep_curve::bspline::KnotVector{knots,degree:2};
        Ok(self.native.register_curve(Curve3::Nurbs{knots,controls,weights}))
    }
    pub fn ellipse_curve_sync(&mut self, center: EVec3, normal: EVec3, semi_major: f64, semi_minor: f64) -> Result<GeometryHandle, BrepError> {
        require_sizes(&[semi_major, semi_minor])?;
        let frame = Frame3::from_normal(pnt(center), vec3(normal)).ok_or_else(|| BrepError::InvalidInput("bad ellipse frame".into()))?;
        Ok(self.native.register_curve(Curve3::Ellipse { frame, major_radius: semi_major, minor_radius: semi_minor }))
    }
    pub fn polyline_wire_sync(&mut self, points: &[EVec3]) -> Result<GeometryHandle, BrepError> {
        self.polyline_wire_fit_sync(points).map(|(handle, _)| handle)
    }
    /// 🪡️ [`Self::polyline_wire_sync`] together with what was adjusted: repeated neighbouring points count once.
    pub fn polyline_wire_fit_sync(&mut self, points: &[EVec3]) -> Result<(GeometryHandle, Vec<PrimitiveAdjustment>), BrepError> {
        if !points.iter().flatten().all(|coordinate| coordinate.is_finite()) {
            return Err(refused(PrimitiveRefusal::PointNotFinite));
        }
        let closed = points.len() > 1 && points.first() == points.last();
        let unique = &points[..points.len() - usize::from(closed)];
        let mut run = PointRun::default();
        let mut pts: Vec<Pnt3> = unique.iter().copied().filter(|&point| run.push(point)).map(pnt).collect();
        pts.truncate(run.corners(closed));
        if points.len() > 1 && pts.len() < 2 {
            return Err(refused(PrimitiveRefusal::PointsCoincide));
        }
        let mut rec = OpRecorder::new();
        let wire = make_polyline_wire(&mut self.native.body, &pts, closed, &mut rec).map_err(|error| map_err(&error))?;
        Ok((self.native.register_wire(wire), run.adjustment(closed).into_iter().collect()))
    }
    pub fn rectangle_wire_sync(&mut self, width: f64, height: f64) -> Result<GeometryHandle, BrepError> {
        let mut rec = OpRecorder::new();
        let wire = make_rectangle_wire(&mut self.native.body, width, height, &mut rec).map_err(|error| map_err(&error))?;
        Ok(self.native.register_wire(wire))
    }
    pub fn regular_polygon_wire_sync(&mut self, radius: f64, sides: usize) -> Result<GeometryHandle, BrepError> {
        self.regular_polygon_wire_fit_sync(radius, sides).map(|(handle, _)| handle)
    }
    /// 🛑️ [`Self::regular_polygon_wire_sync`] together with what [`fit_polygon_sides`] adjusted.
    pub fn regular_polygon_wire_fit_sync(&mut self, radius: f64, sides: usize) -> Result<(GeometryHandle, Vec<PrimitiveAdjustment>), BrepError> {
        let (used, adjustment) = fit_polygon_sides(sides);
        let mut rec = OpRecorder::new();
        let wire = make_regular_polygon_wire(&mut self.native.body, radius, used, &mut rec).map_err(|error| map_err(&error))?;
        Ok((self.native.register_wire(wire), adjustment.into_iter().collect()))
    }
    pub fn interpolate_curve_sync(&mut self, points: &[EVec3], degree: usize) -> Result<GeometryHandle, BrepError> {
        self.interpolate_curve_fit_sync(points, degree).map(|(handle, _)| handle)
    }
    /// 🪢️ [`Self::interpolate_curve_sync`] together with what was adjusted: repeated neighbouring points count once, and
    /// a degree the points cannot carry is lowered to one less than their number.
    pub fn interpolate_curve_fit_sync(&mut self, points: &[EVec3], degree: usize) -> Result<(GeometryHandle, Vec<PrimitiveAdjustment>), BrepError> {
        if !points.iter().flatten().all(|coordinate| coordinate.is_finite()) {
            return Err(refused(PrimitiveRefusal::PointNotFinite));
        }
        if degree == 0 {
            return Err(refused(PrimitiveRefusal::SplineDegree));
        }
        let mut controls: Vec<Pnt3> = points.iter().copied().map(pnt).collect();
        controls.dedup_by(|next, previous| previous.distance(*next) <= COINCIDENT_POINTS);
        if controls.len() < 2 {
            return Err(refused(PrimitiveRefusal::SplinePoints));
        }
        let used = degree.min(controls.len() - 1);
        let mut adjustments = Vec::new();
        if controls.len() < points.len() {
            adjustments.push(PrimitiveAdjustment::RepeatedPointsMerged { count: points.len() - controls.len() });
        }
        if used < degree {
            adjustments.push(PrimitiveAdjustment::SplineDegreeReduced { degree: used });
        }
        let nurbs = interpolate_curve(&controls, used, ParamMethod::Centripetal, None, false).ok_or_else(|| BrepError::InvalidInput("interpolate_curve: degenerate points".into()))?;
        Ok((self.native.register_curve(Curve3::Nurbs { knots: nurbs.knots, controls: nurbs.controls, weights: nurbs.weights }), adjustments))
    }
    /// 🎛️ The uniform B-spline of `degree` over the control polygon `points` — clamped when open, periodic when
    /// `closed` — with the parameters that bound its polynomial spans.
    pub fn control_point_curve_sync(&mut self, points: &[EVec3], degree: usize, closed: bool) -> Result<(GeometryHandle, Vec<f64>), BrepError> {
        if !points.iter().flatten().all(|coordinate| coordinate.is_finite()) {
            return Err(refused(PrimitiveRefusal::PointNotFinite));
        }
        if degree == 0 || points.len() <= degree || (closed && points.len() < 3) {
            return Err(BrepError::InvalidInput("a B-spline needs a degree of at least 1 and more points than its degree; a closed one at least 3".into()));
        }
        let count = points.len();
        let mut controls: Vec<Pnt3> = points.iter().copied().map(pnt).collect();
        let knots = if closed {
            controls.extend_from_within(..degree);
            KnotVector::periodic_uniform(count, degree)
        } else {
            KnotVector::clamped_uniform(count, degree)
        };
        let breaks = if closed {
            (0..=count).map(|index| index as f64).collect()
        } else {
            let mut breaks = knots.knots.clone();
            breaks.dedup();
            breaks
        };
        let weights = vec![1.0; controls.len()];
        Ok((self.native.register_curve(Curve3::Nurbs { knots, controls, weights }), breaks))
    }
    /// 🌊️ The centripetal cubic (lower for fewer than four points) through every point of `points`, periodic when
    /// `closed`, with the parameters at which it passes them (a closed curve ends with the parameter of its return).
    pub fn smooth_curve_sync(&mut self, points: &[EVec3], closed: bool) -> Result<(GeometryHandle, Vec<f64>), BrepError> {
        self.smooth_curve_fit_sync(points, closed).map(|(handle, breaks, _)| (handle, breaks))
    }
    /// 🫧️ [`Self::smooth_curve_sync`] together with what was adjusted: repeated neighbouring points count once and have one
    /// parameter.
    pub fn smooth_curve_fit_sync(&mut self, points: &[EVec3], closed: bool) -> Result<(GeometryHandle, Vec<f64>, Vec<PrimitiveAdjustment>), BrepError> {
        if !points.iter().flatten().all(|coordinate| coordinate.is_finite()) {
            return Err(refused(PrimitiveRefusal::PointNotFinite));
        }
        let mut through: Vec<Pnt3> = points.iter().copied().map(pnt).collect();
        through.dedup_by(|next, previous| previous.distance(*next) <= COINCIDENT_POINTS);
        while closed && through.len() > 1 && through[0].distance(through[through.len() - 1]) <= COINCIDENT_POINTS {
            through.pop();
        }
        let count = through.len();
        if points.len() > 1 && count < 2 {
            return Err(refused(PrimitiveRefusal::PointsCoincide));
        }
        if count < 2 || (closed && count < 3) {
            return Err(BrepError::InvalidInput("a curve through points needs at least 2 (closed: 3) points".into()));
        }
        let degenerate = || BrepError::InvalidInput("no curve passes through these points".into());
        let nurbs = interpolate_curve(&through, (count - 1).min(3), ParamMethod::Centripetal, None, closed).ok_or_else(degenerate)?;
        let mut breaks = if closed { periodic_parameters(&through, ParamMethod::Centripetal).ok_or_else(degenerate)? } else { parameterize(&through, ParamMethod::Centripetal) };
        if breaks.iter().zip(&through).any(|(parameter, point)| !(eval_nurbs_curve3(&nurbs, *parameter).distance(*point) <= 1e-6)) {
            return Err(degenerate());
        }
        if closed {
            breaks.push(count as f64);
        }
        let merged = points.len() - count;
        let adjustments = (merged > 0).then_some(PrimitiveAdjustment::RepeatedPointsMerged { count: merged }).into_iter().collect();
        Ok((self.native.register_curve(Curve3::Nurbs { knots: nurbs.knots, controls: nurbs.controls, weights: nurbs.weights }), breaks, adjustments))
    }
    /// 🍩️ The closed loft through the planar face `profiles` and back into the first one.
    pub fn loft_ring_sync(&mut self, profiles: &[GeometryHandle], smooth: bool) -> Result<GeometryHandle, BrepError> {
        let faces = profiles.iter().map(|profile| self.native.face_id(profile)).collect::<Result<Vec<_>, _>>()?;
        let mut rec = OpRecorder::new();
        let solid = loft_ring(&mut self.native.body, &faces, smooth, &mut rec).map_err(|error| map_err(&error))?;
        Ok(self.native.register_solid(solid))
    }
    pub fn approximate_curve_sync(&mut self, points: &[EVec3], degree: usize, control_points: usize) -> Result<GeometryHandle, BrepError> {
        self.approximate_curve_fit_sync(points, degree, control_points).map(|(handle, _)| handle)
    }
    /// 📉️ [`Self::approximate_curve_sync`] together with the fit's largest distance to the given points at their parameters.
    pub fn approximate_curve_fit_sync(&mut self, points: &[EVec3], degree: usize, control_points: usize) -> Result<(GeometryHandle, f64), BrepError> {
        if points.len() < 2 {
            return Err(BrepError::InvalidInput("approximate_curve needs at least 2 points".into()));
        }
        if degree == 0 {
            return Err(refused(PrimitiveRefusal::SplineDegree));
        }
        if control_points <= degree || control_points > points.len() {
            return Err(refused(PrimitiveRefusal::SplineControls));
        }
        let controls: Vec<Pnt3> = points.iter().copied().map(pnt).collect();
        let (nurbs, error) = approximate_curve_with_count(&controls, degree, control_points).ok_or_else(|| BrepError::InvalidInput("approximate_curve: degenerate input or infeasible control-point count".into()))?;
        Ok((self.native.register_curve(Curve3::Nurbs { knots: nurbs.knots, controls: nurbs.controls, weights: nurbs.weights }), error))
    }
    /// 🌀️ [`Self::helix_curve_fit_sync`] without the report of what was adjusted.
    pub fn helix_curve_sync(&mut self, origin: EVec3, axis: EVec3, radius: f64, pitch: f64, turns: f64) -> Result<GeometryHandle, BrepError> {
        self.helix_curve_fit_sync(origin, axis, radius, pitch, turns).map(|(handle, _)| handle)
    }
    /// 🌀️ The helix as a quintic B-spline within [`semio_framework_3d_brep_curve::helix::HELIX_TOLERANCE`]. A flat helix of
    /// more than one turn becomes one full turn; one with too many turns for that tolerance is fitted as closely as it can be.
    pub fn helix_curve_fit_sync(&mut self, origin: EVec3, axis: EVec3, radius: f64, pitch: f64, turns: f64) -> Result<(GeometryHandle, Vec<PrimitiveAdjustment>), BrepError> {
        if !origin.iter().chain(&axis).chain([&radius, &pitch, &turns]).all(|value| value.is_finite()) {
            return Err(refused(PrimitiveRefusal::PointNotFinite));
        }
        require_sizes(&[radius])?;
        if turns.abs() <= 1e-12 {
            return Err(refused(PrimitiveRefusal::HelixTurns));
        }
        let (used, adjustment) = fit_helix_turns(pitch, turns);
        let mut adjustments: Vec<PrimitiveAdjustment> = adjustment.into_iter().collect();
        let circle = flat_helix_circle(pitch, used);
        let frame = Frame3::from_normal(pnt(origin), vec3(axis) * circle.unwrap_or(1.0)).ok_or_else(|| refused(PrimitiveRefusal::HelixAxis))?;
        if circle.is_some() {
            return Ok((self.native.register_curve(Curve3::Circle { frame, radius }), adjustments));
        }
        let nurbs = match helix_nurbs(&frame, radius, pitch, used) {
            Some(nurbs) => nurbs,
            None => {
                let (nurbs, tolerance) = helix_nurbs_coarsest(&frame, radius, pitch, used).ok_or_else(|| refused(PrimitiveRefusal::HelixTooLong))?;
                adjustments.push(PrimitiveAdjustment::HelixCoarsened { tolerance });
                nurbs
            }
        };
        Ok((self.native.register_curve(Curve3::Nurbs { knots: nurbs.knots, controls: nurbs.controls, weights: nurbs.weights }), adjustments))
    }
    pub fn plane_surface_sync(&mut self, origin: EVec3, normal: EVec3) -> Result<GeometryHandle, BrepError> {
        let frame = Frame3::from_normal(pnt(origin), vec3(normal)).ok_or_else(|| BrepError::InvalidInput("bad plane".into()))?;
        Ok(self.native.register_surface(Surface::Plane { frame }))
    }
    pub fn planar_face_from_points_sync(&mut self, points: &[EVec3]) -> Result<GeometryHandle, BrepError> {
        self.planar_face_from_points_fit_sync(points).map(|(handle, _)| handle)
    }
    /// 🫓️ [`Self::planar_face_from_points_sync`] together with what was adjusted for points that leave their plane.
    pub fn planar_face_from_points_fit_sync(&mut self, points: &[EVec3]) -> Result<(GeometryHandle, Vec<PrimitiveAdjustment>), BrepError> {
        let pts: Vec<Pnt3> = points.iter().copied().map(pnt).collect();
        let mut rec = OpRecorder::new();
        let (face, adjustment) = make_planar_face_from_points_fit(&mut self.native.body, &pts, &mut rec).map_err(|error| map_err(&error))?;
        Ok((self.native.register_face(face), adjustment.into_iter().collect()))
    }
    pub fn nurbs_surface_from_grid_sync(&mut self, points: &[Vec<EVec3>], degree_u: usize, degree_v: usize) -> Result<GeometryHandle, BrepError> {
        if points.is_empty() || points[0].is_empty() {
            return Err(BrepError::InvalidInput("nurbs grid requires a non-empty control net".into()));
        }
        let grid: Vec<Vec<Pnt3>> = points.iter().map(|row| row.iter().copied().map(pnt).collect()).collect();
        let surface = interpolate_surface_grid(&grid, degree_u, degree_v).ok_or_else(|| BrepError::InvalidInput("nurbs_surface_from_grid: ragged rows or degenerate net".into()))?;
        Ok(self.native.register_surface(surface))
    }
    pub fn coons_patch_sync(&mut self, curves: &[Vec<EVec3>]) -> Result<GeometryHandle, BrepError> {
        if curves.len() != 4 {
            return Err(BrepError::InvalidInput("coons_patch requires exactly 4 boundary polylines".into()));
        }
        let mut boundary_curves = Vec::with_capacity(4);
        for (idx, curve) in curves.iter().enumerate() {
            if curve.len() < 2 {
                return Err(BrepError::InvalidInput(format!("coons_patch boundary {idx} needs at least 2 points")));
            }
            let pts: Vec<Pnt3> = curve.iter().copied().map(pnt).collect();
            let degree = pts.len().saturating_sub(1).min(3);
            let nurbs = interpolate_curve(&pts, degree, ParamMethod::Centripetal, None, false).ok_or_else(|| BrepError::InvalidInput(format!("coons_patch boundary {idx} is degenerate")))?;
            boundary_curves.push(nurbs);
        }
        let [c0, d1, c1, d0] = [&boundary_curves[0], &boundary_curves[1], &boundary_curves[2], &boundary_curves[3]];
        let surface = coons_patch_nurbs(c0, c1, d0, d1, 1e-6).ok_or_else(|| BrepError::InvalidInput("coons_patch: boundary corners do not match or bases are incompatible".into()))?;
        Ok(self.native.register_surface(surface))
    }
}
// #endregion 🔖️SyncApi

#[cfg(test)]
mod exchange_box_tests {
    use super::*;
    #[test]
    fn registers_recognized_box_and_refuses_other_input_without_mutation() {
        let mut kernel=BrepSession::new();
        let handle=kernel.import_recognized_box_sync(include_bytes!("../../../📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json")).unwrap();
        assert!(kernel.live_handles().contains(handle.as_str()));
        let before=kernel.live_handles();
        assert!(kernel.import_recognized_box_sync(include_bytes!("../../../📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cylinder.json")).is_err());
        assert_eq!(kernel.live_handles(),before);
    }
}

#[cfg(test)]
mod exchange_solid_tests {
    use super::*;
    fn glb(payload:&[u8],node:&str)->Vec<u8> {
        let size=36+payload.len();
        let mut json=format!(r#"{{"asset":{{"version":"2.0"}},"scene":0,"scenes":[{{"nodes":[0]}}],"nodes":[{{"mesh":0{node}}}],"meshes":[{{"primitives":[{{"attributes":{{"POSITION":0}}}}]}}],"accessors":[{{"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[0,0,0]}}],"buffers":[{{"byteLength":{size}}}],"bufferViews":[{{"buffer":0,"byteOffset":0,"byteLength":36}},{{"buffer":0,"byteOffset":36,"byteLength":{}}}],"extensionsUsed":["SEMIO_brep"],"extensions":{{"SEMIO_brep":{{"bufferView":1}}}}}}"#,payload.len()).into_bytes();
        while json.len()%4!=0 {json.push(b' ')}
        let mut bin=vec![0;36];bin.extend_from_slice(payload);while bin.len()%4!=0 {bin.push(0)}
        let mut out=Vec::new();out.extend_from_slice(b"glTF");out.extend_from_slice(&2u32.to_le_bytes());out.extend_from_slice(&((28+json.len()+bin.len()) as u32).to_le_bytes());out.extend_from_slice(&(json.len() as u32).to_le_bytes());out.extend_from_slice(b"JSON");out.extend_from_slice(&json);out.extend_from_slice(&(bin.len() as u32).to_le_bytes());out.extend_from_slice(b"BIN\0");out.extend_from_slice(&bin);out
    }
    fn glb_with_carrier(payload: &[u8]) -> Vec<u8> {
        let carrier = b"SBRP\x01\x01\x01\x02\x00\x01\x00\x00\x00idX";
        let doc = serde_json::json!({"asset":{"version":"2.0"},"scene":0,"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],
            "meshes":[{"primitives":[{"attributes":{"POSITION":0}}]}],"buffers":[{"byteLength":36+payload.len()+carrier.len()}],
            "bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":payload.len()},
                {"buffer":0,"byteOffset":36+payload.len(),"byteLength":carrier.len()}],
            "extensionsUsed":["SEMIO_brep","SEMIO_brep_topology"],"extensions":{"SEMIO_brep":{"bufferView":2},"SEMIO_brep_topology":{"bufferView":1}}});
        let mut json = serde_json::to_vec(&doc).unwrap(); while json.len() % 4 != 0 { json.push(b' '); }
        let mut bin = vec![0; 36]; bin.extend_from_slice(payload); bin.extend_from_slice(carrier); while bin.len() % 4 != 0 { bin.push(0); }
        let mut out = Vec::new(); out.extend_from_slice(b"glTF"); out.extend_from_slice(&2u32.to_le_bytes());
        out.extend_from_slice(&((28+json.len()+bin.len()) as u32).to_le_bytes()); out.extend_from_slice(&(json.len() as u32).to_le_bytes());
        out.extend_from_slice(b"JSON"); out.extend_from_slice(&json); out.extend_from_slice(&(bin.len() as u32).to_le_bytes()); out.extend_from_slice(b"BIN\0"); out.extend_from_slice(&bin); out
    }
    #[test]
    fn exact_glb_refuses_an_unverified_companion_without_mutation() {
        let source = include_bytes!("../../../📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json");
        let bytes = glb_with_carrier(source);
        assert!(semio_framework_3d_brep_representation::topology::solid_exchange::exact_box_glb_payload(&bytes).is_ok());
        let mut kernel = BrepSession::new();
        let before = kernel.live_handles();
        assert!(kernel.import_recognized_box_glb_sync(&bytes).is_err());
        assert!(kernel.import_recognized_solid_glb_sync(&bytes).is_err());
        assert_eq!(kernel.live_handles(), before);
    }
    #[test]
    fn constructor_sphere_topology_roundtrips_through_glb() {
        use serde_json::json;
        use semio_framework_3d_brep_curve::Curve2;
        let mut kernel=BrepSession::new();
        let original=kernel.sphere_prim_sync(1.0).unwrap();
        let body=kernel.representation();
        let point=|p:Pnt3| [p.x,p.y,p.z];
        let vector=|v:NativeVec3| [v.x,v.y,v.z];
        let frame=|f:&Frame3| json!({"origin":point(f.origin),"x":vector(f.x),"y":vector(f.y),"z":vector(f.z)});
        let vertices:Vec<_>=body.vertices.iter().map(|(_,x)|json!({"position":point(x.position),"tolerance":x.tol.value(),"label":x.label.0.to_string()})).collect();
        let curves3:Vec<_>=body.curves3.iter().map(|(_,x)|match x {
            Curve3::Line{origin,dir}=>json!({"kind":"line","origin":point(*origin),"direction":vector(*dir)}),
            Curve3::Circle{frame:f,radius}=>json!({"kind":"circle","frame":frame(f),"radius":radius}),
            _=>panic!("unexpected sphere curve"),
        }).collect();
        let curves2:Vec<_>=body.curves2.iter().map(|(_,x)|match x {
            Curve2::Line{origin,dir}=>json!({"kind":"line","origin":[origin.x,origin.y],"direction":[dir.x,dir.y]}),
            _=>panic!("unexpected sphere trim"),
        }).collect();
        let surfaces:Vec<_>=body.surfaces.iter().map(|(_,x)|match x {
            Surface::Sphere{frame:f,radius}=>json!({"kind":"sphere","frame":frame(f),"radius":radius}),
            _=>panic!("unexpected sphere surface"),
        }).collect();
        let edges:Vec<_>=body.edges.iter().map(|(_,x)| {
            let curve=body.curves3.iter().position(|(id,_)|id==x.curve).unwrap();
            let start=body.vertices.iter().position(|(id,_)|id==x.v0).unwrap();
            let end=body.vertices.iter().position(|(id,_)|id==x.v1).unwrap();
            let mut record=json!({"curve":curve,"range":[x.range.0,x.range.1],"start":start,"end":end,"tolerance":x.tol.value(),"label":x.label.0.to_string()});
            if start==end {record["kind"]=json!("collapsed");} record
        }).collect();
        let loops:Vec<_>=body.loops.iter().map(|(id,_)| {
            let coedges:Vec<_>=body.loop_coedges(id).into_iter().map(|id| {
                let c=body.coedges.get(id).unwrap();
                json!({"edge":body.edges.iter().position(|(id,_)|id==c.edge).unwrap(),"forward":c.forward,"pcurve":body.curves2.iter().position(|(id,_)|Some(id)==c.pcurve).unwrap(),"range":[c.prange.0,c.prange.1]})
            }).collect(); json!({"coedges":coedges})
        }).collect();
        assert!(body.faces.iter().all(|(_,x)|x.inners.is_empty()));
        assert!(body.solids.iter().all(|(_,x)|x.inners.is_empty()));
        let faces:Vec<_>=body.faces.iter().map(|(_,x)|json!({"surface":body.surfaces.iter().position(|(id,_)|id==x.surface).unwrap(),"outer":body.loops.iter().position(|(id,_)|Some(id)==x.outer).unwrap(),"inners":[],"flipped":x.flipped,"tolerance":x.tol.value(),"label":x.label.0.to_string()})).collect();
        let shells:Vec<_>=body.shells.iter().map(|(_,x)|json!({"faces":x.faces.iter().map(|face|body.faces.iter().position(|(id,_)|id==*face).unwrap()).collect::<Vec<_>>(),"label":x.label.0.to_string()})).collect();
        let solids:Vec<_>=body.solids.iter().map(|(_,x)|json!({"outer":body.shells.iter().position(|(id,_)|id==x.outer).unwrap(),"inners":[],"label":x.label.0.to_string()})).collect();
        let payload=serde_json::to_vec(&json!({"format":"SEMIO_brep","version":2,"vertices":vertices,"curves3":curves3,"curves2":curves2,"surfaces":surfaces,"edges":edges,"loops":loops,"faces":faces,"shells":shells,"solids":solids})).unwrap();
        let imported=kernel.import_recognized_solid_glb_sync(&glb(&payload,"")).unwrap();
        assert_ne!(original,imported);
        assert!(kernel.capture_boolean_operand(imported.as_str()).is_ok());
        assert!((kernel.live_certified_volume(imported.as_str()).unwrap()-4.0*std::f64::consts::PI/3.0).abs()<1e-10);
    }
    #[test]
    fn imports_sphere_with_same_session_certified_provenance() {
        let source=include_bytes!("../../../📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-sphere.json");
        let mut kernel=BrepSession::new();
        let a=kernel.import_recognized_solid_glb_sync(&glb(source,"")).unwrap();
        let b=kernel.import_recognized_solid_glb_sync(&glb(source,"")).unwrap();
        assert_ne!(a,b);
        assert!(kernel.native.capture_boolean_operand(a.as_str()).is_ok());
        assert!(kernel.native.capture_boolean_operand(b.as_str()).is_ok());
        let before=kernel.live_handles();
        assert!(kernel.import_recognized_solid_glb_sync(&glb(source,",\"translation\":[1,0,0]")).is_err());
        assert_eq!(kernel.live_handles(),before);
    }
    #[test]
    fn imports_cylinder_with_exact_volume_and_refuses_transformed_attachment() {
        let source = include_bytes!("../../../📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cylinder.json");
        let mut kernel = BrepSession::new();
        let cylinder = kernel.import_recognized_solid_glb_sync(&glb(source, "")).unwrap();
        assert!(kernel.capture_boolean_operand(cylinder.as_str()).is_ok());
        let volume = kernel.live_certified_volume(cylinder.as_str()).unwrap();
        assert!((volume - 2.0 * std::f64::consts::PI).abs() < 1e-10);
        let box_source = include_bytes!("../../../📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json");
        let box_handle = kernel.import_recognized_solid_glb_sync(&glb(box_source, "")).unwrap();
        assert!(kernel.capture_boolean_operand(box_handle.as_str()).is_ok());
        let before = kernel.live_handles();
        assert!(kernel.import_recognized_solid_glb_sync(&glb(source, ",\"translation\":[1,0,0]")).is_err());
        assert!(kernel.import_recognized_solid_glb_sync(&glb(b"{}", "")).is_err());
        assert_eq!(kernel.live_handles(), before);
    }
    fn publish(kernel:&mut BrepSession,mut plan:SolidPublication)->String {
        use semio_framework_value::{RetainedCloneGrant,RetainedCloneStep};
        let grant=RetainedCloneGrant{maximum_items:1024,maximum_copy_bytes:1<<20,maximum_capacity_bytes:1<<20,maximum_release_bytes:1<<20,maximum_depth:1024};
        for _ in 0..10000 {
            if plan.topology_ready(){break}
            semio_framework_value::effect_fixture::with_effect(grant,1<<20,&mut None,|effect|kernel.step_solid_primitive_topology(&mut plan,effect)).unwrap();
        }
        assert!(plan.topology_ready());
        for _ in 0..10000 {
            if kernel.solid_primitive_demand(&plan,grant.maximum_copy_bytes).unwrap().capacity_bytes==0 {break}
            kernel.reserve_solid_primitive(&plan,grant).unwrap();
        }
        let key=plan.handle().to_owned();
        kernel.publish_solid_primitive(&mut plan,key.clone(),grant).unwrap();
        for _ in 0..10000 {
            let step=semio_framework_value::effect_fixture::with_effect(grant,1<<20,&mut None,|effect|kernel.close_solid_primitive(&mut plan,effect)).unwrap();
            if matches!(step,RetainedCloneStep::Complete(_)){return key}
        }
        panic!("solid publication did not close")
    }
    #[test]
    fn direct_topology_and_glb_admit_the_same_placed_solids() {
        let fixtures: [&[u8]; 3] = [
            include_bytes!("../../../📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json"),
            include_bytes!("../../../📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-sphere.json"),
            include_bytes!("../../../📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cylinder.json"),
        ];
        let mut kernel = BrepSession::new();
        for fixture in fixtures {
            let direct = kernel.import_recognized_solid_sync(fixture).unwrap();
            let wrapped = kernel.import_recognized_solid_glb_sync(&glb(fixture, "")).unwrap();
            assert_eq!(kernel.live_certified_volume(direct.as_str()), kernel.live_certified_volume(wrapped.as_str()));
            let affine = || AnalyticTransform::Affine([[1.0,0.0,0.0,10.0],[0.0,1.0,0.0,0.0],[0.0,0.0,1.0,0.0]]);
            let direct_plan = kernel.native.plan_certified_solid_transform(direct.as_str(), affine()).unwrap().unwrap();
            let placed_direct = publish(&mut kernel, direct_plan);
            let wrapped_plan = kernel.native.plan_certified_solid_transform(wrapped.as_str(), affine()).unwrap().unwrap();
            let placed_wrapped = publish(&mut kernel, wrapped_plan);
            assert!(kernel.exact_solids_disjoint(direct.as_str(), &placed_direct));
            assert!(kernel.exact_solids_disjoint(wrapped.as_str(), &placed_wrapped));
            assert!(!kernel.exact_solids_disjoint(&placed_direct, &placed_wrapped));
        }
        let before = kernel.live_handles();
        assert!(kernel.import_recognized_solid_sync(b"").is_err());
        assert!(kernel.import_recognized_solid_sync(b"{}").is_err());
        assert!(kernel.import_recognized_solid_sync(&vec![b' '; 262_145]).is_err());
        assert_eq!(kernel.live_handles(), before);
    }
    #[test]
    fn disjoint_proof_requires_current_owned_original_solids() {
        let sphere=include_bytes!("../../../📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-sphere.json");
        let fixtures: [&[u8]; 3]=[
            include_bytes!("../../../📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cube.json"),
            sphere,
            include_bytes!("../../../📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-cylinder.json"),
        ];
        let mut kernel=BrepSession::new();
        let imported: Vec<_>=fixtures.into_iter().map(|fixture| kernel.import_recognized_solid_glb_sync(&glb(fixture, "")).unwrap()).collect();
        let plan=kernel.plan_recognized_sphere_glb(&glb(sphere, ""),[10.0,0.0,0.0]).unwrap();
        let distant=publish(&mut kernel,plan);
        for original in &imported {
            let proof=kernel.native.disjoint_solid_proof(original.as_str(),&distant).unwrap();
            assert!(proof.is_current(&kernel.native,original.as_str(),&distant));
            assert!(!proof.is_current(&kernel.native,&distant,original.as_str()));
            assert!(!proof.is_current(&BrepSession::new().native,original.as_str(),&distant));
            assert!(kernel.native.disjoint_solid_proof(original.as_str(),original.as_str()).is_none());
            assert!(kernel.native.disjoint_solid_proof(original.as_str(),"missing").is_none());
        }
        assert!(kernel.native.disjoint_solid_proof(imported[0].as_str(),imported[1].as_str()).is_none());
        let proof=kernel.native.disjoint_solid_proof(imported[0].as_str(),&distant).unwrap();
        let cone=kernel.cone_prim_sync(1.0,1.0).unwrap();
        assert!(!proof.is_current(&kernel.native,imported[0].as_str(),&distant));
        assert!(kernel.native.disjoint_solid_proof(cone.as_str(),&distant).is_none());
        let current=kernel.native.disjoint_solid_proof(imported[0].as_str(),&distant).unwrap();
        kernel.native.invalidate_solid_primitive(imported[0].as_str());
        assert!(!current.is_current(&kernel.native,imported[0].as_str(),&distant));
        assert!(kernel.native.disjoint_solid_proof(imported[0].as_str(),&distant).is_none());
        kernel=BrepSession::new();
        let replacement: Vec<_>=fixtures.into_iter().map(|fixture| kernel.import_recognized_solid_glb_sync(&glb(fixture, "")).unwrap()).collect();
        let plan=kernel.plan_recognized_sphere_glb(&glb(sphere, ""),[10.0,0.0,0.0]).unwrap();
        let new_distant=publish(&mut kernel,plan);
        assert_eq!(replacement[0].as_str(),imported[0].as_str());
        assert_eq!(new_distant,distant);
        assert!(kernel.native.disjoint_solid_proof(replacement[0].as_str(),&new_distant).is_some());
        assert!(!proof.is_current(&kernel.native,replacement[0].as_str(),&new_distant));
    }

    #[test]
    fn placed_sphere_exchange_stages_a_certified_curved_cut() {
        let source=include_bytes!("../../../📸️representation/🕸️topology/🧬️schema/solid-exchange/unit-sphere.json");
        let law:serde_json::Value=serde_json::from_slice(include_bytes!("../../../📸️representation/🕸️topology/🧬️schema/solid-exchange/sphere-cut-law.json")).unwrap();
        let vector=|key:&str|std::array::from_fn(|i|law[key][i].as_f64().unwrap());
        let mut kernel=BrepSession::new();
        let input=glb(source,"");
        assert!(kernel.plan_recognized_sphere_glb(&input,[f64::NAN,0.0,0.0]).is_err());
        assert!(kernel.plan_recognized_sphere_glb(&glb(source,",\"translation\":[1,0,0]"),[0.0,0.0,0.0]).is_err());
        let first=kernel.plan_recognized_sphere_glb(&input,vector("subjectCenter")).unwrap();
        let a=publish(&mut kernel,first);
        let second=kernel.plan_recognized_sphere_glb(&input,vector("toolCenter")).unwrap();
        let b=publish(&mut kernel,second);
        let captured=kernel.capture_boolean_operand(&a).unwrap();
        let cut=kernel.plan_certified_boolean(&a,&b,&captured,BooleanOp::Cut).unwrap();
        let CertifiedBooleanResult::Solid(cut)=cut else {panic!("expected one curved solid")};
        let result=publish(&mut kernel,cut);
        let volume=kernel.live_certified_volume(&result).unwrap();
        let area=kernel.live_curved_solid_properties(&result).unwrap().0;
        assert!((volume-std::f64::consts::PI*law["remainingVolumeOverPi"].as_f64().unwrap()).abs()<1e-10);
        assert!((area-std::f64::consts::PI*law["boundaryAreaOverPi"].as_f64().unwrap()).abs()<1e-10);
        for (key,expected) in [("inside",PointClassification::Inside),("removed",PointClassification::Outside),("outside",PointClassification::Outside)] {
            assert_eq!(kernel.original_solid_classification(&result,vector(key)).unwrap(),expected);
        }
        let solid=kernel.geometry_solid(&GeometryHandle(result.clone())).unwrap();
        let body=kernel.representation();let shell=body.shells.get(body.solids.get(solid).unwrap().outer).unwrap();
        assert_eq!(shell.faces.len(),2);
        let faces:Vec<_>=shell.faces.iter().map(|id|body.faces.get(*id).unwrap()).collect();
        assert_eq!(faces.iter().filter(|f|f.flipped).count(),1);
        assert!(faces.iter().all(|f|matches!(body.surfaces.get(f.surface),Some(Surface::Sphere{radius,..}) if *radius==1.0)));
        assert!(kernel.native.live_sphere_cut_ownership(&a).is_none());
        assert!(kernel.native.live_sphere_cut_ownership(&b).is_none());
        let proof=kernel.native.live_sphere_cut_ownership(&result).unwrap();
        assert_eq!(proof.face_source(&kernel.native,&result,faces[0].label.0),Some(0));
        assert_eq!(proof.face_source(&kernel.native,&result,faces[1].label.0),Some(1));
        assert_eq!(proof.face_source(&kernel.native,&result,0),None);
        assert_eq!(proof.face_source(&kernel.native,&a,faces[0].label.0),None);
        let foreign=BrepSession::new();
        assert_eq!(proof.face_source(&foreign.native,&result,faces[0].label.0),None);
        let edge_first=faces[0].label.0-5;
        use semio_framework_3d_brep_native_registry::SphereCutEdge;
        for (index,kind) in [(0,SphereCutEdge::Intersection),(1,SphereCutEdge::Seam),(2,SphereCutEdge::Pole),(3,SphereCutEdge::Seam),(4,SphereCutEdge::Pole)] {
            let label=edge_first+index;
            assert!(body.edges.iter().any(|(_,edge)|edge.label.0==label));
            assert_eq!(proof.edge_kind(&kernel.native,&result,label),Some(kind));
        }
        assert_eq!(proof.edge_kind(&kernel.native,&result,edge_first+5),None);
        let (center,axis,radius)=proof.intersection(&kernel.native,&result).unwrap();
        for i in 0..3 { assert!((center[i]-vector("rimCenter")[i]).abs()<1e-10); }
        assert!((axis[0]-1.0).abs()<1e-10);
        assert!((radius*radius-law["rimRadiusSquared"].as_f64().unwrap()).abs()<1e-10);
        let mesh=kernel.tessellate_sync(&GeometryHandle(result.clone()),0.05).unwrap();
        assert_eq!(mesh.face_groups.len(),2);
        assert_eq!(mesh.position.len(),mesh.normal.len());
        let mut mesh_area=0.0;
        for face in &faces {
            let group=mesh.face_groups.iter().find(|g|g.entity_id==face.label.0.to_string()).unwrap();
            assert!(group.count>=3 && group.count%3==0);
            let Surface::Sphere{frame,..}=body.surfaces.get(face.surface).unwrap() else {unreachable!()};
            let center=[frame.origin.x,frame.origin.y,frame.origin.z];
            let start=group.start as usize;let end=start+group.count as usize;
            let indices=mesh.index.get(start..end).unwrap();
            let mut oriented=0;
            for tri in indices.chunks_exact(3) {
                let point=|id:u32| {let n=id as usize*3;let p=&mesh.position[n..n+3];[p[0] as f64,p[1] as f64,p[2] as f64]};
                let [a,b,c]=[point(tri[0]),point(tri[1]),point(tri[2])];
                for (&id,position) in tri.iter().zip([a,b,c]) {
                    let n=id as usize*3;let normal=&mesh.normal[n..n+3];
                    let radial_dot=(0..3).map(|i|(position[i]-center[i])*normal[i] as f64).sum::<f64>();
                    assert!(if face.flipped {radial_dot< -0.5}else{radial_dot>0.5});
                }
                let u=std::array::from_fn::<_,3,_>(|i|b[i]-a[i]);let v=std::array::from_fn::<_,3,_>(|i|c[i]-a[i]);
                let cross=[u[1]*v[2]-u[2]*v[1],u[2]*v[0]-u[0]*v[2],u[0]*v[1]-u[1]*v[0]];
                let length=(cross.iter().map(|x|x*x).sum::<f64>()).sqrt();
                if length<=1e-12 {continue}
                mesh_area+=length*0.5;
                let radial=std::array::from_fn::<_,3,_>(|i|(a[i]+b[i]+c[i])/3.0-center[i]);
                let dot=(0..3).map(|i|cross[i]*radial[i]).sum::<f64>();
                assert!(if face.flipped {dot<0.0}else{dot>0.0});
                oriented+=1;
            }
            assert!(oriented>0);
        }
        assert!((mesh_area-area).abs()/area<0.15);
        kernel.native.invalidate_solid_primitive(&b);
        assert_eq!(proof.intersection(&kernel.native,&result),None);
        assert!(kernel.native.live_sphere_cut_ownership(&result).is_some());
    }

}
