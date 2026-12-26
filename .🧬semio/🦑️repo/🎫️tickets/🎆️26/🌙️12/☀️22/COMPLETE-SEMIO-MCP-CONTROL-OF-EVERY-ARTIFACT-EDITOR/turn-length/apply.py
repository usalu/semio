#!/usr/bin/env python3
"""⏳️A turn that is loading a document keeps pumping its load until 250 ms of its own fresh clock, a yield, a cancel or 512 pumps; every other turn keeps
its 32. Usage: apply.py --root <source tree> [--check]."""
import json, pathlib, sys

root = pathlib.Path(sys.argv[sys.argv.index("--root") + 1])
turn = root / "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🔄️turn"
writes = {}

def swap(path, anchor, replacement, done):
    text = writes.get(path) or path.read_text()
    if done in text:
        return
    if text.count(anchor) != 1:
        sys.exit(f"anchor {text.count(anchor)} times in {path.name} of {path.parent.name}: {anchor[:80]!r}")
    writes[path] = text.replace(anchor, replacement)

rule = turn / "⏱️quiet-slice-turn/🦀️.rs"
swap(rule, "#[derive(Clone, Copy)]\n#[doc(hidden)]\npub enum OpeningPacing {", """/// ⏳️ Executing microseconds of a fresh clock one turn keeps pumping a document load: what a turn costs beside its work is paid once per turn, and a
/// cancel or the next progress is still answered within this.
#[doc(hidden)]
pub const LOAD_TURN_SLICE_US:u64=250_000;

/// 🧱️ The most cleanup pumps one turn takes, whatever its clock reads.
#[doc(hidden)]
pub const LOAD_CLEANUP_PUMPS_PER_TURN:usize=512;

/// 🚰️ Whether a turn takes cleanup pump number `pump`: a loading turn (its load is runnable and [`LOAD_TURN_SLICE_US`] is open) goes on, every other one
/// takes at most `interactive_pumps` while the pumps move something; no turn takes more than [`LOAD_CLEANUP_PUMPS_PER_TURN`].
#[doc(hidden)]
pub fn cleanup_pump_open(pump:usize,interactive_pumps:usize,moving:bool,loading:bool)->bool{pump<LOAD_CLEANUP_PUMPS_PER_TURN&&(loading||pump<interactive_pumps&&(pump==0||moving))}

#[derive(Clone, Copy)]
#[doc(hidden)]
pub enum OpeningPacing {""", "fn cleanup_pump_open")

entry = turn / "🪜️entry-lifecycle-and-retirement/🦀️.rs"
text = entry.read_text()
if "cleanup_pump_open" not in text:
    start = "    for pump in 0..cleanup::LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN {\n"
    end = "        cx.consume_fuel(1);\n        cleanup::plugin_mark_live_cleanup_repeat(runtime, pump != 0);\n"
    if text.count(start) != 1 or text.count(end) != 1:
        sys.exit("the cleanup pump loop changed")
    new = """    let load_clock = cx.clock_source();
    let load_started = load_clock();
    for pump in 0..LOAD_CLEANUP_PUMPS_PER_TURN {
        if cx.retirement_should_yield() { break; }
        let loading = load_started.is_some() && archive_maintenance_slice_open(
            cx.is_cancelled(), cx.should_yield(), load_started, load_clock(), LOAD_TURN_SLICE_US,
            || semio_plugin_runtime_ops::ops_document::plugin_document_archive_maintenance_is_runnable(runtime, cx.retained_grant()),
        )?;
        let moving = pump == 0
            || cleanup::runtime_live_cleanup_repeats(cleanup::plugin_live_cleanup_moved(runtime), command_waits, cleanup::plugin_live_cleanup_under_pressure(runtime))
            || archive_started.is_some() && archive_maintenance_slice_open(
                cx.is_cancelled(), cx.should_yield(), archive_started, guest_turn_executing_us(), archive_slice_us,
                || semio_plugin_runtime_ops::ops_document::plugin_document_archive_maintenance_is_runnable(runtime, cx.retained_grant()),
            )?;
        if !cleanup_pump_open(pump, cleanup::LIVE_CLEANUP_PRESSURE_STEPS_PER_TURN, moving, loading) { break; }
"""
    a, b = text.index(start), text.index(end)
    writes[entry] = text[:a] + new + text[b:]

