//! 🧪️ The streamed decoder takes as many slices as one step pays for and stops on cancellation.
use super::*;
use semio_framework_job::{Generation, OperationId, OriginalJobFixtureCaller, OriginalTurnFailure};
use semio_framework_value::RetainedCloneGrant;
use std::sync::{Arc, atomic::{AtomicUsize, Ordering}};

struct Counted(Arc<AtomicUsize>, u64);
impl NaturalFileStream<usize> for Counted {
    fn push(&mut self, chunk: &[u8]) -> Result<(), MediaError> { self.0.fetch_add(chunk.len(), Ordering::Relaxed); Ok(()) }
    fn finish(&mut self) -> Result<Option<usize>, MediaError> {
        self.1 = self.1.saturating_sub(1);
        Ok((self.1 == 0).then(|| self.0.load(Ordering::Relaxed)))
    }
}

fn grant() -> RetainedCloneGrant { RetainedCloneGrant { maximum_items: 128, maximum_copy_bytes: 1 << 20, maximum_capacity_bytes: 1 << 20, maximum_release_bytes: 1 << 20, maximum_depth: 64 } }

fn decoder(law: &serde_json::Value, row: &serde_json::Value, seen: &Arc<AtomicUsize>) -> StreamedNaturalDecodeCursor<usize> {
    let slice = law["sliceBytes"].as_u64().unwrap();
    let length = row["length"].as_u64().unwrap() as usize;
    let contract = semio_framework::ToolExecutionContract::resumable(1, 8_192, slice, 1 << 25, 7_500, 1, 1);
    StreamedNaturalDecodeCursor::new(Some(vec![7; length]), None, length, contract, Box::new(Counted(seen.clone(), row["finishSteps"].as_u64().unwrap_or(1))))
}

fn step(caller: &mut OriginalJobFixtureCaller, cursor: &mut StreamedNaturalDecodeCursor<usize>, fuel: u64) -> Option<usize> {
    let mut outcome = None;
    caller.turn(grant(), |cx| cx.with_original_work_loan(fuel, u64::MAX, |cx| {
        outcome = Some(cursor.advance(cx));
        Ok::<(), OriginalTurnFailure>(())
    })).unwrap();
    match outcome.unwrap() {
        Ok(NaturalFileDecodeStep::Complete { snapshot, .. }) => Some(snapshot),
        Ok(_) => None,
        Err(_) => panic!("streamed decoder refused"),
    }
}

fn caller() -> OriginalJobFixtureCaller {
    let mut caller = OriginalJobFixtureCaller::admit(OperationId(912), Generation(1), grant(), semio_framework_job::default_now_us, u64::MAX, 1 << 20);
    caller.retain_dispatch().unwrap();
    caller
}

#[test]
fn a_step_takes_every_slice_its_budget_pays_for() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚰️streamed-decode/🔣️.json")).unwrap();
    for row in law["cases"].as_array().unwrap() {
        let seen = Arc::new(AtomicUsize::new(0));
        let mut cursor = decoder(&law, row, &seen);
        let mut caller = caller();
        let mut steps = 0;
        let decoded = loop {
            steps += 1;
            if let Some(decoded) = step(&mut caller, &mut cursor, row["fuel"].as_u64().unwrap()) { break decoded; }
            assert!(steps < 1_000, "{}", row["id"]);
        };
        assert_eq!(decoded as u64, row["length"].as_u64().unwrap(), "{}", row["id"]);
        assert_eq!(steps, row["steps"].as_u64().unwrap(), "{}", row["id"]);
        caller.retire(grant());
    }
}

#[test]
fn a_cancelled_step_reads_nothing_more() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚰️streamed-decode/🔣️.json")).unwrap();
    let row = &law["cancelled"];
    let seen = Arc::new(AtomicUsize::new(0));
    let mut cursor = decoder(&law, row, &seen);
    let mut caller = caller();
    assert_eq!(step(&mut caller, &mut cursor, row["fuel"].as_u64().unwrap()), None);
    caller.cancel().cancel_now();
    assert_eq!(step(&mut caller, &mut cursor, row["fuel"].as_u64().unwrap()), None);
    assert_eq!(seen.load(Ordering::Relaxed) as u64, row["consumed"].as_u64().unwrap());
    caller.retire(grant());
}

