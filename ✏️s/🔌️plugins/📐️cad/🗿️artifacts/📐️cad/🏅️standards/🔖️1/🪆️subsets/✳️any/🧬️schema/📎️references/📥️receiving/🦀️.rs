//! 📥️ Receives the original reference map and orders its literal keys in funded turns.
use super::{CadReferenceIndex, CadReferenceList};
use semio_framework_dsl_record::{FieldValue, receiving::owned::*};
use semio_framework_value::{RetainedAllocationEffect, RetainedCloneGrant, RetainedCloneProgress, RetainedWorkOutcome, RetainedWorkPoll, RetirementDemand, ValueError, sort::{HeapSortCursor, HeapSortWork}};
use semio_framework_value_native_owned::native_decoding::NativeDecodeControl;
use std::{cmp::Ordering, mem::size_of};

type Entry = (String, CadReferenceList);

struct KeyOrder { sort: HeapSortCursor, offset: usize, pair: usize, checking: bool }

impl KeyOrder {
    fn new(length: usize) -> Self { Self { sort: HeapSortCursor::new(length), offset: 0, pair: 1, checking: false } }
    fn demand(&self, entries: &[Entry]) -> RetirementDemand {
        let pair = if self.checking {
            (self.pair < entries.len()).then_some((self.pair.saturating_sub(1), self.pair))
        } else {
            match self.sort.next() {
                HeapSortWork::Swap { .. } => return payload::<(Entry, Entry)>(),
                HeapSortWork::Compare { left, right } => Some((left, right)),
                _ => None,
            }
        };
        if pair.is_some_and(|(left, right)| self.offset < entries[left].0.len().min(entries[right].0.len())) {
            RetirementDemand { copy_bytes: 2, depth: 1, ..Default::default() }
        } else { metadata::<()>() }
    }
    fn compare(&mut self, entries: &[Entry], left: usize, right: usize) -> Option<Ordering> {
        let a = entries[left].0.as_bytes();
        let b = entries[right].0.as_bytes();
        if self.offset == a.len().min(b.len()) { self.offset = 0; return Some(a.len().cmp(&b.len())); }
        let order = a[self.offset].cmp(&b[self.offset]);
        if order == Ordering::Equal { self.offset += 1; None } else { self.offset = 0; Some(order) }
    }
    fn step(&mut self, entries: &mut [Entry]) -> Result<bool, ValueError> {
        if self.checking {
            if self.pair >= entries.len() { return Ok(true); }
            let pair = self.pair;
            if let Some(order) = self.compare(entries, pair - 1, pair) {
                if order == Ordering::Equal { return Err(super::invalid("CAD reference keys must be unique")); }
                self.pair += 1;
            }
            return Ok(false);
        }
        match self.sort.next() {
            HeapSortWork::Advance => self.sort.advance(None).map_err(|_| invariant())?,
            HeapSortWork::Swap { left, right } => { entries.swap(left, right); self.sort.advance(None).map_err(|_| invariant())?; },
            HeapSortWork::Compare { left, right } => if let Some(order) = self.compare(entries, left, right) { self.sort.advance(Some(order)).map_err(|_| invariant())?; },
            HeapSortWork::Complete => self.checking = true,
        }
        Ok(false)
    }
}

pub struct CadReferenceIndexReceiving {
    source: OwnedSlot<FieldValue>, key: OwnedSlot<String>, current: OwnedSlot<FieldValue>,
    rows: OwnedSlot<CadReferenceList>, output: OwnedSlot<CadReferenceIndex>,
    child: OwnedReceivingSlot<CadReferenceList>, length: usize, phase: u8,
    order: Option<KeyOrder>, closing: bool, failed: bool,
}

impl Default for CadReferenceIndexReceiving {
    fn default() -> Self { Self { source: Default::default(), key: Default::default(), current: Default::default(), rows: Default::default(), output: Default::default(), child: OwnedReceivingSlot::new(), length: 0, phase: 0, order: None, closing: false, failed: false } }
}