contract = turn / "⏱️quiet-slice-turn/🔣️.json"
data = json.loads(contract.read_text())
if "cleanupPumps" not in data:
    data["loadSliceUs"], data["loadPumps"] = 250000, 512
    data["cleanupPumps"] = [
        {"name": "the first pump always", "pump": 0, "moving": False, "loading": False, "open": True},
        {"name": "an interactive turn goes on while moving", "pump": 31, "moving": True, "loading": False, "open": True},
        {"name": "an interactive turn keeps its 32", "pump": 32, "moving": True, "loading": False, "open": False},
        {"name": "an interactive turn ends when nothing moves", "pump": 5, "moving": False, "loading": False, "open": False},
        {"name": "a loading turn goes past 32", "pump": 32, "moving": False, "loading": True, "open": True},
        {"name": "a loading turn ends at the pump bound", "pump": 512, "moving": True, "loading": True, "open": False},
        {"name": "a load whose slice closed is an interactive turn again", "pump": 40, "moving": True, "loading": False, "open": False},
    ]
    data["loadSlice"] = [
        {"name": "inside the slice", "cancelled": False, "yielding": False, "elapsedUs": 249999, "runnable": True, "open": True},
        {"name": "the slice is spent", "cancelled": False, "yielding": False, "elapsedUs": 250000, "runnable": True, "open": False},
        {"name": "cancelled", "cancelled": True, "yielding": False, "elapsedUs": 0, "runnable": True, "open": False},
        {"name": "the turn yields", "cancelled": False, "yielding": True, "elapsedUs": 0, "runnable": True, "open": False},
        {"name": "the clock is lost", "cancelled": False, "yielding": False, "elapsedUs": None, "runnable": True, "open": False},
        {"name": "nothing runnable", "cancelled": False, "yielding": False, "elapsedUs": 0, "runnable": False, "open": False},
    ]
    writes[contract] = json.dumps(data, ensure_ascii=False, indent=2) + "\n"

tests = turn / "⏱️quiet-slice-turn/🧪️tests/🦀️.rs"
text = tests.read_text()
if "fn a_loading_turn_goes_on_and_an_interactive_one_keeps_its_pumps" not in text:
    writes[tests] = text + """
/// ⚖️ LAW: only a loading turn goes past the interactive pumps, and it ends on its slice, a yield, a cancel, a lost clock, nothing runnable or the pump bound.
#[test]
fn a_loading_turn_goes_on_and_an_interactive_one_keeps_its_pumps(){
 let contract=contract();
 assert_eq!(contract["loadSliceUs"].as_u64().unwrap(),LOAD_TURN_SLICE_US);
 assert_eq!(contract["loadPumps"].as_u64().unwrap(),LOAD_CLEANUP_PUMPS_PER_TURN as u64);
 for row in contract["cleanupPumps"].as_array().unwrap(){
  assert_eq!(cleanup_pump_open(row["pump"].as_u64().unwrap() as usize,32,row["moving"].as_bool().unwrap(),row["loading"].as_bool().unwrap()),row["open"].as_bool().unwrap(),"{}",row["name"]);
 }
 for row in contract["loadSlice"].as_array().unwrap(){
  let current=row["elapsedUs"].as_u64().map(|elapsed|1+elapsed);
  let open=archive_maintenance_slice_open::<()>(row["cancelled"].as_bool().unwrap(),row["yielding"].as_bool().unwrap(),Some(1),current,LOAD_TURN_SLICE_US,||Ok(row["runnable"].as_bool().unwrap()));
  assert_eq!(open,Ok(row["open"].as_bool().unwrap()),"{}",row["name"]);
 }
}
"""
if "--check" not in sys.argv:
    for path, new in writes.items():
        path.write_text(new)
print(f"{'anchors hold' if '--check' in sys.argv else 'applied'}: {len(writes)} files to change")
