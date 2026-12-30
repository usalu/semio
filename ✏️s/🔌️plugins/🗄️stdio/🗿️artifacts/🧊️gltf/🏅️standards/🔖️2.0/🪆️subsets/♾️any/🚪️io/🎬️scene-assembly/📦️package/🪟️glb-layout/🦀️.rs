//! 🪟️ Walks GLB chunk headers through paid spans of one immutable package member.
use super::{intake::PackageSnapshotInput, range_read::PackageMemberRange};
use crate::standards::v2_0::subsets::any::io::import::{GlbChunkError, GlbChunkRanges, GlbLayoutCursor};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneProgress, RetirementDemand, ValueError};
use std::mem::size_of;

#[derive(Debug)]
pub enum HeaderError {
    Layout(GlbChunkError),
    Source(ValueError),
}

impl From<GlbChunkError> for HeaderError {
    fn from(error: GlbChunkError) -> Self { Self::Layout(error) }
}
impl From<ValueError> for HeaderError {
    fn from(error: ValueError) -> Self { Self::Source(error) }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase { Member, Plan, Prepare, Read, Consume, CloseRange, Parse, Complete, Closed }

/// 🗺️ Retains twelve header bytes and fixed cursor state regardless of chunk size.
pub struct PackageGlbLayout<'a> {
    source: Option<&'a PackageSnapshotInput>,
    ordinal: usize,
    span_limit: usize,
    length: usize,
    phase: Phase,
    range: Option<PackageMemberRange<'a>>,
    scan: Option<GlbLayoutCursor>,
    result: Option<GlbChunkRanges>,
    offset: usize,
    filled: usize,
    unacknowledged: usize,
    header: [u8; 12],
}

/// 🪪️ Checked payload offsets bound to the exact member that supplied the headers.
pub struct PackageGlbMemberLayout<'a> {
    source: &'a PackageSnapshotInput,
    ordinal: usize,
    layout: GlbChunkRanges,
}

/// 🧱️ The typed payloads a package scanner can lend from a validated GLB.
#[derive(Clone, Copy)]
pub enum PackageGlbPayload { Json, Bin }

impl<'a> PackageGlbMemberLayout<'a> {
    pub fn ranges(&self) -> &GlbChunkRanges { &self.layout }

    /// 🧾️ Opens a paid reader over an existing payload in this original member.
    pub fn begin_payload(&self, payload: PackageGlbPayload, span_limit: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<PackageMemberRange<'a>>, ValueError> {
        let range = match payload {
            PackageGlbPayload::Json => &self.layout.json,
            PackageGlbPayload::Bin => {
                let Some(range) = &self.layout.bin else { return Ok(None); };
                range
            }
        };
        let demand = PackageMemberRange::birth_demand();
        if !funded(effect, demand, 1, 1)? {
            return Ok(None);
        }
        paid(effect, 1, Default::default())?;
        PackageMemberRange::new(self.source, self.ordinal, range.clone(), span_limit).map(Some)
    }
}

fn fixed(copy_bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes, depth: 1, ..Default::default() }
}

fn funded(effect: &mut RetainedAllocationEffect<'_>, demand: RetirementDemand, work: u64, items: usize) -> Result<bool, ValueError> {
    Ok(effect.grant().maximum_items >= items && effect.funds(demand, work)?)
}

fn paid(effect: &mut RetainedAllocationEffect<'_>, units: u64, prior: RetainedCloneProgress) -> Result<(), ValueError> {
    if effect.performed(units).map_err(|error| error.with_retained_progress(prior))? {
        return Ok(());
    }
    Err(ValueError::invariant("GLB layout exceeded original Work").with_retained_progress(prior))
}

fn extra(demand: RetirementDemand, bytes: usize) -> RetirementDemand {
    RetirementDemand { copy_bytes: demand.copy_bytes.saturating_add(bytes), ..demand }
}

