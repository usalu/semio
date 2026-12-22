//! 📦️ Detached paid backreference state for an owner holding the original source and table.
use super::{BackrefCommand, BackrefError, BackrefState, BackrefTurn, extra_bits, map_distance, prefix_value};
use crate::huffman::PrefixTable;
use semio_framework_value::{ByteReadSource, RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetirementDemand, ValueError, paged::PagedBytes, retained_clone::retained_clone_grant_admits};
use std::mem::size_of;

/// 🧵️ Holds only offsets and decoding state; the containing owner retains source custody.
pub(crate) struct PaidBackrefState { state: BackrefState, pending: Option<(u32, usize)> }

impl PaidBackrefState {
    /// 🎟️ Creates a state only for a valid stopped literal and completed distance tree.
    pub(crate) fn admit<const N: usize>(source: &PagedBytes<N>, tree: &dyn PrefixTable, symbol: u16, start: usize, end: usize, width: u32, written: usize, total: usize, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<(Self, RetainedCloneProgress)>, BackrefError>, ValueError> {
        if cancelled { return Ok(Err(BackrefError::Cancelled)); }
        if !(256..280).contains(&symbol) || width == 0 || width > 16384 || written == 0 || written > total || start > end || source.len().checked_mul(8).is_none_or(|bits| end > bits) { return Ok(Err(BackrefError::Bounds)); }
        if !tree.ready() || tree.alphabet_size() != 40 || tree.active_symbols() == 0 { return Ok(Err(BackrefError::DistanceTree)); }
        let bytes = size_of::<Self>(); let grant = effect.grant();
        if grant.maximum_items < 1 || grant.maximum_copy_bytes < bytes || grant.maximum_depth < 1 || effect.remaining_work_units()? < 1 || !effect.performed(1)? { return Ok(Ok(None)); }
        let prefix = symbol - 256; let width_bits = extra_bits(prefix);
        let state = BackrefState { position: start, end, width, written, total, length: if width_bits == 0 { prefix_value(prefix, 0) } else { 0 }, distance_code: 0, mode: if width_bits == 0 { 1 } else { 0 }, width_bits, used: 0, extra: 0, prefix, code: 0, depth: 0, outcome: None };
        Ok(Ok(Some((Self { state, pending: None }, RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() }))))
    }
    pub(crate) fn outcome(&self) -> Option<Result<BackrefCommand, BackrefError>> { self.state.outcome }
    pub(crate) fn frontier(&self) -> (usize, u8, usize, bool) { (self.state.position, self.state.mode, self.state.depth, self.pending.is_some()) }
    /// 📏️ Separately quotes an original byte or canonical table lookup.
    pub(crate) fn demand<const N: usize>(&self, source: &PagedBytes<N>, tree: &dyn PrefixTable) -> Result<(RetirementDemand, u64, usize), ValueError> {
        if self.state.outcome.is_some() { return Ok((Default::default(), 0, 0)); }
        let bytes = size_of::<Self>();
        if let Some((code, depth)) = self.pending {
            let (d, work, items) = tree.prefix_demand(code, depth)?;
            return Ok((RetirementDemand { copy_bytes: bytes.checked_add(d.copy_bytes).ok_or_else(|| ValueError::invariant("VP8L backreference copy overflow"))?, depth: d.depth.max(1), ..d }, work.checked_add(1).ok_or_else(|| ValueError::invariant("VP8L backreference work overflow"))?, items.checked_add(1).ok_or_else(|| ValueError::invariant("VP8L backreference item overflow"))?));
        }
        let state = &self.state;
        let reads = state.mode != 3 && !(state.mode == 1 && tree.single_symbol().is_some()) && state.position < state.end;
        if reads {
            let index = state.position / 8;
            let work = source.retained_bytes().get_source_work_demand(index)?.checked_add(1).ok_or_else(|| ValueError::invariant("VP8L backreference source work overflow"))?;
            return Ok((RetirementDemand { copy_bytes: bytes, depth: source.byte_read_depth(index)?.max(1), ..Default::default() }, work, 1));
        }
        Ok((RetirementDemand { copy_bytes: bytes, depth: 1, ..Default::default() }, 1, 1))
    }
    /// ▶️ Pays one source read, table lookup, or command validation.
    pub(crate) fn advance<const N: usize>(&mut self, source: &PagedBytes<N>, tree: &dyn PrefixTable, cancelled: bool, effect: &mut RetainedAllocationEffect<'_>) -> Result<Result<Option<BackrefTurn>, BackrefError>, ValueError> {
        if cancelled { return Ok(Err(BackrefError::Cancelled)); }
        if self.state.outcome.is_some() { return Ok(Ok(None)); }
        let (demand, work, items) = self.demand(source, tree)?; let grant = effect.grant();
        if grant.maximum_items < items || !retained_clone_grant_admits(grant, demand) || effect.remaining_work_units()? < work { return Ok(Ok(None)); }
        let bytes = size_of::<Self>(); let mut progress = RetainedCloneProgress { copied_items: 1, copied_bytes: bytes, ..Default::default() };
        if let Some((code, depth)) = self.pending {
            if !effect.performed(1)? { return Ok(Ok(None)); }
            let nested = RetainedCloneGrant { maximum_items: grant.maximum_items - 1, maximum_copy_bytes: grant.maximum_copy_bytes - bytes, ..grant };
            let (symbol, paid) = tree.prefix_paid(code, depth, &mut effect.nested(nested))?.ok_or_else(|| ValueError::invariant("funded VP8L backreference prefix stalled"))?;
            if !paid.fits(nested) { return Err(ValueError::invariant("VP8L backreference receipt exceeded grant").with_retained_progress(paid)); }
            progress.copied_items += paid.copied_items; progress.copied_bytes += paid.copied_bytes; progress.retained_capacity_bytes += paid.retained_capacity_bytes; progress.released_bytes += paid.released_bytes;
            self.pending = None; self.state.code = code; self.state.depth = depth;
            if let Some(symbol) = symbol { self.state.distance_prefix(symbol); } else if depth == 15 { self.state.outcome = Some(Err(BackrefError::InvalidCode)); }
        } else {
            if !effect.performed(work)? { return Ok(Ok(None)); }
            let state = &mut self.state;
            if state.mode == 3 {
                let distance = map_distance(state.distance_code, state.width); let length = state.length as usize;
                state.outcome = Some(if distance > state.written { Err(BackrefError::Distance) } else if length > state.total - state.written { Err(BackrefError::OutputLimit) } else { Ok(BackrefCommand { length, distance, end_bit: state.position }) });
            } else if state.mode == 1 && tree.single_symbol().is_some() {
                state.distance_prefix(tree.single_symbol().unwrap());
            } else if state.position == state.end {
                state.outcome = Some(Err(BackrefError::Truncated));
            } else {
                let byte = source.byte_at(state.position / 8).ok_or_else(|| ValueError::invariant("VP8L backreference source changed"))?; let bit = (byte >> (state.position % 8)) & 1; state.position += 1;
                if state.mode == 1 { self.pending = Some(((state.code << 1) | u32::from(bit), state.depth + 1)); }
                else { state.extra |= u32::from(bit) << state.used; state.used += 1; if state.used == state.width_bits { if state.mode == 0 { state.length = prefix_value(state.prefix, state.extra); state.mode = 1; } else { state.distance_code = prefix_value(state.prefix, state.extra); state.mode = 3; } state.used = 0; state.extra = 0; } }
            }
        }
        Ok(Ok(Some(BackrefTurn { progress, outcome: self.state.outcome })))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_value::retained_clone::AuthoringWallet;
    struct Distance;
    impl PrefixTable for Distance {
        fn ready(&self) -> bool { true }
        fn alphabet_size(&self) -> usize { 40 }
        fn active_symbols(&self) -> usize { 1 }
        fn single_symbol(&self) -> Option<u16> { Some(1) }
        fn prefix_demand(&self, _: u32, _: usize) -> Result<(RetirementDemand, u64, usize), ValueError> { Ok((Default::default(), 0, 0)) }
        fn prefix_paid(&self, _: u32, _: usize, _: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Option<u16>, RetainedCloneProgress)>, ValueError> { unreachable!() }
    }
    #[test]
    fn paid_backreference_matches_neutral_overlap() {
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️backref.json")).unwrap();
        let case = &fixture["overlap"]; let hex = case["payload_hex"].as_str().unwrap();
        let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect();
        let mut source = PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 8192, maximum_depth: 64 };
        let mut wallet = AuthoringWallet::new(grant, 4096);
        {
            let (mut cursor, _) = wallet.run(grant, 1, |effect| PaidBackrefState::admit(&source, &Distance, case["green_symbol"].as_u64().unwrap() as u16, case["backref_start"].as_u64().unwrap() as usize, case["end_bit"].as_u64().unwrap() as usize, case["width"].as_u64().unwrap() as u32, case["written"].as_u64().unwrap() as usize, case["total"].as_u64().unwrap() as usize, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            while cursor.outcome().is_none() {
                let (_, work, items) = cursor.demand(&source, &Distance).unwrap(); assert!(work <= 64);
                let before = cursor.frontier(); let denied = RetainedCloneGrant { maximum_items: items - 1, ..grant };
                assert!(wallet.run(denied, work, |effect| cursor.advance(&source, &Distance, false, effect)).unwrap().unwrap().output.unwrap().unwrap().is_none()); assert_eq!(cursor.frontier(), before);
                wallet.run(grant, work, |effect| cursor.advance(&source, &Distance, false, effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            }
            let command = cursor.outcome().unwrap().unwrap();
            assert_eq!((command.length, command.distance, command.end_bit), (case["length"].as_u64().unwrap() as usize, case["distance"].as_u64().unwrap() as usize, case["end_bit"].as_u64().unwrap() as usize));
        }
        while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
    }

    #[test]
    fn paid_extra_bits_follow_neutral_prefix_vectors() {
        struct LongDistance;
        impl PrefixTable for LongDistance {
            fn ready(&self) -> bool { true } fn alphabet_size(&self) -> usize { 40 } fn active_symbols(&self) -> usize { 1 } fn single_symbol(&self) -> Option<u16> { Some(39) }
            fn prefix_demand(&self, _: u32, _: usize) -> Result<(RetirementDemand,u64,usize),ValueError> { Ok((Default::default(),0,0)) }
            fn prefix_paid(&self, _: u32, _: usize, _: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Option<u16>,RetainedCloneProgress)>,ValueError> { unreachable!() }
        }
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️backref.json")).unwrap();
        let mut source = PagedBytes::<8192>::try_from_slice(&[255,255,255,15]).unwrap();
        let grant = RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 8192, maximum_depth: 64 }; let mut wallet = AuthoringWallet::new(grant,4096);
        {
            let written = fixture["prefix"][3]["value"].as_u64().unwrap() as usize - 120;
            let length = fixture["prefix"][2]["value"].as_u64().unwrap() as usize;
            let (mut cursor,_) = wallet.run(grant,1,|effect|PaidBackrefState::admit(&source,&LongDistance,279,0,28,1,written,written+length,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            while cursor.outcome().is_none() { let (_,work,_) = cursor.demand(&source,&LongDistance).unwrap(); assert!(work <= 64); let before=cursor.frontier(); if work>1 { assert!(wallet.run(grant,work-1,|effect|cursor.advance(&source,&LongDistance,false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none()); assert_eq!(cursor.frontier(),before); } wallet.run(grant,work,|effect|cursor.advance(&source,&LongDistance,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
            let command=cursor.outcome().unwrap().unwrap(); assert_eq!((command.length,command.distance,command.end_bit),(length,written,28));
        }
        while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
    }

    #[test]
    fn paid_distance_lookup_is_separate_from_original_bit_read() {
        struct Branch;
        impl PrefixTable for Branch {
            fn ready(&self) -> bool { true } fn alphabet_size(&self) -> usize { 40 } fn active_symbols(&self) -> usize { 2 } fn single_symbol(&self) -> Option<u16> { None }
            fn prefix_demand(&self, _: u32, _: usize) -> Result<(RetirementDemand,u64,usize),ValueError> { Ok((RetirementDemand { copy_bytes: 2, depth: 1, ..Default::default() },1,1)) }
            fn prefix_paid(&self, code: u32, depth: usize, effect: &mut RetainedAllocationEffect<'_>) -> Result<Option<(Option<u16>,RetainedCloneProgress)>,ValueError> { if !effect.performed(1)? { return Ok(None); } Ok(Some((if depth==1 && code==0 { Some(1) } else { None },RetainedCloneProgress { copied_items: 1, copied_bytes: 2, ..Default::default() }))) }
        }
        let fixture: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔣️backref.json")).unwrap(); let row=&fixture["overlap"]; let hex=row["payload_hex"].as_str().unwrap();
        let bytes: Vec<u8> = (0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16).unwrap()).collect(); let mut source=PagedBytes::<8192>::try_from_slice(&bytes).unwrap();
        let grant=RetainedCloneGrant { maximum_items: 16, maximum_copy_bytes: 4096, maximum_capacity_bytes: 4096, maximum_release_bytes: 8192, maximum_depth: 64 }; let mut wallet=AuthoringWallet::new(grant,4096);
        {
            let start=row["backref_start"].as_u64().unwrap() as usize; let (mut cursor,_)=wallet.run(grant,1,|effect|PaidBackrefState::admit(&source,&Branch,258,start,start+1,4,1,4,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap();
            let (_,work,_)=cursor.demand(&source,&Branch).unwrap(); wallet.run(grant,work,|effect|cursor.advance(&source,&Branch,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); assert!(cursor.frontier().3);
            let (_,work,items)=cursor.demand(&source,&Branch).unwrap(); let before=cursor.frontier(); let denied=RetainedCloneGrant { maximum_items: items-1, ..grant }; assert!(wallet.run(denied,work,|effect|cursor.advance(&source,&Branch,false,effect)).unwrap().unwrap().output.unwrap().unwrap().is_none()); assert_eq!(cursor.frontier(),before);
            while cursor.outcome().is_none() { let (_,work,_)=cursor.demand(&source,&Branch).unwrap(); wallet.run(grant,work,|effect|cursor.advance(&source,&Branch,false,effect)).unwrap().unwrap().output.unwrap().unwrap().unwrap(); }
            let command=cursor.outcome().unwrap().unwrap(); assert_eq!((command.length,command.distance,command.end_bit),(row["length"].as_u64().unwrap() as usize,row["distance"].as_u64().unwrap() as usize,start+1));
        }
        while !source.cold_retire_page(usize::MAX).unwrap().terminal {}
    }
}
