//! 🎯️ The one-shot solves that plan and drive work above the session: the surface intersection, the length, the bounding box, the closest
//! point, the validation report, the face from a boundary, the sewing and the healing. See [`super`].

use super::*;

// #region 🔖️SyncApi
impl Brep {
    pub fn surface_surface_intersect_sync(&mut self, a: &GeometryHandle, b: &GeometryHandle, tolerance: f64) -> Result<Vec<GeometryHandle>, BrepError> {
        let sa = self.native.surface_ref(a)?;
        let sb = self.native.surface_ref(b)?;
        let hits = intersect_surface_surface(sa, sb, tolerance).map_err(|e| BrepError::Operation(e.to_string()))?;
        Ok(hits.into_iter().map(|hit| self.native.register_curve(hit.curve3)).collect())
    }
    pub fn length_sync(&self, shape: &GeometryHandle) -> Result<f64, BrepError> {
        match self.native.entity(shape)? {
            Entity::Vertex(_) => Ok(0.0),
            Entity::Edge(id) => edge_length(&self.native.body, *id).map_err(|error| map_err(&error)),
            Entity::Curve(curve, _) => {
                let (start, end) = curve.domain();
                if !start.is_finite() || !end.is_finite() { return Err(BrepError::InvalidInput("length requires a bounded curve".into())); }
                use semio_framework_3d_brep_curve::curve_ops::{arc_length, ellipse_perimeter};
                let length = match curve {
                    Curve3::Circle { radius, .. } => std::f64::consts::TAU * radius.abs(),
                    Curve3::Ellipse { major_radius, minor_radius, .. } => ellipse_perimeter(*major_radius, *minor_radius),
                    _ => arc_length(curve, start, end, 1e-9),
                };
                if !length.is_finite() { return Err(BrepError::InvalidInput("curve length is not finite".into())); }
                Ok(length)
            }
            Entity::Surface(_, _) => Err(BrepError::InvalidInput("length requires a curve or topological boundary".into())),
            entity => {
                let mut edges: Vec<_> = self.native.body.reachable_from(&entity_roots(entity)).edges.into_iter().collect();
                edges.sort_unstable_by_key(|id| id.raw_index());
                edges.into_iter().try_fold(0.0, |total, id| edge_length(&self.native.body, id).map(|value| total + value).map_err(|error| map_err(&error)))
            }
        }
    }
    pub fn bounding_box_sync(&mut self, shape: &GeometryHandle) -> Result<GeometryHandle, BrepError> {
        let [min, max] = match self.native.original_axis_bounds(shape.as_str()) {
            Ok(Some(bounds)) => bounds,
            _ => {
                let mut extent: Option<[Pnt3; 2]> = None;
                for solid in self.measured_solids(shape)? {
                    let bounds = solid_bounding_box(&self.native.body, solid).map_err(|error| map_err(&error))?;
                    extent = Some(extent.map_or([bounds.min, bounds.max], |[min, max]| [
                        Pnt3::new(min.x.min(bounds.min.x), min.y.min(bounds.min.y), min.z.min(bounds.min.z)),
                        Pnt3::new(max.x.max(bounds.max.x), max.y.max(bounds.max.y), max.z.max(bounds.max.z)),
                    ]));
                }
                extent.ok_or_else(|| BrepError::InvalidInput("the shape has no extent".into()))?
            }
        };
        let corners = [
            evec(min),
            evec(Pnt3::new(max.x, min.y, min.z)),
            evec(Pnt3::new(max.x, max.y, min.z)),
            evec(Pnt3::new(min.x, max.y, min.z)),
            evec(Pnt3::new(min.x, min.y, max.z)),
            evec(Pnt3::new(max.x, min.y, max.z)),
            evec(max),
            evec(Pnt3::new(min.x, max.y, max.z)),
        ];
        self.convex_hull_sync(&corners)
    }
    pub fn closest_point_sync(&self, shape: &GeometryHandle, point: EVec3) -> Result<ClosestPoint, BrepError> {
        let vertex = |id| {
            let position = self.native.body.vertices.get(id).ok_or_else(|| BrepError::InvalidInput("missing vertex".into()))?.position;
            Ok(ClosestPoint { distance: (position - pnt(point)).norm(), point: evec(position), parameter: None, uv: None })
        };
        let edge = |id| {
            let edge = self.native.body.edges.get(id).ok_or_else(|| BrepError::InvalidInput("missing edge".into()))?;
            let curve = self.native.body.curves3.get(edge.curve).ok_or_else(|| BrepError::InvalidInput("missing edge curve".into()))?;
            let closest = curve_closest_parameter_fn(curve, edge.range, pnt(point), 1e-9);
            Ok(ClosestPoint { distance: closest.distance, point: evec(closest.point), parameter: Some(closest.t), uv: None })
        };
        match self.native.entity(shape)? {
            Entity::Vertex(id) => vertex(*id),
            Entity::Edge(id) => edge(*id),
            Entity::Curve(_, _) => {
                let (t, p, d) = self.curve_closest_parameter_sync(shape, point)?;
                Ok(ClosestPoint { distance: d, point: p, parameter: Some(t), uv: None })
            }
            Entity::Surface(_, _) => {
                let (u, v, p, d) = self.surface_closest_uv_sync(shape, point)?;
                Ok(ClosestPoint { distance: d, point: p, parameter: None, uv: Some([u, v]) })
            }
            Entity::Solid(id, _) => {
                let (p, d) = closest_point_on_solid(&self.native.body, *id, pnt(point)).map_err(|error| map_err(&error))?;
                Ok(ClosestPoint { distance: d, point: evec(p), parameter: None, uv: None })
            }
            entity => {
                let reach = self.native.body.reachable_from(&entity_roots(entity));
                let mut best: Option<ClosestPoint> = None;
                let mut consider = |candidate: ClosestPoint| {
                    if best.as_ref().is_none_or(|best| candidate.distance < best.distance) { best = Some(candidate); }
                };
                let mut faces: Vec<_> = reach.faces.into_iter().collect();
                faces.sort_by_key(|id| id.raw_index());
                for face in &faces {
                    let (position, distance) = closest_point_on_face(&self.native.body, *face, pnt(point)).map_err(|error| map_err(&error))?;
                    consider(ClosestPoint { distance, point: evec(position), parameter: None, uv: None });
                }
                if faces.is_empty() {
                    let mut edges: Vec<_> = reach.edges.into_iter().collect();
                    edges.sort_by_key(|id| id.raw_index());
                    for id in edges { consider(edge(id)?); }
                    let mut vertices: Vec<_> = reach.vertices.into_iter().collect();
                    vertices.sort_by_key(|id| id.raw_index());
                    for id in vertices { consider(vertex(id)?); }
                }
                best.ok_or_else(|| BrepError::InvalidInput("shape has no closest-point support".into()))
            }
        }
    }
    pub fn validate_sync(&self, shape: &GeometryHandle) -> Result<String, BrepError> {
        let validity = self.validity_sync(shape)?;
        let report = semio_framework_pack_json::object([
            ("ok".into(), semio_framework_pack_json::Value::Bool(validity.ok)),
            ("issueCount".into(), semio_framework_pack_json::Value::from(validity.issues.len() as u64)),
            ("issues".into(), semio_framework_pack_json::Value::Array(validity.issues.iter().map(|issue| semio_framework_pack_json::object([
                ("entity".into(), semio_framework_pack_json::Value::String(issue.entity.clone())),
                ("code".into(), semio_framework_pack_json::Value::String(issue.code.clone())),
                ("message".into(), semio_framework_pack_json::Value::String(issue.message.clone())),
            ])).collect())),
        ]);
        Ok(semio_framework_pack_json::to_string(&report))
    }
    pub fn face_from_wire_sync(&mut self, wire: &GeometryHandle) -> Result<GeometryHandle, BrepError> {
        self.boundary_face_sync(wire, false)
    }
    pub fn sew_faces_sync(&mut self, faces: &[GeometryHandle], tolerance: f64) -> Result<GeometryHandle, BrepError> {
        let mut fids = Vec::new();
        for f in faces {
            fids.push(self.native.face_id(f)?);
        }
        let mut rec = OpRecorder::new();
        let solid = sew_faces(&mut self.native.body, &fids, tolerance, &mut rec).map_err(|error| map_err(&error))?;
        Ok(self.native.register_solid(solid))
    }
    pub fn heal_solid_sync(&mut self, shape: &GeometryHandle, tolerance: f64) -> Result<GeometryHandle, BrepError> {
        let solid = self.native.solid_id(shape)?;
        let mut rec = OpRecorder::new();
        let report = heal_solid(&mut self.native.body, solid, tolerance, &mut rec).map_err(|error| map_err(&error))?;
        if report.total_repairs() != 0 { self.native.invalidate_solid_primitive(shape.as_str()); }
        Ok(shape.clone())
    }
    pub fn planar_face_from_wire_sync(&mut self, wire: &GeometryHandle) -> Result<GeometryHandle, BrepError> {
        self.boundary_face_sync(wire, true)
    }
}
// #endregion 🔖️SyncApi
