"""📏️ Says where the load units of the live guest come from: every parent decode that starts (bytes, grant, fuel), its steps, items and
unmoved steps per decoder phase, the items per ladder call, the counter's terms at every phase change of a load (also when it ends), and the hydration's moves and fold units per hydration phase. Needs `decode-batch`.
`--root <tree>`, `--check`, `--remove` takes it out again. Files are replaced atomically."""
import os, pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1] if "--root" in sys.argv else "/Users/ueli/Documents/semio")
modules = root / "🧰️framework/🛍️products/💻️os/🔨️modules"
history = modules / "📡️spr/📜️history/🦀️.rs"
ladder = modules / "🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs"
ANCHOR = "    /// ⛽️ Keeps the selected child's actual work visible even when its result refuses."
STEP = "        let left=semio_plugin_reactor_app::remaining_plugin_turn_grant(grant,progress);\n"
AFTER = "        progress=progress.checked_add(step)?;\n"
BATCH = "/// 🚜️ Takes history decoder steps until"
RETURN = "            return Ok(HistoryDecodeBatch{"
PHASES = "        match active.phase {\n            ActiveDocumentArchiveLoadPhase::DecodeParent => {\n                let archive"
TRACE = """/// 📏️ Steps, items and unmoved steps per decoder phase (row 16: anything else) of the parent decode under way, then its ladder calls
/// (row 17: calls, items, calls without items).
static PARENT_DECODE_TRACE: [[std::sync::atomic::AtomicU64; 3]; 18] = [const { [const { std::sync::atomic::AtomicU64::new(0) }; 3] }; 18];

/// 📏️ Adds one decoder step, and prints and clears the counts once the history is ready.
fn trace_parent_decode(phase: u8, items: usize, moved: bool, ready: bool) {
    use std::sync::atomic::Ordering::Relaxed;
    let row = &PARENT_DECODE_TRACE[usize::from(phase).min(16)];
    row[0].fetch_add(1, Relaxed);
    row[1].fetch_add(items as u64, Relaxed);
    row[2].fetch_add(u64::from(!moved), Relaxed);
    if ready {
        let calls = &PARENT_DECODE_TRACE[17];
        let (count, sum, empty) = (calls[0].swap(0, Relaxed), calls[1].swap(0, Relaxed), calls[2].swap(0, Relaxed));
        let rows = PARENT_DECODE_TRACE[..17].iter().enumerate().map(|(phase, row)| (phase, row[0].swap(0, Relaxed), row[1].swap(0, Relaxed), row[2].swap(0, Relaxed))).filter(|row| row.1 > 0).map(|(phase, steps, items, unmoved)| format!("phase{phase}={steps}/{items}/{unmoved}")).collect::<Vec<_>>();
        eprintln!("[load-units] parent decode ready: calls={count} items={sum} calls-without-items={empty}; steps/items/unmoved: {}", rows.join(" "));
    }
}

/// 📏️ Adds one ladder call of the parent decode.
fn trace_parent_call(items: usize) {
    use std::sync::atomic::Ordering::Relaxed;
    let calls = &PARENT_DECODE_TRACE[17];
    calls[0].fetch_add(1, Relaxed);
    calls[1].fetch_add(items as u64, Relaxed);
    calls[2].fetch_add(u64::from(items == 0), Relaxed);
}

"""
PHASE_PRINT = """        {
            static LAST_LOAD_PHASE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(u64::MAX);
            let key = (active.operation << 8) | active.phase as u64;
            if LAST_LOAD_PHASE.swap(key, std::sync::atomic::Ordering::Relaxed) != key {
                eprintln!("[load-units] load {} enters {:?}: completed={} total={} decoded={}", active.operation, active.phase, active.completed, active.total, active.decoded);
            }
        }
"""
STARTS = """    if decoder.frontier_phase()==0{let cx=turn.actual.try_lock().ok().map(|cx|cx.fuel_remaining());eprintln!("[load-units] parent decode starts: bytes={} fuel={cx:?} items={} copy={} capacity={} release={}",source.original_source_identity().extent,grant.maximum_items,grant.maximum_copy_bytes,grant.maximum_capacity_bytes,grant.maximum_release_bytes);}
"""
LOOP = "    let mut progress=RetainedCloneProgress::default();\n    let(mut performed,mut observed)=(0u128,0u128);\n"
edits = [
    (history, ANCHOR, """    /// 🧭️ The decoder phase the next step starts in; 255 once the decoder owner was taken.
    pub fn frontier_phase(&self) -> u8 { self.decoder.as_ref().map_or(u8::MAX, RetainedHistorySourceDecode::phase) }

""" + ANCHOR),
    (ladder, BATCH, TRACE + BATCH),
    (ladder, LOOP, STARTS + LOOP),
    (ladder, STEP, STEP + "        let phase=decoder.frontier_phase();\n"),
    (ladder, AFTER, AFTER + "        trace_parent_decode(phase,step.copied_items,decoder.frontier_phase()!=phase||step!=RetainedCloneProgress::default(),matches!(outcome.result,Ok(protocol::RetainedHistorySourceStep::Ready)));\n"),
    (ladder, RETURN, "            trace_parent_call(progress.copied_items);\n" + RETURN),
    (ladder, PHASES, PHASE_PRINT + PHASES),
]
TERMINAL = "        if active.terminal_target.is_some() {\n"
MOVED = "                            if moved { active.note_hydration_work(); }\n"
HANDOFF = "                let hydration = active.hydration.take().ok_or_else("
REJECTED = "                        store::PersistedDocumentHydrationStep::Rejected(diagnostic) => {\n"
MOVED_ON = "        // load-trace: phases are traced before the terminal branch\n"
ENTERS = """        {
            static LAST_LOAD_PHASE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(u64::MAX);
            let key = (active.operation << 16) | ((active.phase as u64) << 8) | u64::from(active.terminal_target.is_some());
            if LAST_LOAD_PHASE.swap(key, std::sync::atomic::Ordering::Relaxed) != key {
                eprintln!("[load-units] load {} enters {:?} terminal={:?}: completed={} total={} decoded={} fold={}/{} moves={} stage={} members={} replaced={}", active.operation, active.phase, active.terminal_target, active.completed, active.total, active.decoded, active.fold.0, active.fold.1, active.hydration_sequence(), active.stage, active.members_done, active.replacement_decoded);
            }
        }
"""
HYDRATION = """/// 📏️ Moves and fold units per hydration phase of the load under way, the last fold value and the phase changes said so far.
type HydrationUnits = (Vec<(String, u64, u64)>, u64, u32);
thread_local! { static HYDRATION_UNITS: std::cell::RefCell<HydrationUnits> = std::cell::RefCell::new((Vec::new(), 0, 0)); }

/// 📏️ Counts one moved hydration step under its phase; says the first 40 phase changes, so a turn stays within what the host reads.
fn trace_hydration_move(phase: String, to: String, fold: u64, moves: u64, completed: u64, stage: u64, members: u64) {
    HYDRATION_UNITS.with(|units| {
        let (rows, last, said) = &mut *units.borrow_mut();
        let delta = fold.saturating_sub(*last);
        *last = fold;
        match rows.iter_mut().find(|row| row.0 == phase) {
            Some(row) => (row.1, row.2) = (row.1 + 1, row.2 + delta),
            None => rows.push((phase.clone(), 1, delta)),
        }
        if phase != to && *said < 40 {
            *said += 1;
            eprintln!("[load-units] hydration {phase}->{to}: moves={moves} fold={fold} completed={completed} stage={stage} members={members}");
        }
    });
}

/// 📏️ Says the moves and fold units of every hydration phase once, at the hydration's end, and starts over.
fn trace_hydration_summary(operation: u64) {
    HYDRATION_UNITS.with(|units| {
        let (rows, last, said) = &mut *units.borrow_mut();
        if !rows.is_empty() {
            eprintln!("[load-units] load {operation} hydration moves/fold per phase: {}", rows.iter().map(|(phase, moves, fold)| format!("{phase}={moves}/{fold}")).collect::<Vec<_>>().join(" "));
        }
        rows.clear();
        (*last, *said) = (0, 0);
    });
}

"""
NOTE = """                            let to=owner.phase;
                            if moved {
                                active.note_hydration_work();
                                trace_hydration_move(format!("{phase:?}"), format!("{to:?}"), active.fold.0, active.hydration_sequence(), active.completed, active.stage, active.members_done);
                            }
"""
second = [
    (ladder, PHASE_PRINT, MOVED_ON),
    (ladder, TERMINAL, ENTERS + TERMINAL),
    (ladder, BATCH, HYDRATION + BATCH),
    (ladder, MOVED, NOTE),
    (ladder, HANDOFF, "                trace_hydration_summary(active.operation);\n" + HANDOFF),
    (ladder, REJECTED, REJECTED + "                            trace_hydration_summary(active.operation);\n"),
]
remove = "--remove" in sys.argv
texts = {path: path.read_text() for path in (history, ladder)}
first_applied = "PARENT_DECODE_TRACE" in texts[ladder]
second_applied = "HYDRATION_UNITS" in texts[ladder]
if (second_applied and not remove) or (remove and not first_applied):
    print("applied already" if second_applied else "not applied")
    raise SystemExit
def turn(pairs, back):
    for path, old, new in reversed(pairs) if back else pairs:
        before, after = (new, old) if back else (old, new)
        assert texts[path].count(before) == 1, (path.parent.name, before[:70], texts[path].count(before))
        texts[path] = texts[path].replace(before, after)
if remove:
    if second_applied:
        turn(second, True)
    turn(edits, True)
else:
    if not first_applied:
        turn(edits, False)
    turn(second, False)
if "--check" in sys.argv:
    print("anchors hold")
    raise SystemExit
for path, text in texts.items():
    temporary = path.with_name(path.name + ".load-trace")
    temporary.write_text(text)
    os.replace(temporary, path)
print("removed" if remove else "applied")
