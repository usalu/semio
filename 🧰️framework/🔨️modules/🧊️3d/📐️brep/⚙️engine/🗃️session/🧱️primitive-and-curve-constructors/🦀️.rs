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