impl<'a> PackageGlbLayout<'a> {
    /// 🎟️ Starts only after admitting the fixed reader frame.
    pub fn start(source: &'a PackageSnapshotInput, ordinal: usize, span_limit: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<Self>, ValueError> {
        let demand = fixed(size_of::<Self>());
        if !funded(effect, demand, 1, 1)? {
            return Ok(None);
        }
        if span_limit == 0 {
            return Err(ValueError::invariant("GLB header span limit is zero"));
        }
        paid(effect, 1, Default::default())?;
        Ok(Some(Self {
            source: Some(source), ordinal, span_limit, length: 0, phase: Phase::Member, range: None,
            scan: None, result: None, offset: 0, filled: 0, unacknowledged: 0, header: [0; 12],
        }))
    }

    pub fn result(&self) -> Option<&GlbChunkRanges> { self.result.as_ref() }

    fn source(&self) -> Result<&'a PackageSnapshotInput, ValueError> {
        self.source.ok_or_else(|| ValueError::invariant("GLB layout source is closed"))
    }

    fn range(&mut self) -> Result<&mut PackageMemberRange<'a>, ValueError> {
        self.range.as_mut().ok_or_else(|| ValueError::invariant("GLB header range is absent"))
    }

    /// ⏱️ Drives one funding boundary, leaving an unfunded turn unchanged.
    pub fn advance(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, HeaderError> {
        let phase_copy = size_of::<Phase>();
        let mut progress = RetainedCloneProgress { copied_items: 1, ..Default::default() };
        match self.phase {
            Phase::Member => {
                let source = self.source()?;
                let (demand, work) = source.member_demand(self.ordinal)?;
                let demand = extra(demand, size_of::<usize>() + phase_copy);
                if !funded(effect, demand, work.saturating_add(1), 2)? {
                    return Ok(None);
                }
                let Some((prior, member)) = source.member(self.ordinal, effect)? else { return Ok(None); };
                paid(effect, 1, prior)?;
                if member.len() < self.header.len() {
                    return Err(GlbChunkError::HeaderTruncated.into());
                }
                self.length = member.len();
                self.phase = Phase::Plan;
                progress.copied_items = 2;
                progress.copied_bytes = demand.copy_bytes;
            }
            Phase::Plan => {
                let demand = extra(PackageMemberRange::birth_demand(), size_of::<GlbChunkRanges>() + 2 * size_of::<usize>() + phase_copy);
                if !funded(effect, demand, 1, 1)? {
                    return Ok(None);
                }
                paid(effect, 1, Default::default())?;
                let range = match &self.scan {
                    Some(scan) => scan.next_header()?,
                    None => Some(0..self.header.len()),
                };
                if let Some(range) = range {
                    self.offset = range.start;
                    self.range = Some(PackageMemberRange::new(self.source()?, self.ordinal, range, self.span_limit)?);
                    self.filled = 0;
                    self.phase = Phase::Prepare;
                } else {
                    self.result = Some(self.scan.take().ok_or_else(|| ValueError::invariant("GLB layout scan is absent"))?.finish()?);
                    self.phase = Phase::Complete;
                }
                progress.copied_bytes = demand.copy_bytes;
            }
            Phase::Prepare | Phase::Consume | Phase::CloseRange => {
                let count = self.unacknowledged;
                let phase = self.phase;
                let range = self.range()?;
                let (demand, work) = match phase {
                    Phase::Prepare => range.next_demand()?.ok_or_else(|| ValueError::invariant("GLB header range is empty"))?,
                    Phase::Consume => range.consume_demand(count)?,
                    _ => (PackageMemberRange::close_demand(), 1),
                };
                let demand = extra(demand, phase_copy);
                let items = if self.phase == Phase::CloseRange { 2 } else { 3 };
                if !funded(effect, demand, work.saturating_add(1), items)? {
                    return Ok(None);
                }
                let range = self.range()?;
                let (prior, next) = match phase {
                    Phase::Prepare => (range.prepare(effect)?, Phase::Read),
                    Phase::Consume => {
                        let prior = range.consume(count, effect)?;
                        (prior, if range.is_done() { Phase::CloseRange } else { Phase::Read })
                    }
                    _ => (range.close(effect)?, Phase::Parse),
                };
                let Some(prior) = prior else { return Ok(None); };
                paid(effect, 1, prior)?;
                self.phase = next;
                progress.copied_items += prior.copied_items;
                progress.copied_bytes = prior.copied_bytes + phase_copy;
            }
            Phase::Read => {
                let maximum = self.header.len() - self.filled;
                let addition = maximum + 2 * size_of::<usize>() + phase_copy;
                let (demand, work) = self.range()?.next_demand()?.ok_or_else(|| ValueError::invariant("GLB header has no bytes left"))?;
                if !funded(effect, extra(demand, addition), work.saturating_add(maximum as u64 + 1), 3)? {
                    return Ok(None);
                }
                let Some((prior, span)) = self.range()?.next_span(effect)? else { return Ok(None); };
                if span.len() > maximum {
                    return Err(ValueError::invariant("GLB header span exceeds scratch").with_retained_progress(prior).into());
                }
                paid(effect, span.len() as u64 + 1, prior)?;
                let end = self.filled + span.len();
                self.header[self.filled..end].copy_from_slice(span);
                self.filled = end;
                self.unacknowledged = span.len();
                self.phase = Phase::Consume;
                progress.copied_items += prior.copied_items;
                progress.copied_bytes = prior.copied_bytes + addition - maximum + span.len();
            }
            Phase::Parse => {
                let demand = fixed(size_of::<GlbLayoutCursor>() + size_of::<Option<PackageMemberRange<'a>>>() + phase_copy + self.filled);
                if !funded(effect, demand, self.filled as u64 + 1, 1)? {
                    return Ok(None);
                }
                paid(effect, self.filled as u64 + 1, Default::default())?;
                match &mut self.scan {
                    Some(scan) => { scan.accept_header(self.offset, self.header[..8].try_into().unwrap())?; }
                    None => { self.scan = Some(GlbLayoutCursor::start(self.header, self.length)?); }
                }
                self.range = None;
                self.phase = Phase::Plan;
                progress.copied_bytes = demand.copy_bytes;
            }
            Phase::Complete | Phase::Closed => return Ok(None),
        }
        Ok(Some(progress))
    }

    /// 🫱️ Moves the checked ranges with their original member binding in one funded turn.
    pub fn take_layout(&mut self, layout: &mut Option<PackageGlbMemberLayout<'a>>, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if self.phase != Phase::Complete {
            return Ok(None);
        }
        if layout.is_some() {
            return Err(ValueError::invariant("GLB layout destination is occupied"));
        }
        let demand = fixed(size_of::<Option<GlbChunkRanges>>() + size_of::<Option<PackageGlbMemberLayout<'a>>>() + size_of::<Option<&PackageSnapshotInput>>() + size_of::<Phase>());
        if !funded(effect, demand, 1, 1)? {
            return Ok(None);
        }
        paid(effect, 1, Default::default())?;
        let source = self.source()?;
        let ranges = self.result.take().ok_or_else(|| ValueError::invariant("GLB layout result is absent"))?;
        *layout = Some(PackageGlbMemberLayout { source, ordinal: self.ordinal, layout: ranges });
        self.source = None;
        self.phase = Phase::Closed;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    /// 🛑️ Releases any active range before releasing the fixed source frame.
    pub fn close(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<RetainedCloneProgress>, ValueError> {
        if let Some(range) = self.range.as_mut().filter(|range| !range.is_closed()) {
            return range.close(effect);
        }
        let demand = fixed(size_of::<Self>());
        if self.phase == Phase::Closed || !funded(effect, demand, 1, 1)? {
            return Ok(None);
        }
        paid(effect, 1, Default::default())?;
        self.source = None;
        self.range = None;
        self.scan = None;
        self.result = None;
        self.phase = Phase::Closed;
        Ok(Some(RetainedCloneProgress { copied_items: 1, copied_bytes: demand.copy_bytes, ..Default::default() }))
    }

    pub fn is_closed(&self) -> bool { self.phase == Phase::Closed }
}

#[path = "root-layout.rs"]
pub(super) mod root_layout;
