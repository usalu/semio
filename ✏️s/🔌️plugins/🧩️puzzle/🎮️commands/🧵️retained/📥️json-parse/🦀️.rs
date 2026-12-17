//! 📥️ The resumable, funded JSON parse every puzzle import advances one bounded turn at a time, driven by the framework's own grammar cursor.

use semio_framework_job::{OriginalTurnFailure, StepContext};
use semio_framework_pack_json::{JsonError, JsonGrammarCursor, JsonMemberPolicy};
use semio_framework_value::{DslValue, RetainedCloneGrant, RetainedCloneProgress, RetainedCloneStep, RetainedWorkOutcome, ValueError};

/// 🛑️ Why one parse pump ended; the index into [`PuzzleParseCensus::stops`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PuzzleParseStop {
    Parsed,
    Refused,
    Units,
    Items,
    Copy,
    Admission,
    Yielded,
    Idle,
}

/// 🔭️ Work counters of every parse pump on this thread, read by the laws that count work instead of time: items the pump was granted and spent, grammar units done, grammar cursor calls, and why each pump ended. `pending_*` count only pumps that ended with input left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PuzzleParseCensus {
    pub pumps: u64,
    pub units: u64,
    pub cursor_steps: u64,
    pub granted_items: u64,
    pub spent_items: u64,
    pub pending_pumps: u64,
    pub pending_granted_items: u64,
    pub pending_spent_items: u64,
    pub stops: [u64; 8],
}

impl PuzzleParseCensus {
    /// ➖️ The work done between an earlier reading and this one.
    pub fn since(self, earlier: Self) -> Self {
        let mut stops = self.stops;
        for (stop, before) in stops.iter_mut().zip(earlier.stops) {
            *stop -= before;
        }
        Self {
            pumps: self.pumps - earlier.pumps,
            units: self.units - earlier.units,
            cursor_steps: self.cursor_steps - earlier.cursor_steps,
            granted_items: self.granted_items - earlier.granted_items,
            spent_items: self.spent_items - earlier.spent_items,
            pending_pumps: self.pending_pumps - earlier.pending_pumps,
            pending_granted_items: self.pending_granted_items - earlier.pending_granted_items,
            pending_spent_items: self.pending_spent_items - earlier.pending_spent_items,
            stops,
        }
    }
}

thread_local! {
    static CENSUS: std::cell::Cell<PuzzleParseCensus> = const { std::cell::Cell::new(PuzzleParseCensus { pumps: 0, units: 0, cursor_steps: 0, granted_items: 0, spent_items: 0, pending_pumps: 0, pending_granted_items: 0, pending_spent_items: 0, stops: [0; 8] }) };
}

/// 📈️ The parse pump counters of this thread so far; subtract two readings with [`PuzzleParseCensus::since`] to count one import.
pub fn puzzle_parse_census() -> PuzzleParseCensus {
    CENSUS.with(std::cell::Cell::get)
}

fn record_pump(granted_items: usize, spent_items: usize, units: u64, cursor_steps: u64, stop: PuzzleParseStop) {
    CENSUS.with(|cell| {
        let mut census = cell.get();
        census.pumps += 1;
        census.units += units;
        census.cursor_steps += cursor_steps;
        census.granted_items += granted_items as u64;
        census.spent_items += spent_items as u64;
        census.stops[stop as usize] += 1;
        if !matches!(stop, PuzzleParseStop::Parsed | PuzzleParseStop::Refused) {
            census.pending_pumps += 1;
            census.pending_granted_items += granted_items as u64;
            census.pending_spent_items += spent_items as u64;
        }
        cell.set(census);
    });
}

/// 🧭️ What one parse turn settled.
pub enum PuzzleJsonParseTurn {
    Pending,
    Complete(DslValue),
    Refused,
}

/// 📥️ One JSON text parsed into a [`DslValue`] across many funded turns, owned inline so the work frame quotes its birth, with the framework's grammar cursor holding every partial token between turns.
#[derive(semio_framework_value::RetireOwned)]
pub struct PuzzleJsonParse {
    cursor: JsonGrammarCursor<DslValue>,
    error: Option<JsonError>,
}

impl Default for PuzzleJsonParse {
    fn default() -> Self {
        Self { cursor: JsonGrammarCursor::new(JsonMemberPolicy::Reject), error: None }
    }
}

impl PuzzleJsonParse {
    /// 🧯️ Whether the text was refused as not well-formed JSON.
    pub fn refused(&self) -> bool {
        self.error.is_some()
    }

    /// 📏️ Quotes the next turn's entry demand against the source text.
    pub fn demands(&self, text: &str) -> Result<semio_framework_value::RetirementDemand, ValueError> {
        self.cursor.normal_step_demands(text).map_err(|error| ValueError::literal(error.kind(), "puzzle JSON demand refused"))
    }

