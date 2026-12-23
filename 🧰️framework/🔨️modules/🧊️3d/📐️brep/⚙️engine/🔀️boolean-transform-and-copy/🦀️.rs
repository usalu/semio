//! 🔀️ Boolean, transform and copy: the synchronous fuse, cut, boolean and boolean job steps, the intersection, the transforms and the shape copy. See [`super`].

use super::*;
use semio_framework_3d_brep_boolean::model_tolerance;
use semio_framework_3d_brep_construction::transform::require_representable_curve;

// #region 🔖️SyncApi
impl Brep {
    /// 🔗️ The solid a boolean operand stands for: a solid itself, or the union of a compound's members.
    fn operand_solid(&mut self, shape: &GeometryHandle, rec: &mut OpRecorder) -> Result<SolidId, BrepError> {
        let members = match self.native.entity(shape)? {
            Entity::Solid(id, _) => return Ok(*id),
            Entity::Compound(members, _) => members.clone(),
            _ => return Err(BrepError::InvalidInput(format!("{} is not a solid or a compound of solids", shape.as_str()))),
        };
        let mut members = members.into_iter();
        let mut fused = members.next().ok_or_else(|| BrepError::InvalidInput(format!("{} is an empty compound", shape.as_str())))?;
        for member in members {
            let tol = model_tolerance(&self.native.body, &[fused, member]).map_err(|error| map_err(&error))?;
            fused = boolean_solid(&mut self.native.body, fused, member, BooleanOp::Unite, tol, rec).map_err(|error| map_err(&error))?;
        }
        Ok(fused)
    }
    pub fn fuse_sync(&mut self, a: &GeometryHandle, b: &GeometryHandle) -> Result<GeometryHandle, BrepError> {
        self.boolean_sync(a, b, BooleanOp::Unite)
    }
    pub fn cut_sync(&mut self, a: &GeometryHandle, b: &GeometryHandle) -> Result<GeometryHandle, BrepError> {
        self.boolean_sync(a, b, BooleanOp::Cut)
    }

    /// 🔀️ The one-shot set operation, over the SAME road [`Brep::boolean_job_sync`] takes — so a
    /// caller that cannot afford a job and a caller that drives one cannot diverge.
    pub fn boolean_sync(&mut self, a: &GeometryHandle, b: &GeometryHandle, op: BooleanOp) -> Result<GeometryHandle, BrepError> {
        if self.is_sheet(a) || self.is_sheet(b) {
            return self.boolean_noticed_sync(a, b, op).map(|noticed| noticed.value);
        }
        match self.boolean_job_sync(a, b, op)? {
            BrepBooleanAdmission::Answered(handle) => Ok(handle),
            BrepBooleanAdmission::Job(mut job)=>{let solid=job.job.run_to_completion(&mut self.native.body,&mut job.rec).map_err(|error|map_err(&error))?;Ok(self.native.register_solid(solid))},
        }
    }

    fn is_sheet(&self, shape: &GeometryHandle) -> bool {
        matches!(self.native.entity(shape), Ok(Entity::Face(_) | Entity::Shell(_)))
    }

    /// 🔀️ The operator's boolean, on the same operation job the editor steps: the result and what was adjusted.
    pub fn boolean_noticed_sync(&mut self, a: &GeometryHandle, b: &GeometryHandle, op: BooleanOp) -> Result<semio_framework_diagnostic::notice::Noticed<GeometryHandle>, BrepError> {
        let (a, b) = (a.clone(), b.clone());
        let noticed = self.run_operation_noticed_sync(match op {
            BooleanOp::Unite => BrepOperation::Fuse { a, b },
            BooleanOp::Cut => BrepOperation::Cut { a, b },
            BooleanOp::Intersect => BrepOperation::Intersect { a, b },
        })?;
        let value = noticed.value.into_iter().next().ok_or_else(|| BrepError::Operation("boolean produced no result".into()))?;
        Ok(semio_framework_diagnostic::notice::Noticed { value, notices: noticed.notices })
    }

    /// ⏱️ A resumable, budgetable boolean of `a` and `b` — the interactive twin of
    /// [`Brep::cut_sync`]/[`Brep::fuse_sync`]/[`Brep::intersect_sync`], and the exact analogue of
    /// [`Brep::tessellate_job_sync`]. The microsecond-cheap fast paths are taken here and answer
    /// immediately; everything else comes back as a job the caller drives with
    /// [`Brep::step_boolean_job_sync`] so no single call outruns an interactive step ceiling
    /// (ticket `26/09/09/PROCEDURAL-3D-END-TO-END`). A compound operand is united during admission.
    /// The tolerance is relative to the operands' size ([`model_tolerance`]).
    pub fn boolean_job_sync(&mut self, a: &GeometryHandle, b: &GeometryHandle, op: BooleanOp) -> Result<BrepBooleanAdmission, BrepError> {
        let mut rec = OpRecorder::new();
        let sa = self.operand_solid(a, &mut rec)?;
        let sb = self.operand_solid(b, &mut rec)?;
        let tol = model_tolerance(&self.native.body, &[sa, sb]).map_err(|error| map_err(&error))?;
        match boolean_job(&mut self.native.body, sa, sb, op, tol, &mut rec).map_err(|error| map_err(&error))? {
            BooleanAdmission::Answered(solid) => Ok(BrepBooleanAdmission::Answered(self.native.register_solid(solid))),
            BooleanAdmission::Job(job) => Ok(BrepBooleanAdmission::Job(BrepBooleanJob { job, rec })),
        }
    }

