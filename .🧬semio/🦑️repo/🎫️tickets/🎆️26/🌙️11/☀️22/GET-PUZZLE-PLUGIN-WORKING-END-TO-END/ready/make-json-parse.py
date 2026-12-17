# 🛠️ Builds ready/json-parse.new.rs from the live json-parse file: parse pump census, one capture charge per pump, named stop causes. Usage: python3 make-json-parse.py <json-parse file> <out file>
import sys, hashlib
src, out = sys.argv[1], sys.argv[2]
s = open(src).read()
open(out + ".base.md5", "w").write(hashlib.md5(s.encode()).hexdigest() + "\n")
census = '''/// 🛑️ Why one parse pump ended; the index into [`PuzzleParseCensus::stops`].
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

'''
anchor = "/// 🧭️ What one parse turn settled."
assert s.count(anchor) == 1
s = s.replace(anchor, census + anchor, 1)
a = s.index("        let ran = cx.with_native_receiving")
b = s.index("        if ran {")
body = '''        let ran = cx.with_native_receiving(&mut scope, |control, grant| {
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
'''
s = s[:a] + body + s[b:]
open(out, "w").write(s)
