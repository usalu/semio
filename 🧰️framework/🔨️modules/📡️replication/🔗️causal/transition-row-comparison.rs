//! 🔁️ Incremental equality of two pinned original causal rows.
use crate::MutationEnvelope;
use semio_framework_value::{RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetirementDemand, ValueError, retained_clone::retained_clone_grant_admits};

/// 🔍️ Compares every field of two borrowed rows without issuing a replay or coverage witness.
pub struct RetainedTransitionRowComparison<'a> {
    incoming: &'a MutationEnvelope,
    established: &'a MutationEnvelope,
    phase: u8,
    element: usize,
    offset: usize,
    result: Option<bool>,
}

enum Piece<'a> { Text(&'a [u8], &'a [u8]), Payload(bool), Skip, Different }

fn optional<'a>(left: Option<&'a str>, right: Option<&'a str>) -> Piece<'a> {
    match (left, right) { (None, None) => Piece::Skip, (Some(a), Some(b)) => Piece::Text(a.as_bytes(), b.as_bytes()), _ => Piece::Different }
}

impl<'a> RetainedTransitionRowComparison<'a> {
    /// 📌️ Pins the exact two borrowed rows for the lifetime of the comparison.
    pub fn new(incoming: &'a MutationEnvelope, established: &'a MutationEnvelope) -> Self {
        let MutationEnvelope { mutation_id: _, document_id: _, actor: _, dependencies: _, observed: _, target: _, diff: _, inverse: _, timestamp: _, transaction: _, verb: _, line: _, references: _ } = incoming;
        let crate::ArtifactDiff { schema: _, payload: _ } = &incoming.diff;
        let crate::InverseMutation { schema: _, payload: _ } = &incoming.inverse;
        let semio_framework_replication_ids::HybridLogicalTimestamp { actor: _, physical_ms: _, logical: _ } = &incoming.timestamp;
        if let Some(transaction) = &incoming.transaction {
            let semio_framework_replication_edit::TransactionRef { id: _, tool: _ } = transaction;
        }
        Self { incoming, established, phase: 0, element: 0, offset: 0, result: None }
    }

    /// 🏁️ Answers only after the entire comparison has finished.
    pub fn result(&self) -> Option<bool> { self.result }

    /// 📏️ Quotes the fixed cursor move for one comparison turn.
    pub fn demands(&self) -> RetirementDemand {
        RetirementDemand { copy_bytes: std::mem::size_of::<Self>(), depth: usize::from(self.result.is_none()), ..Default::default() }
    }