    /// ⏱️ Advances `job` by at most `budget` units against THIS kernel's topology. The job borrows
    /// nothing, so a host may retain it across turns and re-present the kernel on every step — the
    /// same contract [`Brep::tessellation_body`] states for tessellation.
    pub fn step_boolean_job_sync(&mut self,job:&mut BrepBooleanJob,cx:&mut semio_framework_job::StepContext<'_>)->Result<BrepBooleanStep,semio_framework_job::OriginalTurnFailure>{
        if cx.should_yield(){return Ok(BrepBooleanStep::Working(job.job.progress()))}
        let step=if job.job.is_funded_validation(){job.job.step(&mut self.native.body,&mut job.rec,cx)?}else{
            let budget=usize::try_from(cx.fuel_remaining()).unwrap_or(usize::MAX).max(1);
            let before=job.job.progress().units_done;
            let outcome=job.job.step_budgeted(&mut self.native.body,&mut job.rec,budget);
            cx.consume_fuel(u64::try_from(job.job.progress().units_done.saturating_sub(before)).unwrap_or(u64::MAX).max(1));
            match outcome{Ok(step)=>step,Err(error)=>return Ok(BrepBooleanStep::Failed(map_err(&error)))}
        };
        Ok(match step{
            BooleanStep::Working(progress)=>BrepBooleanStep::Working(progress),
            BooleanStep::Cancelled(progress)=>BrepBooleanStep::Cancelled(progress),
            BooleanStep::Done(solid)=>BrepBooleanStep::Ready(self.native.register_solid(solid)),
        })
    }
    pub fn intersect_sync(&mut self, a: &GeometryHandle, b: &GeometryHandle) -> Result<GeometryHandle, BrepError> {
        self.boolean_sync(a, b, BooleanOp::Intersect)
    }
    /// 🔁 Dispatches an exact affine transform to whichever geometry kind `shape` resolves to: a
    /// solid (topology deep copy, [`transform_solid`]), a shell ([`transform_shell`]), a face ([`transform_face`]), a wire
    /// ([`transform_wire`]), a compound (every member solid, into a new compound), or a bare
    /// curve/surface ([`Curve3`]/[`Surface::transformed`] directly — cheap, since neither lives in
    /// `self.native.body`). Vertex/Edge handles are refused.
    fn transform_shape_sync(&mut self, shape: &GeometryHandle, map: &Affine3) -> Result<GeometryHandle, BrepError> {
        let mut rec = OpRecorder::new();
        if let Ok(id) = self.native.solid_id(shape) {
            let out = transform_solid(&mut self.native.body, id, map, &mut rec).map_err(|error| map_err(&error))?;
            return Ok(self.native.register_solid(out));
        }
        if let Ok(Entity::Compound(members, _)) = self.native.entity(shape) {
            let members = members.clone();
            let mut out = Vec::with_capacity(members.len());
            for id in members {
                out.push(transform_solid(&mut self.native.body, id, map, &mut rec).map_err(|error| map_err(&error))?);
            }
            return Ok(self.native.register_compound(out));
        }
        if let Ok(Entity::Shell(id)) = self.native.entity(shape) {
            let id = *id;
            let out = transform_shell(&mut self.native.body, id, map, &mut rec).map_err(|error| map_err(&error))?;
            return Ok(self.native.register_shell(out));
        }
        if let Ok(id) = self.native.face_id(shape) {
            let out = transform_face(&mut self.native.body, id, map, &mut rec).map_err(|error| map_err(&error))?;
            return Ok(self.native.register_face(out));
        }
        if let Ok(wire) = self.native.wire_ref(shape) {
            let wire = wire.clone();
            let out = transform_wire(&mut self.native.body, &wire, map, &mut rec).map_err(|error| map_err(&error))?;
            return Ok(self.native.register_wire(out));
        }
        if let Ok(curve) = self.native.curve_ref(shape) {
            require_representable_curve(curve, map).map_err(|error| map_err(&error))?;
            let out = curve.transformed(map);
            return Ok(self.native.register_curve(out));
        }
        if let Ok(surface) = self.native.surface_ref(shape) {
            let out = surface.transformed(map);
            return Ok(self.native.register_surface(out));
        }
        Err(BrepError::InvalidInput(format!("{} is not a solid/compound/shell/face/wire/curve/surface", shape.as_str())))
    }
    pub fn translate_sync(&mut self, shape: &GeometryHandle, offset: EVec3) -> Result<GeometryHandle, BrepError> {
        require_finite_vector("translate offset", offset)?;
        self.transform_shape_sync(shape, &Affine3::translation(vec3(offset)))
    }
    /// 🔁 Rotates about the WORLD origin, not `shape`'s bounding-box center — the trait's `rotate`
    /// carries no explicit origin. Use [`Self::rotate_about_sync`] for rotation about an arbitrary
    /// point.
    pub fn rotate_sync(&mut self, shape: &GeometryHandle, axis: EVec3, angle: f64) -> Result<GeometryHandle, BrepError> {
        require_direction("rotate axis", axis)?;
        require_finite_scalar("rotate angle", angle)?;
        self.transform_shape_sync(shape, &Affine3::rotation_axis_angle(vec3(axis), angle))
    }
    pub fn rotate_about_sync(&mut self, shape: &GeometryHandle, origin: EVec3, axis: EVec3, angle: f64) -> Result<GeometryHandle, BrepError> {
        require_finite_vector("rotate origin", origin)?;
        require_direction("rotate axis", axis)?;
        require_finite_scalar("rotate angle", angle)?;
        self.transform_shape_sync(shape, &Affine3::rotation_about(pnt(origin), vec3(axis), angle))
    }
    pub fn scale_sync(&mut self, shape: &GeometryHandle, factor: f64, center: EVec3) -> Result<GeometryHandle, BrepError> {
        require_scale_factor("scale factor", factor)?;
        require_finite_vector("scale center", center)?;
        self.transform_shape_sync(shape, &Affine3::scaling(pnt(center), NativeVec3::new(factor, factor, factor)))
    }
    /// 📐️ Applies a finite, invertible axis scale through the kernel affine dispatcher.
    pub fn scale_axes_sync(&mut self, shape: &GeometryHandle, factors: EVec3, center: EVec3) -> Result<GeometryHandle, BrepError> {
        if factors.iter().any(|value| !value.is_finite() || *value == 0.0) || center.iter().any(|value| !value.is_finite()) { return Err(BrepError::InvalidInput("Scale factors must be finite and nonzero; the center must be finite".into())); }
        self.transform_shape_sync(shape, &Affine3::scaling(pnt(center), vec3(factors)))
    }
    pub fn mirror_sync(&mut self, shape: &GeometryHandle, origin: EVec3, normal: EVec3) -> Result<GeometryHandle, BrepError> {
        require_finite_vector("mirror origin", origin)?;
        require_direction("mirror normal", normal)?;
        self.transform_shape_sync(shape, &Affine3::mirror(pnt(origin), vec3(normal)))
    }

