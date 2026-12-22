//! 📦️ Paid source-relative literal state for an owner of the original pages and tables.
use super::*;

/// 🧵️ Retains only literal phase data; the containing owner retains exact source and table custody.
#[derive(Clone, Copy)]
pub(crate) struct DetachedLiteralState { source_len: usize, position: usize, end: usize, width: u32, total: usize, emitted: usize, channel: u8, code: u32, depth: usize, pixel: [u8;4], pending: Option<(u32,usize)>, complete: bool, failure: Option<LiteralError>, backref: Option<u16> }

impl DetachedLiteralState {
    fn capture<const N: usize>(cursor: &PaidPagedLiteral<'_, '_, N>) -> Self { Self { source_len: cursor.source.len(), position: cursor.position, end: cursor.end, width: cursor.width, total: cursor.total, emitted: cursor.emitted, channel: cursor.channel, code: cursor.code, depth: cursor.depth, pixel: cursor.pixel, pending: cursor.pending, complete: cursor.complete, failure: cursor.failure, backref: cursor.backref } }
    fn bind<'s, 't, const N: usize>(self, source: &'s PagedBytes<N>, trees: [&'t dyn PrefixTable;5]) -> PaidPagedLiteral<'s,'t,N> { PaidPagedLiteral { source, trees, position: self.position, end: self.end, width: self.width, total: self.total, emitted: self.emitted, channel: self.channel, code: self.code, depth: self.depth, pixel: self.pixel, pending: self.pending, complete: self.complete, failure: self.failure, backref: self.backref } }
    /// 🎟️ Pays literal admission and saves its source-relative initial state.
    pub(crate) fn admit<const N: usize>(source: &PagedBytes<N>, start: usize, end: usize, trees: [&dyn PrefixTable;5], width: u32, height: u32, maximum_pixels: usize, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self,RetainedCloneProgress)>,LiteralError>,ValueError> {
        if cancelled { return Ok(Err(LiteralError::Cancelled)); }
        let bytes = size_of::<Self>() + size_of::<PaidPagedLiteral<'_, '_, N>>(); let grant = effect.grant();
        if grant.maximum_items < 2 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 2 || !effect.performed(1)? { return Ok(Ok(None)); }
        let nested = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - size_of::<Self>(), ..grant };
        match PaidPagedLiteral::admit(source,start,end,trees,width,height,maximum_pixels,false,&mut effect.nested(nested))? {
            Ok(Some((cursor,mut progress))) => { if !progress.fits(nested) { return Err(ValueError::invariant("VP8L literal admission receipt exceeded grant").with_retained_progress(progress)); } progress.copied_items += 1; progress.copied_bytes += size_of::<Self>(); Ok(Ok(Some((Self::capture(&cursor),progress)))) },
            Ok(None) => Err(ValueError::invariant("funded VP8L literal admission stalled")), Err(error) => Ok(Err(error)),
        }
    }
    pub(crate) fn complete(&self) -> bool { self.complete }
    pub(crate) fn frontier(&self) -> (usize,usize,u8,u32,usize,bool,bool) { (self.position,self.emitted,self.channel,self.code,self.depth,self.pending.is_some(),self.complete) }
    pub(crate) fn backreference(&self) -> Option<(u16,usize,usize)> { self.backref.map(|symbol| (symbol,self.position,self.emitted)) }
    /// 📏️ Quotes the original literal turn and the bounded detached snapshot.
    pub(crate) fn demand<const N: usize>(&self, source: &PagedBytes<N>, trees: [&dyn PrefixTable;5]) -> Result<(RetirementDemand,u64,usize),ValueError> {
        if source.len() != self.source_len { return Err(ValueError::invariant("VP8L literal source changed")); }
        if self.complete || self.failure.is_some() { return Ok((Default::default(),0,0)); }
        let (child,work,items) = self.bind(source,trees).next_demand()?; let own = 2 * size_of::<Self>() + size_of::<PaidPagedLiteral<'_, '_, N>>();
        Ok((RetirementDemand { copy_bytes: child.copy_bytes.checked_add(own).ok_or_else(|| ValueError::invariant("VP8L literal snapshot copy overflow"))?, ..child }, work.checked_add(1).ok_or_else(|| ValueError::invariant("VP8L literal snapshot work overflow"))?, items.checked_add(1).ok_or_else(|| ValueError::invariant("VP8L literal snapshot item overflow"))?))
    }
    /// ▶️ Pays one original literal turn and records its new detached state.
    pub(crate) fn advance<const N: usize>(&mut self, source: &PagedBytes<N>, trees: [&dyn PrefixTable;5], cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<LiteralTurn>,LiteralError>,ValueError> {
        if cancelled { return Ok(Err(LiteralError::Cancelled)); } if self.complete || self.failure.is_some() { return Ok(Ok(None)); }
        let (demand,work,items)=self.demand(source,trees)?; let grant=effect.grant();
        if grant.maximum_items < items || !retained_clone_grant_admits(grant,demand) || effect.remaining_work_units()? < work || !effect.performed(1)? { return Ok(Ok(None)); }
        let own=2 * size_of::<Self>() + size_of::<PaidPagedLiteral<'_, '_, N>>(); let nested=RetainedCloneGrant{maximum_items:grant.maximum_items-1,maximum_copy_bytes:grant.maximum_copy_bytes-own,..grant}; let mut cursor=self.bind(source,trees);
        let mut turn=match cursor.advance(false,&mut effect.nested(nested))? { Ok(Some(turn))=>turn, Ok(None)=>return Err(ValueError::invariant("funded VP8L literal turn stalled")), Err(error)=>return Ok(Err(error)) };
        let fits=turn.progress.fits(nested); turn.progress.copied_items+=1; turn.progress.copied_bytes+=own;
        if !fits { return Err(ValueError::invariant("VP8L literal receipt exceeded grant").with_retained_progress(turn.progress)); }
        *self=Self::capture(&cursor); Ok(Ok(Some(turn)))
    }
}

#[cfg(test)]
#[path = "🧪️detached-literal.rs"]
mod tests;