    fn piece(&self) -> Piece<'_> {
        let a = self.incoming; let b = self.established;
        match self.phase {
            0 => Piece::Text(a.mutation_id.0.as_bytes(), b.mutation_id.0.as_bytes()),
            1 => Piece::Text(a.document_id.0.as_bytes(), b.document_id.0.as_bytes()),
            2 => Piece::Text(a.actor.0.as_bytes(), b.actor.0.as_bytes()),
            3 if a.dependencies.len() != b.dependencies.len() => Piece::Different,
            3 => a.dependencies.get(self.element).map_or(Piece::Skip, |left| Piece::Text(left.0.as_bytes(), b.dependencies[self.element].0.as_bytes())),
            4 => optional(a.observed.as_ref().map(|value| value.0.as_str()), b.observed.as_ref().map(|value| value.0.as_str())),
            5 if a.target.len() != b.target.len() => Piece::Different,
            5 => a.target.get(self.element).map_or(Piece::Skip, |left| Piece::Text(left.as_bytes(), b.target[self.element].as_bytes())),
            6 => Piece::Text(a.diff.schema.0.as_bytes(), b.diff.schema.0.as_bytes()),
            7 => Piece::Payload(false),
            8 => Piece::Text(a.inverse.schema.0.as_bytes(), b.inverse.schema.0.as_bytes()),
            9 => Piece::Payload(true),
            10 => if a.timestamp == b.timestamp { Piece::Skip } else { Piece::Different },
            11 => optional(a.transaction.as_ref().map(|value| value.id.as_str()), b.transaction.as_ref().map(|value| value.id.as_str())),
            12 => optional(a.transaction.as_ref().map(|value| value.tool.as_str()), b.transaction.as_ref().map(|value| value.tool.as_str())),
            13 => optional(a.verb.as_deref(), b.verb.as_deref()),
            14 => optional(a.line.as_deref(), b.line.as_deref()),
            15 => optional(a.references.as_deref(), b.references.as_deref()),
            _ => Piece::Skip,
        }
    }

    fn next_piece(&mut self) {
        self.offset = 0;
        if matches!(self.phase, 3 | 5) { self.element += 1; } else { self.phase += 1; self.element = 0; }
    }

    fn progress(&self) -> RetainedCloneProgress {
        RetainedCloneProgress { copied_items: 1, copied_bytes: std::mem::size_of::<Self>(), ..Default::default() }
    }

    /// ⏭️ Compares at most 64 contiguous text bytes or one paid paged payload byte per turn.
    pub fn advance(&mut self, incoming: &MutationEnvelope, established: &MutationEnvelope, grant: RetainedCloneGrant, fuel: u64) -> RetainedWorkOutcome<(Option<bool>, RetainedCloneProgress)> {
        let pending = || RetainedWorkOutcome { result: Ok((None, RetainedCloneProgress::default())), work: 0 };
        if !std::ptr::eq(self.incoming, incoming) || !std::ptr::eq(self.established, established) {
            return RetainedWorkOutcome { result: Err(ValueError::invariant("transition comparison changed its original rows")), work: 0 };
        }
        if let Some(result) = self.result { return RetainedWorkOutcome { result: Ok((Some(result), RetainedCloneProgress::default())), work: 0 }; }
        if grant.maximum_items == 0 || !retained_clone_grant_admits(grant, self.demands()) || fuel == 0 { return pending(); }
        if self.phase >= 16 { self.result = Some(true); return RetainedWorkOutcome { result: Ok((self.result, self.progress())), work: 1 }; }
        match self.piece() {
            Piece::Different => { self.result = Some(false); RetainedWorkOutcome { result: Ok((self.result, self.progress())), work: 1 } }
            Piece::Skip => { self.phase += 1; self.element = 0; self.offset = 0; RetainedWorkOutcome { result: Ok((None, self.progress())), work: 1 } }
            Piece::Text(left, right) => {
                if left.len() != right.len() { self.result = Some(false); return RetainedWorkOutcome { result: Ok((self.result, self.progress())), work: 1 }; }
                let end = self.offset.saturating_add(64).min(left.len());
                let work = 1 + (end - self.offset) as u64;
                if fuel < work { return pending(); }
                let equal = left[self.offset..end] == right[self.offset..end];
                let complete = end == left.len();
                self.offset = end;
                if !equal { self.result = Some(false); } else if complete { self.next_piece(); }
                RetainedWorkOutcome { result: Ok((self.result, self.progress())), work: u128::from(work) }
            }
            Piece::Payload(inverse) => {
                let left = if inverse { self.incoming.inverse.payload.retained_bytes() } else { self.incoming.diff.payload.retained_bytes() };
                let right = if inverse { self.established.inverse.payload.retained_bytes() } else { self.established.diff.payload.retained_bytes() };
                if left.len() != right.len() { self.result = Some(false); return RetainedWorkOutcome { result: Ok((self.result, self.progress())), work: 1 }; }
                if self.offset == left.len() { self.next_piece(); return RetainedWorkOutcome { result: Ok((None, self.progress())), work: 1 }; }
                let lq = match left.get_source_work_demand(self.offset) { Ok(value) => value, Err(error) => return RetainedWorkOutcome { result: Err(ValueError::from(error)), work: 0 } };
                let rq = match right.get_source_work_demand(self.offset) { Ok(value) => value, Err(error) => return RetainedWorkOutcome { result: Err(ValueError::from(error)), work: 0 } };
                let Some(quote) = lq.checked_add(rq).and_then(|value| value.checked_add(1)) else { return RetainedWorkOutcome { result: Err(ValueError::invariant("transition comparison work overflow")), work: 0 } };
                if fuel < quote { return pending(); }
                let l = left.get_source_step(self.offset, lq);
                let lv = match l.result { Ok(Some(value)) => value, Ok(None) => return RetainedWorkOutcome { result: Err(ValueError::invariant("quoted left payload read did not run")), work: l.work }, Err(error) => return RetainedWorkOutcome { result: Err(ValueError::from(error)), work: l.work } };
                let r = right.get_source_step(self.offset, rq);
                let rv = match r.result { Ok(Some(value)) => value, Ok(None) => return RetainedWorkOutcome { result: Err(ValueError::invariant("quoted right payload read did not run")), work: l.work + r.work }, Err(error) => return RetainedWorkOutcome { result: Err(ValueError::from(error)), work: l.work + r.work } };
                let work = 1 + l.work + r.work;
                let complete = self.offset + 1 == left.len();
                if lv != rv { self.result = Some(false); } else { self.offset += 1; if complete { self.next_piece(); } }
                RetainedWorkOutcome { result: Ok((self.result, self.progress())), work }
            }
        }
    }
}

/// 🧮️ Resumable comparison state whose provisional result requires an owner to authenticate both rows on every turn.
#[derive(Default)]
pub struct ScopedTransitionRowComparison {
    phase: u8,
    element: usize,
    offset: usize,
    result: Option<bool>,
}

impl ScopedTransitionRowComparison {
    /// 📥️ Creates an unbound cursor; it supplies no source or replay authority.
    pub fn new() -> Self { Self::default() }

