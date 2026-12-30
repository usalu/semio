//! 🔍️ Bounded, exact comparison of two original transition rows.
use crate::MutationEnvelope;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};

/// 🧵️ Compares every envelope field while requiring the same two immutable source rows.
pub struct RetainedTransitionRowComparison { left: usize, right: usize, phase: u8, item: usize, offset: usize, result: Option<bool> }
impl RetainedTransitionRowComparison {
    /// 📥️ Captures row identity without copying their content.
    pub fn new(left: &MutationEnvelope, right: &MutationEnvelope) -> Self { Self { left: left as *const _ as usize, right: right as *const _ as usize, phase: 0, item: 0, offset: 0, result: None } }
    /// 📊️ Returns equality only after the whole comparison completes.
    pub fn result(&self) -> Option<bool> { self.result }
    fn demand() -> RetirementDemand { RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: 1, ..Default::default() } }
    fn progress() -> RetainedCloneProgress { RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Self>(), ..Default::default() } }
    /// ⏭️ Inspects at most 64 contiguous bytes, one paged byte, or one fixed field.
    pub fn advance(&mut self, left: &MutationEnvelope, right: &MutationEnvelope, grant: RetainedCloneGrant, fuel: u64) -> RetainedWorkOutcome<(Option<bool>, RetainedCloneProgress)> {
        let none = || RetainedWorkOutcome { result: Ok((None, Default::default())), work: 0 };
        if self.left != left as *const _ as usize || self.right != right as *const _ as usize { return RetainedWorkOutcome { result: Err(ValueError::invariant("transition comparison source changed")), work: 0 }; }
        if let Some(result) = self.result { return RetainedWorkOutcome { result: Ok((Some(result), Default::default())), work: 0 }; }
        if !retained_clone_grant_admits(grant, Self::demand()) || fuel == 0 { return none(); }
        if self.phase == 0 { if left.timestamp != right.timestamp { self.result = Some(false); } else { self.phase = 1; } return RetainedWorkOutcome { result: Ok((self.result, Self::progress())), work: 1 }; }
        if self.phase >= 14 {
            let (a,b) = if self.phase == 14 { (left.diff.payload.retained_bytes(), right.diff.payload.retained_bytes()) } else { (left.inverse.payload.retained_bytes(), right.inverse.payload.retained_bytes()) };
            if a.len() != b.len() { self.result = Some(false); return RetainedWorkOutcome { result: Ok((self.result, Self::progress())), work: 1 }; }
            if self.offset == a.len() { if self.phase == 15 { self.result = Some(true); } else { self.phase += 1; self.offset = 0; } return RetainedWorkOutcome { result: Ok((self.result, Self::progress())), work: 1 }; }
            let l = match a.get_source_work_demand(self.offset) { Ok(v) => v, Err(e) => return RetainedWorkOutcome { result: Err(ValueError::from(e)), work: 0 } };
            let r = match b.get_source_work_demand(self.offset) { Ok(v) => v, Err(e) => return RetainedWorkOutcome { result: Err(ValueError::from(e)), work: 0 } };
            let Some(quote) = l.checked_add(r).and_then(|v| v.checked_add(1)) else { return RetainedWorkOutcome { result: Err(ValueError::invariant("transition comparison work overflow")), work: 0 }; };
            if fuel < quote { return none(); }
            let x = a.get_source_step(self.offset, l); let xv = match x.result { Ok(Some(v)) => v, Ok(None) => return RetainedWorkOutcome { result: Err(ValueError::invariant("transition left byte unavailable")), work: x.work }, Err(e) => return RetainedWorkOutcome { result: Err(ValueError::from(e)), work: x.work } };
            let y = b.get_source_step(self.offset, r); let yv = match y.result { Ok(Some(v)) => v, Ok(None) => return RetainedWorkOutcome { result: Err(ValueError::invariant("transition right byte unavailable")), work: x.work + y.work }, Err(e) => return RetainedWorkOutcome { result: Err(ValueError::from(e)), work: x.work + y.work } };
            if xv != yv { self.result = Some(false); } else { self.offset += 1; }
            return RetainedWorkOutcome { result: Ok((self.result, Self::progress())), work: x.work + y.work + 1 };
        }
        fn optional<'a>(a: Option<&'a str>, b: Option<&'a str>) -> Result<Option<(&'a [u8], &'a [u8])>, ()> { match (a,b) { (Some(a),Some(b)) => Ok(Some((a.as_bytes(),b.as_bytes()))), (None,None) => Ok(None), _ => Err(()) } }
        let pair = match self.phase {
            1 => Ok(Some((left.mutation_id.0.as_bytes(), right.mutation_id.0.as_bytes()))),
            2 => Ok(Some((left.document_id.0.as_bytes(), right.document_id.0.as_bytes()))),
            3 => Ok(Some((left.actor.0.as_bytes(), right.actor.0.as_bytes()))),
            4 => if left.dependencies.len() != right.dependencies.len() { Err(()) } else if self.item == left.dependencies.len() { Ok(None) } else { Ok(Some((left.dependencies[self.item].0.as_bytes(), right.dependencies[self.item].0.as_bytes()))) },
            5 => optional(left.observed.as_ref().map(|x| x.0.as_str()), right.observed.as_ref().map(|x| x.0.as_str())),
            6 => if left.target.len() != right.target.len() { Err(()) } else if self.item == left.target.len() { Ok(None) } else { Ok(Some((left.target[self.item].as_bytes(), right.target[self.item].as_bytes()))) },
            7 => Ok(Some((left.diff.schema.0.as_bytes(), right.diff.schema.0.as_bytes()))),
            8 => Ok(Some((left.inverse.schema.0.as_bytes(), right.inverse.schema.0.as_bytes()))),
            9 => optional(left.transaction.as_ref().map(|x| x.id.as_str()), right.transaction.as_ref().map(|x| x.id.as_str())),
            10 => optional(left.transaction.as_ref().map(|x| x.tool.as_str()), right.transaction.as_ref().map(|x| x.tool.as_str())),
            11 => optional(left.verb.as_deref(), right.verb.as_deref()),
            12 => optional(left.line.as_deref(), right.line.as_deref()),
            _ => optional(left.references.as_deref(), right.references.as_deref()),
        };
        let (a,b) = match pair { Err(()) => { self.result = Some(false); return RetainedWorkOutcome { result: Ok((self.result, Self::progress())), work: 1 }; }, Ok(None) => { self.phase += 1; self.item = 0; self.offset = 0; return RetainedWorkOutcome { result: Ok((None, Self::progress())), work: 1 }; }, Ok(Some(pair)) => pair };
        if a.len() != b.len() { self.result = Some(false); return RetainedWorkOutcome { result: Ok((self.result, Self::progress())), work: 1 }; }
        let count = (a.len() - self.offset).min(64).min(usize::try_from(fuel.saturating_sub(1)).unwrap_or(usize::MAX)); if count == 0 && self.offset < a.len() { return none(); }
        let end = self.offset + count; if a[self.offset..end] != b[self.offset..end] { self.result = Some(false); } else if end == a.len() { self.offset = 0; if self.phase == 4 || self.phase == 6 { self.item += 1; } else { self.phase += 1; } } else { self.offset = end; }
        RetainedWorkOutcome { result: Ok((self.result, Self::progress())), work: (count as u128) + 1 }
    }
}
