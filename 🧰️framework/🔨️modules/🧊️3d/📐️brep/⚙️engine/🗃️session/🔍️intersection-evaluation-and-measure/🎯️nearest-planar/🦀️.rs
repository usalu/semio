//! 🎟️ Retained nearest-point traversal bound to its original live topology.

use super::*;
use semio_framework_3d_brep_queries::mass_properties::{SeparationJob, SeparationOperand};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress as Progress, RetirementDemand};

enum ClosestCursor {
    Face(analysis::PlanarClosest),
    Solid(analysis::SolidClosest),
    General { search: Option<Box<SeparationJob>>, held: usize },
}

const SEPARATION_PAIRS_PER_TURN: usize = 16;

/// 🎯️ Holds a projection cursor and its exact engine and topology revision.
pub struct PlanarClosestJob {
    owner: usize,
    revision: u64,
    cursor: ClosestCursor,
}

impl PlanarClosestJob {
    /// 🌐️ Whether this is a general distance search, which owns heap tables.
    pub fn is_search(&self) -> bool {
        matches!(self.cursor, ClosestCursor::General { .. })
    }

    /// 📈️ The share of the search behind it.
    pub fn search_progress(&self) -> f32 {
        match &self.cursor { ClosestCursor::General { search: Some(search), .. } => search.progress(), _ => 0.0 }
    }

    /// 🎟️ The most the search can reallocate in its next turn.
    pub fn search_growth_bytes(&self) -> usize {
        match &self.cursor { ClosestCursor::General { search: Some(search), .. } => search.growth_bytes(), _ => 0 }
    }

    /// 🧾️ The heap bytes the observed turns still hold.
    pub fn held_bytes(&self) -> usize {
        match &self.cursor { ClosestCursor::General { held, .. } => *held, _ => 0 }
    }

    /// 🧾️ Records what one observed turn requested and released.
    pub fn record_heap(&mut self, requested: usize, released: usize) {
        if let ClosestCursor::General { held, .. } = &mut self.cursor {
            *held = held.saturating_add(requested).saturating_sub(released);
        }
    }

    /// ♻️ Frees the tables of an unfinished search.
    pub fn release_search(&mut self) {
        if let ClosestCursor::General { search, held } = &mut self.cursor {
            *search = None;
            *held = 0;
        }
    }
}

fn solid_closest_source(entity:&Entity)->Option<analysis::PlanarMeasureSource>{
    match entity {
        Entity::Solid(id,Some(SolidProvenance::PlanarBoundary(_) | SolidProvenance::Orthogonal(_)))=>Some(analysis::PlanarMeasureSource::Solid(*id)),
        Entity::Compound(roots,_)=>analysis::PlanarMeasureSource::compound(roots),
        _=>None,
    }
}

impl BrepSession {
    /// 🪪️ Admits the original boundary cursor when fixed analytic projection does not apply.
    pub fn plan_planar_closest(&self, handle: &str, target: EVec3) -> Result<Option<PlanarClosestJob>, ValueError> {
        if !target.iter().all(|value| value.is_finite()) {
            return Err(ValueError::literal(ValueRefusalKind::InvalidValue, "closest point requires finite coordinates"));
        }
        let entity=self.native.original_query_entity(handle)?;
        if let Entity::Face(id)=entity {
            if self.conic_face_preview_source(*id).is_some(){return Ok(None);}
            return Ok(Some(self.closest_job(ClosestCursor::Face(analysis::PlanarClosest::new(*id,pnt(target))))));
        }
        Ok(solid_closest_source(entity).map(|source|self.closest_job(ClosestCursor::Solid(analysis::SolidClosest::new(source,pnt(target))))))
    }

    /// 🧭️ Opens a retained vertex or linear projection when one source is an authored face.
    pub fn plan_face_distance(&self, a: &str, b: &str) -> Result<Option<(PlanarClosestJob, bool)>, ValueError> {
        let (id, other, source, face_at_b) = match (self.native.original_query_entity(a)?, self.native.original_query_entity(b)?) {
            (Entity::Face(id), other) => (*id, other, b, false),
            (other, Entity::Face(id)) => (*id, other, a, true),
            _ => return Ok(None),
        };
        let surface = self.native.body.faces.get(id).and_then(|face| self.native.body.surfaces.get(face.surface));
        if !matches!(surface, Some(Surface::Plane { .. })) && !(matches!(surface, Some(Surface::Sphere { .. })) && matches!(other, Entity::Vertex(_))) {
            return Ok(None);
        }
        let cursor = match other {
            Entity::Vertex(vertex) if self.conic_face_preview_source(id).is_none() => {
                let point = self.native.body.vertices.get(*vertex).ok_or_else(|| ValueError::invariant("live distance vertex is missing"))?.position;
                analysis::PlanarClosest::from_vertex(id, point)
            }
            Entity::Curve(..) | Entity::Edge(..) => analysis::PlanarClosest::from_line(id, self.native.original_intersection_curve(source)?)?,
            _ => return Ok(None),
        };
        Ok(Some((self.closest_job(ClosestCursor::Face(cursor)), face_at_b)))
    }

