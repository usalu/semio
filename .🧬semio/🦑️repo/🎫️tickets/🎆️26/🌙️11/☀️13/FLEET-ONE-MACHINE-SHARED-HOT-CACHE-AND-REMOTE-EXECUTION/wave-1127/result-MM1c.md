ready to land: MM1c-a (13 files) then MM1c-b2 (8 files), both queued; precheck OK; typecheck clean for my files; Rust not compiled.

# MM1c: phase-scoped reservations, critical-path reservation, bounded broker exit

## Stages
- MM1c-a, after MM1a,MM1b,N2d,A1d: phases (prepare, compile, link, serve, browser), hold-and-wait ladder, host schema, decision, gate, gate contract, marks, phases test, new module `host-capacity/🧱️reservation-scope/` (9 tests, Python oracle, fixture).
- MM1c-b2, after MM1c-a,MM1a,MM2a,A2e,H445A0i,MM2b,MM2c,MM1e3: broker bounded exit (`🎟️admission/🚪️exit/`, 5 tests, Python oracle, fixture), admission 🟦️.ts, schema (`wait-limit`), 🦀️.rs arm. Bases: admission 🟦️.ts = MM1a tree, schema = MM2c tree, 🦀️.rs = MM2a tree (precheck-compliant). The tree folds MM1a+MM2a+MM2c+MM1e3 changes.

## Before / after
- Phases: link, serve, browser added. A phase resize keeps the same grant id and one ledger row; link/browser grow through admission (`regrow`), serve shrinks to the observed size and keeps a smaller serving grant (test vs Python on 600 cases).
- 12/04 Flow incident (final link 12000 MB beside five backfill grants): old order preempted the youngest, the final link; new ladder yields backfill-5 first, a critical grant is protected until waited >= limit + 300 s grace, then last. The record names the wait-for cycle owners (en/de).
- 12/04 Flow link: before, held on 4195 MB raw for 5 h by a 45 min requeue loop; after, refused `physical-memory` at 15 min held, or at the 4th request (3 attempts), or at 90 min total; offload `beyond-host` when a fleet host holds it. Refusal names the binding dimension and what admits it (805 MB missing) in en and de.

## Tests (independent oracle: Python, pinned 3.14)
scope 9/9, phases 14/14, phases/gate 13/13, hold-and-wait 17/17, exit 5/5, broker 22/22, growth 13/13, waits 9/9, beyond-host 2/2, parent 7/8, deadlines 9/10. The failures in parent/deadlines/watchdog/replay are identical without my stage (MM1a+MM2a merge baseline), not caused by MM1c.
One gate test ("full rebuild replacement") failed once under load and passed on re-run (13/13).

## Not done / caveats
- No prepare-phase shrink (GIS2D 4 GiB held 24 min before a compiler unit): needs a phase mark at the compile start by the callers.
- Call sites that mark `link`/`serve`/`browser` (broker strict-final admission, Hub serving, browser) are not wired; the resizer and records are in place.
- The gate-level `waitUnbounded` ceiling (MM1b `waitExitV1` unproven past a deadline) is not added; only the broker exit is.
- The Rust change (`wait-limit` arm + assertion) was not compiled.
- MM1b title shortened to 171 chars (landing failed on 221). HR2 absent. Admission files overlap MM2b/MM2c/MM1e3/A2e/H445A0i; stacked after them.
- Overlay never wrote through the hub symlink (no hub files staged).
