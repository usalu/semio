# Four red worksheet lifecycle laws (24 December)

## Causes

Only one law failed on its own. Each of the four was run alone in its own process from the 07:11 program:

- `..._from_the_palette_settle_under_the_interactive_grant`: fails alone. Real product fault.
- the other three: pass alone, and all six other `shell_commands` tests pass together in three runs without the first law. Their failures (stale UI value owner, poisoned surface handback registry) followed from its panic in the shared process.

Real fault, in the framework: `adaptive_receiving_work` (job context quota) offered a held receiving scope more Work than it could plan or run. The command manifest's metadata step asks for the whole turn's fuel.

- Scope with its work used up: offer `turn - 1`, the plan needs `turn - 1 - control`, so `receiving:no-plan` on every turn, forever (`CommandPending / MoreWork [command_ingress]`; add-worksheet from the palette never arrives).
- Scope with enough work but too few items: offer `turn`, the top-up spends 1 fuel, so `receiving:quantum-work-clipped-by-fuel` on every other call.

The 256-turn limit and the assertions are right and unchanged.

## Fix

The held offer leaves the top-up's fuel, and buys a shortfall of the scope control from the same turn fuel.

- `🧰️framework/🔨️modules/🧵️job/⏱️context/📒️ledger/🧮️quota/🦀️.rs`
- `.../🛬️owned/🧪️tests/🦀️.rs`: law `an_adaptive_offer_to_a_held_scope_stays_runnable_after_its_top_up` (offer composed with the planner)
- `.../🛬️owned/🧪️tests/🧫️fixtures/adaptive-work.json`: three cases
- `.../🛬️owned/🧪️tests/🐍️adaptive-work.py`: SQLite oracle follows

Direct dependents of `semio-framework-job-context`: `semio-framework-job` (and through it the plugin runtime), `-job-receiving`, `-job-failure`, `-job-native-encoding`, `-job-capture`, `-job-park`, `-job-return`, `-job-native-turn`, `-job-testing-caller`, `semio-framework-replication-history`, `-replication-retained`, `semio-os-store-one-item`, `semio-s-artifact-stdio-idml`, `semio-s-artifact-layout-layout-mutations`. `semio-framework-job-context-ledger` (the changed file) is used by `-job-context` and `-job-context-step`.

## Not changed

One panicking test still poisons its neighbours in the same process (process-wide surface handback registry, UI arena).

## Results

- Queue job `219075-navigator`, fix in `xlsx-next` and stage (identical): `shell_commands` in one process 7 passed, 0 failed; the whole `editor_laws` program 71 passed, 0 failed (`🗑️generated/laws-navigator-shell.log`, `laws-navigator-editor.log`).
- SQLite oracle `🐍️adaptive-work.py`: passed.
- Not run: the job context lib laws, including the new Rust law. The first attempt used the root workspace, which does not hold the crate. `219076-navigator-law.sh` (workspace of `🧰️framework`) was still waiting for 1280 MB of capacity at 09:16; when it runs, read `W/logs/219076-navigator-law.log` and `🗑️generated/laws-navigator-context.log`.