    /// ⏭️ Advances against rows already authenticated by the enclosing owner for this turn.
    pub fn advance(&mut self, incoming: &MutationEnvelope, established: &MutationEnvelope, grant: RetainedCloneGrant, fuel: u64) -> RetainedWorkOutcome<(Option<bool>, RetainedCloneProgress)> {
        let mut turn = RetainedTransitionRowComparison::new(incoming, established);
        turn.phase = self.phase;
        turn.element = self.element;
        turn.offset = self.offset;
        turn.result = self.result;
        let outcome = turn.advance(incoming, established, grant, fuel);
        self.phase = turn.phase;
        self.element = turn.element;
        self.offset = turn.offset;
        self.result = turn.result;
        outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sha2::{Digest, Sha256};

    fn retire<T: semio_framework_value::retirement::RetireOwned>(value: T) {
        let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 128 };
        let mut close = semio_framework_value::retirement::controlled::ControlledRetirement::retain(value);
        for _ in 0..100_000 {
            if close.terminal_is_empty() { return; }
            semio_framework_value_clone_source_testing::drive::drive(grant, 1 << 20, |effect| close.step(4096, effect)).result.unwrap();
        }
        panic!("comparison fixture did not retire")
    }

    #[test]
    fn complete_row_comparison_obeys_fixture_and_sha_oracle() {
        let law: serde_json::Value = serde_json::from_str(include_str!("transition-row-comparison.json")).unwrap();
        let hex = include_str!("../🚪️io/💾️binary/🔗️causal/🛫️native/📬️.hex").trim();
        let wire: Vec<_> = (0..hex.len()).step_by(2).map(|i| u8::from_str_radix(&hex[i..i+2], 16).unwrap()).collect();
        let source = semio_framework_value::paged::PagedBytes::<65536>::try_from_slice(&wire).unwrap();
        let rows = crate::binary::decode_envelopes(&source).unwrap();
        let mut original = rows[0].clone();
        original.dependencies.push(semio_framework_replication_ids::MutationId("dependency".into()));
        original.observed = Some(semio_framework_replication_ids::MutationId("observed".into()));
        original.target.push("target".into());
        original.transaction = Some(semio_framework_replication_edit::TransactionRef { id: "transaction".into(), tool: "tool".into() });
        original.verb = Some("verb".into()); original.line = Some("line".into()); original.references = Some("references".into());
        for case in law["cases"].as_array().unwrap() {
            let field = case["field"].as_str().unwrap();
            let mut other = original.clone();
            match field {
                "none" => {}, "mutation_id" => other.mutation_id.0.push('x'), "document_id" => other.document_id.0.push('x'),
                "actor" => other.actor.0 = format!("{}x", other.actor.0).into(), "dependencies" => other.dependencies[0].0.push('x'),
                "observed" => other.observed.as_mut().unwrap().0.push('x'), "target" => other.target[0].push('x'),
                "diff_schema" => other.diff.schema.0.push('x'), "inverse_schema" => other.inverse.schema.0.push('x'),
                "diff_payload" => { let old = std::mem::replace(&mut other.diff.payload, crate::CausalPayload::try_from_slice(&[42]).unwrap()); retire(old); },
                "inverse_payload" => { let old = std::mem::replace(&mut other.inverse.payload, crate::CausalPayload::try_from_slice(&[42]).unwrap()); retire(old); },
                "timestamp" => other.timestamp.logical ^= 1, "transaction_id" => other.transaction.as_mut().unwrap().id.push('x'),
                "transaction_tool" => other.transaction.as_mut().unwrap().tool.push('x'), "verb" => other.verb.as_mut().unwrap().push('x'),
                "line" => other.line.as_mut().unwrap().push('x'), "references" => other.references.as_mut().unwrap().push('x'),
                _ => panic!("unknown fixture field"),
            }
            let expected = case["equal"].as_bool().unwrap();
            assert_eq!(original == other, expected);
            if field == "diff_payload" || field == "inverse_payload" {
                let a = if field == "diff_payload" { &original.diff.payload } else { &original.inverse.payload };
                let b = if field == "diff_payload" { &other.diff.payload } else { &other.inverse.payload };
                assert_ne!(Sha256::digest(a.iter().collect::<Vec<_>>()), Sha256::digest(b.iter().collect::<Vec<_>>()));
            }
            let alternate = other.clone();
            let mut cursor = RetainedTransitionRowComparison::new(&original, &other);
            let mut scoped = ScopedTransitionRowComparison::new();
            let demand = cursor.demands();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: 0, maximum_release_bytes: 0, maximum_depth: 1 };
            assert!(cursor.advance(&original, &alternate, grant, 4096).result.is_err());
            assert_eq!(cursor.advance(&original, &other, RetainedCloneGrant { maximum_items: 0, ..grant }, 4096).work, 0);
            for _ in 0..100_000 {
                if cursor.result().is_some() { break; }
                let step = cursor.advance(&original, &other, grant, 4096);
                let scoped_step = scoped.advance(&original, &other, grant, 4096);
                assert_eq!(step.work, scoped_step.work);
                assert_eq!(step.result.as_ref().unwrap().0, scoped_step.result.unwrap().0);
                assert!(step.work > 0 && step.work <= 4096);
                assert!(step.result.unwrap().1.fits(grant));
            }
            assert_eq!(cursor.result(), Some(expected));
            drop(cursor); retire(other); retire(alternate);
        }
        retire(original); for row in rows { retire(row); }
    }
}
