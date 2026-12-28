//! 🖼️ Streams an attached preview without changing the authentic typed source.

use super::{PreparedSourceCarrier, SemioBrepSnapshot, bounded_direct_glb::{DirectGlb, TrianglePlan, TriangleWork}, bounded_labels::{LabelPlan, LabelWork}, bounded_ring_census::{RingCensus, RingPlan}};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};

/// 🧵️ Holds partial geometry and the attached GLB cursor between funded turns.
#[derive(semio_framework_value::RetireOwned)]
pub struct InlineBrepPreview {
    source_address: usize,
    carrier_address: usize,
    carrier_extent: usize,
    revision: u64,
    label_work: LabelWork,
    labels: Option<LabelPlan>,
    ring_work: Option<RingCensus>,
    rings: Option<RingPlan>,
    triangle_work: Option<TriangleWork>,
    triangles: Option<TrianglePlan>,
    encoder: Option<DirectGlb>,
}

impl InlineBrepPreview {
    /// 🎟️ Binds the typed snapshot and its exact original carrier to the preview job.
    pub fn admit(
        carrier: &PreparedSourceCarrier, source: &SemioBrepSnapshot, revision: u64,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(Option<Self>, RetainedCloneProgress), ValueError> {
        let copy_bytes = std::mem::size_of::<Option<Self>>();
        let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
        if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok((None, Default::default())); }
        let bytes = carrier.carrier();
        let owner = Self {
            source_address: std::ptr::from_ref(source) as usize, carrier_address: bytes.as_ptr() as usize,
            carrier_extent: bytes.len(), revision, label_work: LabelWork::start(source, revision)?,
            labels: None, ring_work: None, rings: None, triangle_work: None, triangles: None, encoder: None,
        };
        Ok((Some(owner), RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() }))
    }

    fn authenticate(&self, carrier: &PreparedSourceCarrier, source: &SemioBrepSnapshot, revision: u64) -> Result<(), ValueError> {
        let bytes = carrier.carrier();
        if self.source_address != std::ptr::from_ref(source) as usize || self.revision != revision
            || self.carrier_address != bytes.as_ptr() as usize || self.carrier_extent != bytes.len()
        {
            return Err(ValueError::invariant("BRep geometry changed its typed source or original carrier"));
        }
        Ok(())
    }

    /// ⏭️ Advances one original stage under the same immutable snapshot and carrier.
    pub fn step(
        &mut self, carrier: &PreparedSourceCarrier, source: &SemioBrepSnapshot, revision: u64,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<RetainedCloneProgress, ValueError> {
        self.authenticate(carrier, source, revision)?;
        if let Some(encoder) = self.encoder.as_mut() {
            return encoder.step(source, revision, carrier.carrier(), effect);
        }
        if self.triangles.is_some() {
            let (encoder, progress) = DirectGlb::start(source, revision, carrier.carrier(), &mut self.triangles, effect)?;
            self.encoder = encoder;
            return Ok(progress);
        }
        if let Some(work) = self.triangle_work.as_mut() {
            if work.ready(source, revision) {
                let (triangles, progress) = work.take(source, revision, effect)?;
                self.triangles = triangles;
                return Ok(progress);
            }
            return work.step(source, revision, effect);
        }
        if self.rings.is_some() {
            let claim = carrier.claim();
            let (work, progress) = TriangleWork::start(
                source, revision, claim.unit, claim.frame, &mut self.labels, &mut self.rings, effect,
            )?;
            self.triangle_work = work;
            return Ok(progress);
        }
        if let Some(work) = self.ring_work.as_mut() {
            if work.ready() {
                let (rings, progress) = work.take(source, revision, effect)?;
                self.rings = rings;
                return Ok(progress);
            }
            return work.step(source, revision, effect);
        }
        if self.labels.is_some() {
            return admit_fixed(&mut self.ring_work, effect, || RingCensus::start(source, revision));
        }
        if self.label_work.ready() { return self.label_work.take(&mut self.labels, effect); }
        self.label_work.step(source, revision, effect)
    }

    /// ✅️ Whether the encoder produced the complete preview and attachment.
    pub fn ready(&self) -> bool { self.encoder.as_ref().is_some_and(DirectGlb::ready) }

    /// 📤️ Transfers only the complete representation bytes under the same original carrier.
    pub fn take(
        &mut self, carrier: &PreparedSourceCarrier, source: &SemioBrepSnapshot, revision: u64,
        effect: &mut RetainedAllocationEffect<'_>,
    ) -> Result<(Option<Vec<u8>>, RetainedCloneProgress), ValueError> {
        self.authenticate(carrier, source, revision)?;
        let Some(encoder) = self.encoder.as_mut() else { return Ok((None, Default::default())); };
        encoder.take(source, revision, carrier.carrier(), effect)
    }
}

fn admit_fixed<T>(
    target: &mut Option<T>, effect: &mut RetainedAllocationEffect<'_>,
    build: impl FnOnce() -> Result<T, ValueError>,
) -> Result<RetainedCloneProgress, ValueError> {
    let copy_bytes = std::mem::size_of::<Option<T>>();
    let demand = RetirementDemand { copy_bytes, depth: 1, ..Default::default() };
    if !effect.funds(demand, 1)? || !effect.performed(1)? { return Ok(Default::default()); }
    *target = Some(build()?);
    Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: copy_bytes, ..Default::default() })
}