#[test]
fn a_declaration_names_its_action_extension_and_media_type() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚰️streamed-decode/🔣️.json")).unwrap();
    let spec = FileActionSpec { action: "importPlan", accept: ".dxf, .pdf", media_type: "application/octet-stream", maximum_bytes: 1 };
    for row in law["declarations"].as_array().unwrap() {
        let declared = spec.declares(row["action"].as_str().unwrap(), row["extension"].as_str().unwrap(), row["mediaType"].as_str().unwrap());
        assert_eq!(declared.is_some(), row["declared"].as_bool().unwrap(), "{row}");
    }
}

struct Demanding { demand: RetirementDemand, entered: Arc<AtomicUsize> }
impl NaturalFileDecodeCursor<usize> for Demanding {
    fn next_work_demand(&self) -> Result<Option<RetirementDemand>, ValueError> { Ok(Some(self.demand)) }
    fn advance(&mut self, _: &mut semio_framework_job::StepContext<'_>) -> Result<NaturalFileDecodeStep<usize>, NaturalFileDecodeFailure> {
        self.entered.fetch_add(1, Ordering::Relaxed);
        Ok(NaturalFileDecodeStep::Complete { snapshot: 7, progress: Default::default() })
    }
    fn begin_close(&mut self) {}
    fn close_step(&mut self, _: &mut semio_framework_value::RetainedAllocationEffect<'_>) -> Result<PluginLifecycleStep, ValueError> { Ok(PluginLifecycleStep::Complete(Default::default())) }
    fn retirement_demands(&self, _: usize) -> Result<RetirementDemand, ValueError> { Ok(Default::default()) }
    fn terminal_is_empty(&self) -> bool { true }
}

#[test]
fn natural_decode_demand_yields_for_a_narrow_turn_and_refuses_impossible_source_capacity() {
    let law: serde_json::Value = serde_json::from_str(include_str!("../../🧫️fixtures/🚰️streamed-decode/demand.json")).unwrap();
    let entered = Arc::new(AtomicUsize::new(0));
    let demand = RetirementDemand { capacity_bytes: law["demandCapacity"].as_u64().unwrap() as usize, depth: 1, ..Default::default() };
    let mut cursor = Demanding { demand, entered: entered.clone() };
    let mut caller = caller();
    caller.turn(grant(), |cx| {
        let short = RetainedCloneGrant { maximum_capacity_bytes: law["shortCapacity"].as_u64().unwrap() as usize, ..cx.retained_grant() };
        cx.narrow_original_work_budget(semio_framework_job::StepBudget::new(cx.fuel_remaining(), cx.deadline_us(), short))?;
        assert!(matches!(cursor.advance_funded(cx), Ok(NaturalFileDecodeStep::Yield)));
        assert_eq!(entered.load(Ordering::Relaxed), 0);
        Ok::<(), OriginalTurnFailure>(())
    }).unwrap();
    caller.turn(grant(), |cx| {
        assert!(matches!(cursor.advance_funded(cx), Ok(NaturalFileDecodeStep::Complete { snapshot: 7, .. })));
        assert_eq!(entered.load(Ordering::Relaxed), 1);
        Ok::<(), OriginalTurnFailure>(())
    }).unwrap();
    cursor.demand.capacity_bytes = law["impossibleCapacity"].as_u64().unwrap() as usize;
    caller.turn(grant(), |cx| {
        assert!(cx.original_source_total_grant().maximum_capacity_bytes <= law["sourceCapacity"].as_u64().unwrap() as usize);
        assert!(matches!(cursor.advance_funded(cx), Err(NaturalFileDecodeFailure::Original(_))));
        assert_eq!(entered.load(Ordering::Relaxed), 1);
        Ok::<(), OriginalTurnFailure>(())
    }).unwrap();
    caller.retire(grant());
}

#[test]
fn streamed_admission_rejects_split_owners_before_constructing_the_stream() {
    let contract = semio_framework::ToolExecutionContract::resumable(1, 8192, 4, 1024, 7500, 1, 1);
    let mut caller = caller();
    let mut receiving = Some(NaturalFileDecodeOwner::Controlled(Box::new(Demanding {
        demand: Default::default(), entered: Arc::new(AtomicUsize::new(0)),
    })));
    let mut bytes = Some(vec![7]);
    let mut pages = None;
    let never_build = || -> Box<dyn NaturalFileStream<usize>> { panic!("unexpected decoder construction") };

    caller.turn(grant(), |cx| {
        let refusal = admit_streamed_natural_decode(&mut bytes, &mut pages, contract, never_build, &mut receiving, cx);
        assert!(refusal.is_err());
        assert_eq!(bytes.as_deref(), Some([7].as_slice()));
        assert!(receiving.is_some());
        bytes = None;
        assert!(admit_streamed_natural_decode(&mut bytes, &mut pages, contract, never_build, &mut receiving, cx)?);
        Ok::<(), OriginalTurnFailure>(())
    }).unwrap();

    receiving = None;
    bytes = Some(vec![8]);
    pages = Some(NaturalFilePagedSource::empty());
    caller.turn(grant(), |cx| {
        assert!(admit_streamed_natural_decode(&mut bytes, &mut pages, contract, never_build, &mut receiving, cx).is_err());
        assert_eq!(bytes.as_deref(), Some([8].as_slice()));
        assert!(pages.is_some());
        assert!(receiving.is_none());
        Ok::<(), OriginalTurnFailure>(())
    }).unwrap();
    caller.retire(grant());
}

#[test]
fn the_fallible_stream_builder_only_runs_in_a_funded_turn() {
    let contract = semio_framework::ToolExecutionContract::resumable(1, 8192, 4, 1024, 7500, 1, 1);
    let mut caller = caller();
    let mut bytes = Some(vec![7]);
    let mut pages = None;
    let mut receiving = None;
    let entered = AtomicUsize::new(0);
    let refuse = || -> Result<Box<dyn NaturalFileStream<usize>>, &str> {
        entered.fetch_add(1, Ordering::Relaxed);
        Err("original action refusal")
    };
    caller.turn(grant(), |cx| {
        let short = RetainedCloneGrant { maximum_capacity_bytes: 0, ..cx.retained_grant() };
        cx.narrow_original_work_budget(semio_framework_job::StepBudget::new(cx.fuel_remaining(), cx.deadline_us(), short))?;
        assert!(matches!(try_admit_streamed_natural_decode(&mut bytes, &mut pages, contract, refuse, &mut receiving, cx)?, StreamedNaturalAdmission::Pending));
        assert_eq!(entered.load(Ordering::Relaxed), 0);
        Ok::<(), OriginalTurnFailure>(())
    }).unwrap();
    caller.turn(grant(), |cx| {
        assert!(matches!(try_admit_streamed_natural_decode(&mut bytes, &mut pages, contract, refuse, &mut receiving, cx)?, StreamedNaturalAdmission::Refused("original action refusal")));
        assert_eq!(entered.load(Ordering::Relaxed), 1);
        assert_eq!(bytes.as_deref(), Some([7].as_slice()));
        assert!(receiving.is_none());
        Ok::<(), OriginalTurnFailure>(())
    }).unwrap();
    caller.cancel().cancel_now();
    caller.turn(grant(), |cx| {
        assert!(matches!(try_admit_streamed_natural_decode(&mut bytes, &mut pages, contract, refuse, &mut receiving, cx)?, StreamedNaturalAdmission::Pending));
        assert_eq!(entered.load(Ordering::Relaxed), 1);
        Ok::<(), OriginalTurnFailure>(())
    }).unwrap();
    caller.retire(grant());
}
