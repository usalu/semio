#!/usr/bin/env python3
"""🔬️ Diagnostic for a throwaway clone only: names the retirement owner and grant of a hydration step that moved nothing.

Usage: hydration-print.py --root <clone>
"""
import argparse
import pathlib

FRAMEWORK = "🧰️framework/"
TRAIT = FRAMEWORK + "🔨️modules/🌱️value/♻️retirement/🧬️contract/🦀️.rs"
TYPES = FRAMEWORK + "🛍️products/💻️os/🔨️modules/🏪️store/🧾️document/📜️history/💧️hydration/🧬️hydration-types-constructors-and-drive/🦀️.rs"
HEADER = "    fn native_header_release(&self)->Option<RetirementHeaderRelease>{None}\n"
CALL = "        drive_hydration_retirement(&mut self.active, cx, grant)\n"
PRINT = '''        let asked = self.active.as_ref().map(|owner| (owner.probe_kind(), owner.terminal_is_empty(), semio_os_store_read::artifact_retirement_box_demands(owner, grant.maximum_copy_bytes)));
        let before = (cx.retained_progress(), cx.original_work_units_spent());
        let driven = drive_hydration_retirement(&mut self.active, cx, grant);
        if before.0 == cx.retained_progress() {
            thread_local! { static IDLE: std::cell::Cell<usize> = const { std::cell::Cell::new(0) }; }
            if let Some((kind, terminal, demand)) = &asked {
                if IDLE.get() < 5 {
                    IDLE.set(IDLE.get() + 1);
                    let one = RetainedCloneGrant { maximum_items: grant.maximum_items.min(1), ..grant };
                    let empty = demand.as_ref().is_ok_and(|demand| format!("{demand:?}") == format!("{:?}", semio_framework_value::RetirementDemand::default()));
                    let above = demand.as_ref().is_ok_and(|demand| !semio_framework_value::retained_clone::retained_clone_grant_admits(one, *demand));
                    use std::io::Write;
                    let thread = std::thread::current();
                    let _ = writeln!(std::io::stderr(), "PROBE IDLE [{}] work_before={} work_after={} phase={:?} owner={kind} terminal={terminal} demand={demand:?} empty={empty} above_grant={above} grant={grant:?} rest_of_turn={:?} whole_turn={:?} fuel={} yield={}", thread.name().unwrap_or("?"), before.1, cx.original_work_units_spent(), self.phase, cx.retained_grant(), cx.original_turn_ceiling().0, cx.fuel_remaining(), cx.should_yield());
                }
            }
        }
        driven
'''

parser = argparse.ArgumentParser()
parser.add_argument("--root", required=True)
root = pathlib.Path(parser.parse_args().root)
assert root.name == "replay-stall-probe", "the diagnostic goes into its own clone"
for name, old, new in [(TRAIT, HEADER, HEADER + "    #[doc(hidden)] fn probe_kind(&self)->&'static str{std::any::type_name::<Self>()}\n"), (TYPES, CALL, PRINT)]:
    path = root / name
    text = path.read_text()
    assert text.count(old) == 1, (name[-80:], old[:60], text.count(old))
    path.write_text(text.replace(old, new))
print("applied")