impl DslOwnedReceivingField for CadReferenceIndex {
    type Cursor = CadReferenceIndexReceiving;
    fn receiving_cursor() -> Self::Cursor { Default::default() }
}

impl CadReferenceIndexReceiving {
    fn selected(&mut self, source: &mut Option<FieldValue>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OwnedPoll {
        if self.failed || self.closing { return done(effect, Err(invariant().into())); }
        if self.phase == 10 { return idle(effect); }
        let d = match self.demands(source, body) { Ok(d) => d, Err(error) => return done(effect, Err(error.into())) };
        if !admits(effect, d) { return idle(effect); }
        let grant = effect.grant();
        match self.phase {
            1 if self.output.value.is_none() => {
                let result = perform(effect).and_then(|()| {
                    let entries = allocate_empty_vec::<Entry>(self.length, effect.actual())?;
                    let capacity = entries.capacity() * size_of::<Entry>();
                    *self.output.value = Some(CadReferenceIndex { entries });
                    Ok(RetainedCloneProgress { copied_items: 1, copied_bytes: d.copy_bytes, retained_capacity_bytes: capacity, ..Default::default() })
                }).map_err(|error| OriginalReceivingPrimary::from(error.with_retained_progress(receipt(metadata::<()>()))));
                return done(effect, result);
            },
            3 if !self.child.is_ready() => { let poll = self.child.advance_local(&mut self.current.value, body, &mut effect.nested(child_grant(grant))); return settle(effect, poll); },
            4 if self.rows.value.is_none() => { let poll = self.child.take_into(&mut self.rows.value, &mut effect.nested(child_grant(grant))); return settle(effect, normal(poll)); },
            5 if !self.child.terminal_is_empty() => { let poll = self.child.close_step(&mut effect.nested(child_grant(grant))); return settle(effect, receiving(poll)); },
            9 if !self.source.terminal_is_empty() => { let poll = self.source.close_step(effect); return settle(effect, receiving(poll)); },
            _ => {}
        }
        local(effect, d, || {
            match self.phase {
                0 => {
                    let Some(FieldValue::Map(entries)) = source.as_ref() else { return Err(invalid()); };
                    self.length = entries.len();
                    *self.source.value = source.take();
                    self.phase = 1;
                },
                1 => self.phase = 2,
                2 => {
                    let Some(FieldValue::Map(entries)) = self.source.value.as_mut() else { return Err(invariant()); };
                    if !self.key.terminal_is_empty() || !self.current.terminal_is_empty() { return Err(invariant()); }
                    if let Some((key, value)) = entries.pop() {
                        *self.key.value = Some(key); *self.current.value = Some(value); self.phase = 3;
                    } else { self.order = Some(KeyOrder::new(self.length)); self.phase = 7; }
                },
                3 => self.phase = 4,
                4 => self.phase = 5,
                5 => self.phase = 6,
                6 => {
                    let output = self.output.value.as_mut().ok_or_else(invariant)?;
                    if output.entries.len() == output.entries.capacity() || self.key.value.is_none() || self.rows.value.is_none() { return Err(invariant()); }
                    output.entries.push((self.key.value.take().ok_or_else(invariant)?, self.rows.value.take().ok_or_else(invariant)?));
                    self.child = OwnedReceivingSlot::new(); self.phase = 2;
                },
                7 => if self.order.as_mut().ok_or_else(invariant)?.step(&mut self.output.value.as_mut().ok_or_else(invariant)?.entries)? { self.order = None; self.phase = 9; },
                9 => self.phase = 10,
                _ => return Err(invariant()),
            }
            Ok(())
        })
    }
}

impl OwnedFieldReceiving<CadReferenceIndex> for CadReferenceIndexReceiving {
    fn demands(&self, _: &Option<FieldValue>, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.failed || self.closing || self.recovery_pending() { return Err(invariant()); }
        match self.phase {
            1 if self.output.value.is_none() => Ok(RetirementDemand { copy_bytes: size_of::<CadReferenceIndex>(), capacity_bytes: self.length.checked_mul(size_of::<Entry>()).ok_or_else(invariant)?, depth: 1, ..Default::default() }),
            2 if matches!(self.source.value.as_ref(), Some(FieldValue::Map(entries)) if !entries.is_empty()) => Ok(payload::<(String, FieldValue)>()),
            3 if !self.child.is_ready() => self.child.demands(&self.current.value, body).and_then(nested),
            4 if self.rows.value.is_none() => nested(nested(metadata::<CadReferenceList>())?),
            5 if !self.child.terminal_is_empty() => self.child.close_demands(body).and_then(nested),
            6 => Ok(payload::<Entry>()),
            7 => Ok(self.order.as_ref().ok_or_else(invariant)?.demand(&self.output.value.as_ref().ok_or_else(invariant)?.entries)),
            9 if !self.source.terminal_is_empty() => self.source.close_demands(body),
            10 => Ok(Default::default()),
            _ => Ok(metadata::<()>()),
        }
    }
    fn select_advance(&self, _: &Option<FieldValue>, body: usize, maximum_work_units: u64) -> Result<OwnedAdvanceSelection, ValueError> {
        if self.failed || self.closing || self.recovery_pending() { return Err(invariant()); }
        let work = match self.phase {
            3 if !self.child.is_ready() => return self.child.select_advance(&self.current.value, body, maximum_work_units),
            4 if self.rows.value.is_none() => self.child.take_work_demand()?,
            5 if !self.child.terminal_is_empty() => self.child.close_work_demand(body)?,
            9 if !self.source.terminal_is_empty() => self.source.close_work_demand(body)?,
            10 => 0,
            _ => 1,
        };
        Ok(OwnedAdvanceSelection::Local { work })
    }
    fn advance_nested(&mut self, _: &mut Option<FieldValue>, native: &mut NativeDecodeControl<'_>, witness: OriginalSourceTurnWitness<'_>, body: usize, maximum_work_units: u64, grant: RetainedCloneGrant) -> OwnedPoll {
        if self.failed || self.closing || self.recovery_pending() || self.phase != 3 || self.child.is_ready() { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invariant().into()), work: 0 }); }
        let poll = self.child.advance_nested(&mut self.current.value, native, witness, body, maximum_work_units, child_grant(grant));
        poison(&mut self.failed, &poll); poll
    }
    fn advance_local(&mut self, source: &mut Option<FieldValue>, body: usize, effect: &mut RetainedAllocationEffect<'_>) -> OwnedPoll {
        let poll = self.selected(source, body, effect); poison(&mut self.failed, &poll); poll
    }
    fn recovery_pending(&self) -> bool { self.phase == 3 && self.child.recovery_pending() }
    fn recover_pending(&mut self, control: &mut semio_framework_value_native_owned::native_decoding::NativeRetirementDecodeControl<'_, '_>) -> OwnedPoll {
        if !self.recovery_pending() { return RetainedWorkPoll::Complete(RetainedWorkOutcome { result: Err(invariant().into()), work: 0 }); }
        let poll = self.child.recover_pending(control); poison(&mut self.failed, &poll); poll
    }
    fn is_ready(&self) -> bool { !self.failed && !self.closing && self.phase == 10 && self.output.value.is_some() }
    fn take_into(&mut self, output: &mut Option<CadReferenceIndex>, effect: &mut RetainedAllocationEffect<'_>) -> OwnedTake {
        if !self.is_ready() { return done(effect, Err(invariant())); }
        move_into(&mut self.output.value, output, effect)
    }
    fn close_demands(&self, body: usize) -> Result<RetirementDemand, ValueError> {
        if self.recovery_pending() { return Err(invariant()); }
        if self.terminal_is_empty() { return Ok(Default::default()); }
        if !self.closing { return Ok(metadata::<()>()); }
        if !self.child.terminal_is_empty() { return self.child.close_demands(body).and_then(nested); }
        if !self.current.terminal_is_empty() { return self.current.close_demands(body); }
        if !self.rows.terminal_is_empty() { return self.rows.close_demands(body); }
        if !self.key.terminal_is_empty() { return self.key.close_demands(body); }
        if !self.output.terminal_is_empty() { return self.output.close_demands(body); }
        self.source.close_demands(body)
    }
    fn close_work_demand(&self, body: usize) -> Result<u64, ValueError> {
        if self.recovery_pending() { return Err(invariant()); }
        if self.terminal_is_empty() { return Ok(0); }
        if !self.closing { return Ok(1); }
        if !self.child.terminal_is_empty() { return self.child.close_work_demand(body); }
        if !self.current.terminal_is_empty() { return self.current.close_work_demand(body); }
        if !self.rows.terminal_is_empty() { return self.rows.close_work_demand(body); }
        if !self.key.terminal_is_empty() { return self.key.close_work_demand(body); }
        if !self.output.terminal_is_empty() { return self.output.close_work_demand(body); }
        self.source.close_work_demand(body)
    }
    fn close_step(&mut self, effect: &mut RetainedAllocationEffect<'_>) -> OwnedClose {
        if self.terminal_is_empty() { return idle(effect); }
        let grant = effect.grant();
        let d = match self.close_demands(grant.maximum_copy_bytes) { Ok(d) => d, Err(error) => return done(effect, Err(error.into())) };
        if !admits(effect, d) { return idle(effect); }
        if !self.closing { return local_close(effect, d, || { self.closing = true; Ok(()) }); }
        if !self.child.terminal_is_empty() { let poll = self.child.close_step(&mut effect.nested(child_grant(grant))); return settle(effect, poll); }
        if !self.current.terminal_is_empty() { return self.current.close_step(effect); }
        if !self.rows.terminal_is_empty() { return self.rows.close_step(effect); }
        if !self.key.terminal_is_empty() { return self.key.close_step(effect); }
        if !self.output.terminal_is_empty() { return self.output.close_step(effect); }
        self.source.close_step(effect)
    }
    fn terminal_is_empty(&self) -> bool { self.child.terminal_is_empty() && self.current.terminal_is_empty() && self.rows.terminal_is_empty() && self.key.terminal_is_empty() && self.output.terminal_is_empty() && self.source.terminal_is_empty() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use semio_framework_dsl_record::DslField;
    use semio_framework_value::{OriginalRetirementFailure, retirement::RetireOwned};
    use semio_os_kernel::NativeSnapshotDecodeOwner;

    const BODY: usize = 4096;
    fn grant(d: RetirementDemand) -> RetainedCloneGrant {
        RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: d.copy_bytes, maximum_capacity_bytes: d.capacity_bytes, maximum_release_bytes: d.release_bytes, maximum_depth: d.depth }
    }
    fn turn<E>(owner: &mut NativeSnapshotDecodeOwner<'_, '_>, grant: RetainedCloneGrant, work: u64, run: impl FnOnce(&mut RetainedAllocationEffect<'_>) -> RetainedWorkPoll<RetainedCloneProgress, E>) -> RetainedWorkPoll<RetainedCloneProgress, E> {
        owner.native().with_effect(grant, work.max(1), |_, effect| run(effect)).unwrap().unwrap()
    }
    fn posted<E: std::fmt::Debug>(owner: &mut NativeSnapshotDecodeOwner<'_, '_>, poll: RetainedWorkPoll<RetainedCloneProgress, E>) {
        match poll {
            RetainedWorkPoll::Complete(turn) => owner.record_progress(turn.result.unwrap()).unwrap(),
            RetainedWorkPoll::Pending { .. } => panic!("local CAD turn unexpectedly parked"),
        }
    }
    fn retire<T: RetireOwned>(owner: &mut NativeSnapshotDecodeOwner<'_, '_>, slot: &mut OwnedSlot<T>) {
        for _ in 0..100_000 {
            if slot.terminal_is_empty() { return; }
            let d = slot.close_demands(BODY).unwrap();
            let mut g = grant(d); g.maximum_copy_bytes = BODY.max(g.maximum_copy_bytes);
            let work = slot.close_work_demand(BODY).unwrap();
            let denied = RetainedCloneGrant { maximum_items: 0, ..g };
            match turn::<OriginalRetirementFailure>(owner, denied, work, |effect| slot.close_step(effect)) {
                RetainedWorkPoll::Complete(turn) => { assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap(), RetainedCloneProgress::default()); },
                RetainedWorkPoll::Pending { .. } => panic!("denied retirement parked"),
            }
            assert_eq!(slot.close_demands(BODY).unwrap(), d);
            let poll = turn::<OriginalRetirementFailure>(owner, g, work, |effect| slot.close_step(effect));
            posted(owner, poll);
        }
        panic!("CAD original owner did not retire");
    }

    #[test]
    fn map_denials_and_cancellation_retain_and_close_original_owners() {
        let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::repo_text!("✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let index = &fixture["referenceIndex"];
        let keys = index["keys"].as_array().unwrap();
        let expected = index["orderedKeys"].as_array().unwrap();
        let mut completed = 0;
        for cut in [Some((0, 0)), Some((1, 0)), Some((2, 0)), Some((3, 0)), Some((4, 0)), Some((5, 0)), Some((6, 0)), Some((7, 5)), Some((9, 0)), None] {
            semio_framework_test_original_snapshot_owners::with_decoding(|owner| {
                let reference = crate::snapshot::CadReference { id: "reference".into(), source_url: "file:///image".into(), media_kind: "image/png".into(), origin: [1.0, -0.0, 3.0], orientation: None, scale: None, width_world: 2.0, hidden: false, locked: false, opacity: None };
                let mut source = Some(FieldValue::Map(keys.iter().map(|key| {
                    let key = key.as_str().unwrap();
                    (key.to_owned(), FieldValue::List(if key == "2" { vec![<crate::snapshot::CadReference as DslField>::to_value(&reference)] } else { Vec::new() }))
                }).collect()));
                let mut cursor = CadReferenceIndexReceiving::default();
                let (mut turns, mut selected_turns) = (0, 0);
                while !cursor.is_ready() && cut.is_none_or(|(phase, count)| cursor.phase != phase || selected_turns < count) {
                    let d = cursor.demands(&source, BODY).unwrap();
                    let OwnedAdvanceSelection::Local { work } = cursor.select_advance(&source, BODY, 1 << 20).unwrap() else { panic!("empty lists must use local receiving turns"); };
                    let g = grant(d);
                    let before = (cursor.phase, cursor.output.value.as_ref().map(|value| value.entries.len()), cursor.order.as_ref().map(|order| (order.sort.snapshot(), order.offset, order.pair, order.checking)));
                    let denied = RetainedCloneGrant { maximum_items: 0, ..g };
                    match turn(owner, denied, work, |effect| cursor.advance_local(&mut source, BODY, effect)) {
                        RetainedWorkPoll::Complete(turn) => { assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap(), RetainedCloneProgress::default()); },
                        RetainedWorkPoll::Pending { .. } => panic!("denied turn parked"),
                    }
                    assert_eq!(cursor.demands(&source, BODY).unwrap(), d);
                    assert_eq!((cursor.phase, cursor.output.value.as_ref().map(|value| value.entries.len()), cursor.order.as_ref().map(|order| (order.sort.snapshot(), order.offset, order.pair, order.checking))), before);
                    let phase = cursor.phase;
                    let poll = turn(owner, g, work, |effect| cursor.advance_local(&mut source, BODY, effect));
                    if cut.is_some_and(|(selected, _)| phase == selected) { selected_turns += 1; }
                    posted(owner, poll); turns += 1; assert!(turns < 100_000);
                }
                if let Some((phase, count)) = cut { assert_eq!(cursor.phase, phase); assert!(selected_turns >= count); }
                if cursor.is_ready() {
                    let mut output = None;
                    let poll = turn(owner, grant(metadata::<()>()), cursor.take_work_demand().unwrap(), |effect| cursor.take_into(&mut output, effect));
                    posted(owner, poll);
                    let value = output.take().unwrap();
                    assert_eq!(value.keys().map(String::as_str).collect::<Vec<_>>(), expected.iter().map(|key| key.as_str().unwrap()).collect::<Vec<_>>());
                    assert_eq!(value.get("2").unwrap()[0], reference);
                    let mut slot = OwnedSlot::default(); *slot.value = Some(value); retire(owner, &mut slot); completed += 1;
                }
                for _ in 0..100_000 {
                    if cursor.terminal_is_empty() { break; }
                    let d = cursor.close_demands(BODY).unwrap();
                    let mut g = grant(d); g.maximum_copy_bytes = BODY.max(g.maximum_copy_bytes);
                    let work = cursor.close_work_demand(BODY).unwrap();
                    let denied = RetainedCloneGrant { maximum_items: 0, ..g };
                    match turn(owner, denied, work, |effect| cursor.close_step(effect)) {
                        RetainedWorkPoll::Complete(turn) => { assert_eq!(turn.work, 0); assert_eq!(turn.result.unwrap(), RetainedCloneProgress::default()); },
                        RetainedWorkPoll::Pending { .. } => panic!("denied cursor close parked"),
                    }
                    assert_eq!(cursor.close_demands(BODY).unwrap(), d);
                    let poll = turn(owner, g, work, |effect| cursor.close_step(effect));
                    posted(owner, poll);
                }
                assert!(cursor.terminal_is_empty());
                let mut remaining = OwnedSlot::default(); *remaining.value = source.take(); retire(owner, &mut remaining);
            });
        }
        assert!(completed > 0);
    }

    #[test]
    fn duplicate_map_refusal_closes_the_original_error_and_partial_output() {
        semio_framework_test_original_snapshot_owners::with_decoding(|owner| {
            let mut source = Some(FieldValue::Map(["z", "a", "z"].into_iter().map(|key| (key.to_owned(), FieldValue::List(Vec::new()))).collect()));
            let mut cursor = CadReferenceIndexReceiving::default();
            let mut refused = false;
            for _ in 0..100_000 {
                let d = cursor.demands(&source, BODY).unwrap();
                let OwnedAdvanceSelection::Local { work } = cursor.select_advance(&source, BODY, 1 << 20).unwrap() else { panic!("empty lists must use local receiving turns"); };
                match turn(owner, grant(d), work, |effect| cursor.advance_local(&mut source, BODY, effect)) {
                    RetainedWorkPoll::Complete(turn) => match turn.result {
                        Ok(progress) => owner.record_progress(progress).unwrap(),
                        Err(error) => {
                            assert_eq!(error.primary.as_ref().unwrap().kind, semio_framework_value::ValueRefusalKind::InvalidValue);
                            owner.record_progress(error.retained_progress()).unwrap();
                            let mut failure = OwnedSlot::default(); *failure.value = Some(error); retire(owner, &mut failure);
                            refused = true; break;
                        },
                    },
                    RetainedWorkPoll::Pending { .. } => panic!("local CAD turn unexpectedly parked"),
                }
            }
            assert!(refused);
            for _ in 0..100_000 {
                if cursor.terminal_is_empty() { break; }
                let d = cursor.close_demands(BODY).unwrap();
                let mut g = grant(d); g.maximum_copy_bytes = BODY.max(g.maximum_copy_bytes);
                let poll = turn(owner, g, cursor.close_work_demand(BODY).unwrap(), |effect| cursor.close_step(effect));
                posted(owner, poll);
            }
            assert!(cursor.terminal_is_empty());
            let mut remaining = OwnedSlot::default(); *remaining.value = source.take(); retire(owner, &mut remaining);
        });
    }

    #[test]
    fn drawing_children_retire_each_original_record_before_the_next_row() {
        let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::repo_text!("✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let rows = fixture["snapshot"]["drawings"].as_array().unwrap();
        let text = |value: &serde_json::Value| value.as_str().unwrap().to_owned();
        let expected: Vec<crate::snapshot::CadDrawingChild> = rows.iter().map(|row| {
            let target = &row["target"];
            let dialect = &target["dialect"];
            let target = semio_framework_artifact_reference::ArtifactRef { artifact_id: text(&target["artifactId"]), dialect: semio_framework_artifact_reference::ArtifactDialect { artifact_kind: text(&dialect["artifactKind"]), standard: text(&dialect["standard"]), subset: text(&dialect["subset"]) } };
            semio_os_kernel::os_store::artifact_child::ArtifactChild::new(text(&row["childId"]), target)
        }).collect();
        assert!(expected.len() > 1);
        semio_framework_test_original_snapshot_owners::with_decoding(|owner| {
            let mut source = Some(FieldValue::List(expected.iter().map(DslField::to_value).collect()));
            let mut cursor = <Vec<crate::snapshot::CadDrawingChild> as DslOwnedReceivingField>::receiving_cursor();
            for _ in 0..100_000 {
                if cursor.is_ready() { break; }
                let d = cursor.demands(&source, BODY).unwrap();
                let OwnedAdvanceSelection::Local { work } = cursor.select_advance(&source, BODY, 1 << 20).unwrap() else { panic!("drawing handle must use local receiving turns"); };
                let poll = turn(owner, grant(d), work, |effect| cursor.advance_local(&mut source, BODY, effect));
                posted(owner, poll);
            }
            assert!(cursor.is_ready());
            let mut output = None;
            let poll = turn(owner, grant(metadata::<()>()), cursor.take_work_demand().unwrap(), |effect| cursor.take_into(&mut output, effect));
            posted(owner, poll);
            let value = output.take().unwrap(); assert_eq!(value, expected);
            let mut result = OwnedSlot::default(); *result.value = Some(value); retire(owner, &mut result);
            for _ in 0..100_000 {
                if cursor.terminal_is_empty() { break; }
                let d = cursor.close_demands(BODY).unwrap(); let mut g = grant(d); g.maximum_copy_bytes = BODY.max(g.maximum_copy_bytes);
                let poll = turn(owner, g, cursor.close_work_demand(BODY).unwrap(), |effect| cursor.close_step(effect)); posted(owner, poll);
            }
            assert!(cursor.terminal_is_empty());
            let mut remaining = OwnedSlot::default(); *remaining.value = source.take(); retire(owner, &mut remaining);
        });
    }

    #[test]
    fn ordering_uses_the_neutral_sqlite_corpus_and_refuses_duplicates() {
        let fixture: serde_json::Value = serde_json::from_str(semio_framework_test_fixtures::repo_text!("✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🪶️sqlite/📸️snapshot/🧪️tests/🧫️fixtures/🔣️.json")).unwrap();
        let index = &fixture["referenceIndex"];
        let keys = index["keys"].as_array().unwrap();
        let expected = index["orderedKeys"].as_array().unwrap();
        let mut entries: Vec<Entry> = keys.iter().map(|key| (key.as_str().unwrap().to_owned(), Vec::new())).collect();
        let mut order = KeyOrder::new(entries.len());
        let mut completed = false;
        for _ in 0..10000 { if order.step(&mut entries).unwrap() { completed = true; break; } }
        assert!(completed);
        assert_eq!(entries.iter().map(|entry| entry.0.as_str()).collect::<Vec<_>>(), expected.iter().map(|key| key.as_str().unwrap()).collect::<Vec<_>>());
        entries.push((entries[0].0.clone(), Vec::new()));
        let mut order = KeyOrder::new(entries.len());
        let mut refused = false;
        for _ in 0..10000 { match order.step(&mut entries) { Err(_) => { refused = true; break; }, Ok(true) => break, Ok(false) => {} } }
        assert!(refused);
    }
}