    /// 🔁 A solid copies via [`copy_solid`] (its dedicated identity-transform entry point); every
    /// other supported kind copies via [`Self::transform_shape_sync`] under [`Affine3::IDENTITY`].
    pub fn copy_shape_sync(&mut self, shape: &GeometryHandle) -> Result<GeometryHandle, BrepError> {
        if let Ok(id) = self.native.solid_id(shape) {
            let mut rec = OpRecorder::new();
            let out = copy_solid(&mut self.native.body, id, &mut rec).map_err(|error| map_err(&error))?;
            return Ok(self.native.register_solid(out));
        }
        self.transform_shape_sync(shape, &Affine3::IDENTITY)
    }
    /// 🔒️ Resolves unique selected edges only within the chosen solid's topology.
    pub(super) fn scoped_solid_edges(&self, solid: SolidId, edges: &[GeometryHandle]) -> Result<Vec<EdgeId>, BrepError> {
        if edges.is_empty() { return Err(BrepError::InvalidInput("Select at least one edge".into())); }
        let scope = all_edges(&self.native.body, solid);
        let mut selected = std::collections::BTreeSet::new();
        for handle in edges {
            let edge = self.native.edge_id(handle)?;
            if scope.binary_search(&edge).is_err() { return Err(BrepError::InvalidInput("Edge is not part of the selected solid".into())); }
            selected.insert(edge);
        }
        Ok(selected.into_iter().collect())
    }
}
// #endregion 🔖️SyncApi

// #region 🔖️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️compound-operands/🦀️.rs"]
mod compound_operands;

#[cfg(test)]
#[path = "../🧪️tests/🔀️booleans/🦀️.rs"]
mod boolean_laws;
// #endregion 🔖️Tests
