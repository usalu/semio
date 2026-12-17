//! ⏱️ Drives the production `funded` receiver loop of the flow host session: one extension reply folds in work proportional to its size and to the grant, never to the number of units a step may spend one at a time.

use semio_framework_job::{close_original_effect_step, Generation, OperationId, OriginalJobFixtureCaller};
use semio_framework_value::{retained_clone::RetainedCloneGrant, DslValue, Number, RetainedWorkPoll, RetirementDemand};
use semio_os_flow_host_session::{funded, FlowEvalSession, FlowEvaluationReplyAddress, FlowEvaluationReplyReceiver, PreviewEvalPhase, PreviewEvalProgress};

const BUDGET: usize = 48;
const BODY: usize = 64;
const WINDOW: &str = "preview";
const KIND: &str = "world3d";

fn grant(demand: RetirementDemand, items: usize) -> RetainedCloneGrant {
    let room = if items > 1 { 1 << 20 } else { 0 };
    RetainedCloneGrant { maximum_items: items, maximum_copy_bytes: demand.copy_bytes.max(BODY).max(room >> 4), maximum_capacity_bytes: demand.capacity_bytes.max(room), maximum_release_bytes: demand.release_bytes.max(room), maximum_depth: demand.depth.max(1).max(if items > 1 { 64 } else { 0 }) }
}

fn clock() -> Option<u64> {
    Some(1)
}

fn caller() -> OriginalJobFixtureCaller {
    let stock = RetainedCloneGrant { maximum_items: 16_000_000, maximum_copy_bytes: 1 << 30, maximum_capacity_bytes: 1 << 30, maximum_release_bytes: 1 << 30, maximum_depth: 4096 };
    OriginalJobFixtureCaller::admit(OperationId(706), Generation(9), stock, clock, 1500, 16_000_000)
}

fn output(entries: usize) -> DslValue {
    let mut rows = vec![("solid".to_owned(), DslValue::Object(vec![("$schema".to_owned(), DslValue::String("brep".into())), ("handle".to_owned(), DslValue::String("brep:original".into()))]))];
    rows.extend((0..entries).map(|index| (format!("n{index:05}"), DslValue::Number(Number::UInt(index as u64)))));
    DslValue::Object(rows)
}

#[derive(Default, Debug)]
struct Fold {
    steps: usize,
    items: usize,
    by_phase: [usize; 16],
    micros: u128,
}

fn fold(session: &mut FlowEvalSession, caller: &mut OriginalJobFixtureCaller, hash: u64, progress: PreviewEvalProgress, done: bool, output: Option<DslValue>, items: usize) -> Fold {
    let address = FlowEvaluationReplyAddress { node_hash: hash, window_id: WINDOW, window_kind_id: KIND };
    let intake = grant(FlowEvaluationReplyReceiver::native_intake_demands(), 1);
    let mut receiver = caller.turn(intake, |cx| Ok(FlowEvaluationReplyReceiver::from_native_parts(progress, done, !done, output, cx).unwrap_or_else(|_| panic!("reply intake")))).unwrap();
    let mut counts = Fold::default();
    let started = std::time::Instant::now();
    while !receiver.terminal_is_empty() {
        assert!(counts.steps < 4_000_000, "reply fold does not terminate");
        counts.by_phase[usize::from(receiver.test_diagnostic().phase).min(15)] += 1;
        let step = grant(receiver.next_demands(session, BODY, WINDOW).unwrap(), items);
        caller.turn(step, |cx| funded(cx, |cx| receiver.step(session, &address, cx))).unwrap();
        counts.steps += 1;
        counts.items += caller.receipt().copied_items;
    }
    counts.micros = started.elapsed().as_micros();
    assert!(receiver.test_diagnostic().received);
    counts
}

fn close_session(session: &mut FlowEvalSession, caller: &mut OriginalJobFixtureCaller) {
    session.begin_close();
    for _ in 0..65_536 {
        if session.terminal_is_empty() { break }
        let demand = RetirementDemand { copy_bytes: session.next_close_copy_byte_demand().unwrap(), capacity_bytes: session.next_close_capacity_byte_demand(BODY).unwrap(), release_bytes: session.next_close_release_byte_demand().unwrap(), depth: session.next_close_depth_demand().unwrap() };
        caller.retirement_turn(grant(demand, 1), |cx| close_original_effect_step(cx, demand, |effect| RetainedWorkPoll::Complete(session.retire_source_step(effect)))).unwrap();
    }
    assert!(session.terminal_is_empty());
}

fn working(done: u64) -> PreviewEvalProgress {
    PreviewEvalProgress { units_done: done, units_total: 100, phase: PreviewEvalPhase::Computing }
}