    fn separation_operand(&self, handle: &str) -> Result<SeparationOperand, ValueError> {
        let body = &self.native.body;
        Ok(match self.native.original_query_entity(handle)? {
            Entity::Curve(..) => {
                let (curve, trim) = self.native.original_intersection_curve(handle)?;
                SeparationOperand { curves: vec![(curve.clone(), trim.unwrap_or_else(|| curve.domain()))], ..Default::default() }
            }
            Entity::Surface(..) => return Err(ValueError::literal(ValueRefusalKind::UnsupportedOwner, "distance needs a shape with an extent, not a bare surface")),
            _ => {
                let scope = self.shape_scope(&GeometryHandle(handle.to_string())).map_err(|_| ValueError::literal(ValueRefusalKind::UnsupportedOwner, "distance needs a live shape"))?;
                analysis::separation_operand(body, &scope).map_err(|_| ValueError::invariant("live distance topology is missing"))?
            }
        })
    }

    /// 🌐️ Opens the stepped distance search between any two shapes with an extent; its tables are built by the first turn.
    pub fn plan_general_distance(&self) -> PlanarClosestJob {
        self.closest_job(ClosestCursor::General { search: None, held: 0 })
    }

    /// ⏱️ Builds the search of `a` and `b` or examines its next cell pairs; the search is freed by the turn that answers.
    pub fn step_distance_search(&self, a: &str, b: &str, job: &mut PlanarClosestJob) -> Result<Option<analysis::PlanarClosestOutput>, ValueError> {
        if job.owner != std::ptr::from_ref(self) as usize || job.revision != self.native.shape_mutation_revision {
            return Err(ValueError::invariant("original distance source changed"));
        }
        let ClosestCursor::General { search, .. } = &mut job.cursor else { return Err(ValueError::invariant("distance turn without a search")) };
        let failed = |_| ValueError::literal(ValueRefusalKind::InvalidValue, "distance search failed on this geometry");
        let Some(running) = search.as_mut() else {
            *search = Some(Box::new(SeparationJob::new(&self.native.body, self.separation_operand(a)?, self.separation_operand(b)?).map_err(failed)?));
            return Ok(None);
        };
        let Some(found) = running.step(&self.native.body, SEPARATION_PAIRS_PER_TURN).map_err(failed)? else { return Ok(None) };
        job.release_search();
        Ok(Some(if found.converged() { analysis::PlanarClosestOutput::Distance(found.upper) } else { analysis::PlanarClosestOutput::Bounded { lower: found.lower, upper: found.upper } }))
    }

    fn closest_job(&self, cursor: ClosestCursor) -> PlanarClosestJob {
        PlanarClosestJob { owner: std::ptr::from_ref(self) as usize, revision: self.native.shape_mutation_revision, cursor }
    }

    /// 📏️ Quotes the next bounded read from the same live topology and shape revision.
    pub fn planar_closest_demand(&self, handle: &str, job: &PlanarClosestJob) -> Result<RetirementDemand, ValueError> {
        if job.owner != std::ptr::from_ref(self) as usize || job.revision != self.native.shape_mutation_revision {
            return Err(ValueError::invariant("original closest point source changed"));
        }
        let entity=self.native.original_query_entity(handle)?;
        if job.is_search() {
            return Ok(RetirementDemand { depth: self.native.tessellation_source_depth_demand(handle).unwrap_or(1).max(1), ..Default::default() });
        }
        let mut demand=match &job.cursor {
            ClosestCursor::Face(cursor) if matches!(entity,Entity::Face(id) if *id==cursor.source())=>cursor.next_demand(&self.native.body)?,
            ClosestCursor::Solid(cursor) if solid_closest_source(entity)==Some(cursor.source())=>cursor.next_demand(&self.native.body)?,
            _=>return Err(ValueError::invariant("original closest point source changed")),
        };
        demand.depth = demand.depth.max(self.native.tessellation_source_depth_demand(handle)?);
        Ok(demand)
    }

    /// ⏱️ Advances one original boundary cursor step using the caller's grant.
    pub fn step_planar_closest(&self, handle: &str, job: &mut PlanarClosestJob, effect: &mut RetainedAllocationEffect<'_>)
        -> Result<(Option<analysis::PlanarClosestOutput>, Progress), ValueError>
    {
        analysis::advance_measure(self.planar_closest_demand(handle, job)?, effect, || match &mut job.cursor {
            ClosestCursor::Face(cursor)=>cursor.advance(&self.native.body),
            ClosestCursor::Solid(cursor)=>cursor.step(&self.native.body).map(|point|point.map(analysis::PlanarClosestOutput::Point)),
            ClosestCursor::General { .. }=>Err(ValueError::invariant("a distance search steps through step_distance_search")),
        })
    }
}