    /// ⏱️ Advances at most `maximum_units` grammar units of `text` under the turn's own grant; a grammar error is an answer ([`PuzzleJsonParseTurn::Refused`]), never a fault.
    pub fn advance(&mut self, text: &str, maximum_units: u64, cx: &mut StepContext<'_>) -> Result<PuzzleJsonParseTurn, OriginalTurnFailure> {
        let lost = || ValueError::invariant("puzzle JSON parse lost its native receiving scope");
        let issued = cx.retained_grant();
        let capture = size_of::<Option<DslValue>>() + size_of::<Option<JsonError>>();
        let units = semio_framework_value::nested_work_ceiling(cx.fuel_remaining(), maximum_units).max(1);
        let (mut scope, mut stepped, mut parsed) = (None, None, None);
        let (cursor, error) = (&mut self.cursor, &mut self.error);
        let ran = cx.with_native_receiving(&mut scope, |control, grant| {
            let idle = || RetainedWorkOutcome::<RetainedCloneStep, ValueError> { result: Ok(RetainedCloneStep::Progress(Default::default())), work: 0 };
            let (mut spent, mut work_done, mut steps) = (RetainedCloneProgress::default(), 0u64, 0u64);
            let mut stop = PuzzleParseStop::Copy;
            if grant.maximum_copy_bytes >= capture {
                let working = RetainedCloneGrant { maximum_copy_bytes: grant.maximum_copy_bytes - capture, ..grant };
                loop {
                    let remaining = RetainedCloneGrant {
                        maximum_items: working.maximum_items.saturating_sub(spent.copied_items),
                        maximum_copy_bytes: working.maximum_copy_bytes.saturating_sub(spent.copied_bytes),
                        maximum_capacity_bytes: working.maximum_capacity_bytes.saturating_sub(spent.retained_capacity_bytes),
                        maximum_release_bytes: working.maximum_release_bytes.saturating_sub(spent.released_bytes),
                        ..working
                    };
                    let left = units.saturating_sub(work_done);
                    if left == 0 {
                        stop = PuzzleParseStop::Units;
                        break;
                    }
                    if remaining.maximum_items == 0 {
                        stop = PuzzleParseStop::Items;
                        break;
                    }
                    let demand = cursor.normal_step_demands(text).map_err(|error| ValueError::literal(error.kind(), "puzzle JSON demand refused"))?;
                    if !semio_framework_value::retained_clone::retained_clone_grant_admits(remaining, demand) {
                        stop = if remaining.maximum_copy_bytes < demand.copy_bytes { PuzzleParseStop::Copy } else { PuzzleParseStop::Admission };
                        break;
                    }
                    let Some(result) = control.with_effect(remaining, left, |control, effect| cursor.step(text, usize::try_from(left).unwrap_or(usize::MAX), control, effect))? else {
                        stop = PuzzleParseStop::Yielded;
                        break;
                    };
                    steps += 1;
                    let work = cursor.last_turn_work();
                    spent = spent.checked_add(cursor.normal_step_progress())?;
                    work_done = work_done.saturating_add(work);
                    match result {
                        Ok(Some(value)) => {
                            parsed = Some(value);
                            stop = PuzzleParseStop::Parsed;
                            break;
                        }
                        Ok(None) => {}
                        Err(refusal) => {
                            *error = Some(refusal);
                            stop = PuzzleParseStop::Refused;
                            break;
                        }
                    }
                    if work == 0 {
                        stop = PuzzleParseStop::Idle;
                        break;
                    }
                }
                if steps > 0 {
                    spent.copied_bytes += capture;
                }
            }
            record_pump(grant.maximum_items, spent.copied_items, work_done, steps, stop);
            stepped = Some(if work_done == 0 && spent == RetainedCloneProgress::default() { idle() } else { RetainedWorkOutcome { result: Ok(RetainedCloneStep::Progress(spent)), work: work_done.into() } });
            Ok(())
        })?;
        if ran {
            let scope = scope.ok_or_else(lost)?;
            if scope.source_refusal.is_some() || scope.call.is_err() {
                return Err(ValueError::invariant("puzzle JSON native receiving scope refused").with_retained_progress(scope.retained_progress()).into());
            }
            let turn = stepped.ok_or_else(lost)?;
            let effects = match &turn.result {
                Ok(step) => step.progress(),
                Err(refusal) => refusal.retained_progress(),
            };
            let receipt = cx.consume_receiving_retained(issued, effects);
            cx.consume_fuel(u64::try_from(turn.work).unwrap_or(u64::MAX));
            receipt?;
        }
        Ok(match parsed {
            _ if self.error.is_some() => PuzzleJsonParseTurn::Refused,
            Some(value) => PuzzleJsonParseTurn::Complete(value),
            None => PuzzleJsonParseTurn::Pending,
        })
    }
}