fn complete() -> PreviewEvalProgress {
    PreviewEvalProgress { units_done: 100, units_total: 100, phase: PreviewEvalPhase::Complete }
}

fn session_with_seven_nodes(caller: &mut OriginalJobFixtureCaller) -> FlowEvalSession {
    let mut session = FlowEvalSession::new();
    for node in 1..=7 {
        fold(&mut session, caller, node, working(1), false, None, BUDGET);
    }
    session
}

fn report(label: &str, fold: &Fold) {
    eprintln!("{label}: steps={} items={} phases={:?} micros={}", fold.steps, fold.items, &fold.by_phase[..13], fold.micros);
}

#[test]
fn a_progress_reply_folds_in_a_constant_number_of_budget_steps() {
    let mut caller = caller();
    let mut session = session_with_seven_nodes(&mut caller);
    let counts = fold(&mut session, &mut caller, 3, working(40), false, None, BUDGET);
    report("working", &counts);
    assert!(counts.steps <= 2 + counts.items / BUDGET, "a progress reply took {} steps; phases {:?}", counts.steps, &counts.by_phase[..13]);
    close_session(&mut session, &mut caller);
    let stock = caller.stock();
    caller.retire(stock);
}

#[test]
fn a_completed_reply_folds_in_steps_proportional_to_its_size_over_the_budget() {
    let mut caller = caller();
    let mut taken = Vec::new();
    for entries in [8usize, 64, 512] {
        let mut session = session_with_seven_nodes(&mut caller);
        let counts = fold(&mut session, &mut caller, 3, complete(), true, Some(output(entries)), BUDGET);
        report(&format!("complete n={entries}"), &counts);
        taken.push((entries, counts));
        close_session(&mut session, &mut caller);
    }
    for (entries, counts) in &taken {
        let bound = 8 + 2 * counts.items / BUDGET;
        assert!(counts.steps <= bound, "{entries} entries took {} steps for {} items over budget {BUDGET}, bound {bound}; phases {:?}", counts.steps, counts.items, &counts.by_phase[..13]);
    }
    let (small, large) = (&taken[1], &taken[2]);
    let growth = large.1.items as f64 / small.1.items as f64;
    assert!(growth <= (large.0 as f64 / small.0 as f64) * 1.5, "work grows super-linearly: {growth}");
    let per_entry: Vec<f64> = taken.iter().map(|(entries, counts)| counts.items as f64 / *entries as f64).collect();
    assert!(per_entry[2] <= per_entry[0] * 1.25, "per-entry retire/update units are not amortized O(1): {per_entry:?} for {:?} entries", [8, 64, 512]);
    let stock = caller.stock();
    caller.retire(stock);
}

#[test]
fn decoder_phases() {
    let mut caller = caller();
    for entries in [8usize, 64] {
        let mut decoder = neural_engine::retirement::RetainedDictionaryInput::new(output(entries));
        let mut tags = std::collections::BTreeMap::new();
        let (mut steps, mut items) = (0usize, 0usize);
        loop {
            let demand = RetirementDemand { copy_bytes: decoder.next_copy_byte_demand().unwrap(), capacity_bytes: decoder.next_capacity_byte_demand(BODY).unwrap(), release_bytes: decoder.next_release_byte_demand().unwrap(), depth: decoder.next_depth_demand().unwrap() };
            let step = caller.turn(grant(demand, 1), |cx| { let funded = cx.with_original_effect(grant(demand, 1), |_, effect| decoder.step(effect))?; Ok(funded) }).unwrap().expect("funded").0.unwrap();
            steps += 1;
            items += step.progress.copied_items;
            *tags.entry(decoder.progress().2).or_insert(0usize) += 1;
            if step.dictionary.is_some() { std::mem::forget(step); break }
            assert!(steps < 1_000_000);
        }
        eprintln!("decoder n={entries}: steps={steps} items={items} tags={tags:?}");
        decoder.cancel();
        while !decoder.terminal_is_empty() {
            let demand = RetirementDemand { copy_bytes: decoder.next_close_copy_byte_demand().unwrap(), capacity_bytes: decoder.next_close_capacity_byte_demand(BODY).unwrap(), release_bytes: decoder.next_close_release_byte_demand().unwrap(), depth: decoder.next_close_depth_demand().unwrap() };
            caller.retirement_turn(grant(demand, 1), |cx| close_original_effect_step(cx, demand, |effect| decoder.close_step(BODY, effect))).unwrap();
        }
    }
    let stock = caller.stock();
    caller.retire(stock);
}
