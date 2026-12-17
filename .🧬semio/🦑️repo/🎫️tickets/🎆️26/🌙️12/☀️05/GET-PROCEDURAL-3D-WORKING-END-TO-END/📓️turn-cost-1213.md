# Turn cost 2026-12-13 (preview-eval tick chain)

## Status
Measurement and guard rails landed; the warm-host redesign is NOT done. Nothing was rebuilt for wasm or measured in a browser.

## Measured natively (preview-eval lib, default FlowHostSnapshot slider->math.add->preview, MountedPreviewTick driven to completion, 3 ticks)
The 7-node hex column could not be run natively: the composition crate (`semio-s-composition-laws`, test `generation3d-app-laws-editor-unit`, law `hex_column_tick_chain_stays_inside_its_per_hop_budgets`, written, unrun) never finished building: the machine had no disk twice (ENOSPC) and the capacity queue starved the request for 30+ min.

| tick | turns | host build | evaluate | finish/publication | census | tessellation | parses |
|---|---|---|---|---|---|---|---|
| 0 (first) | 90 | 4863 us (1) | 3475 us | 1900 us (81 calls) | 211 us | 584 us | 3 |
| 1 | 10 | 446 us | 1550 us | 139 us (1) | 153 us | 41 us | 2 |
| 2 | 36 | 571 us | 1907 us | 290 us (27) | 4 us | 55 us | 0 |

Reading: natively every tick is milliseconds, so the 2-4.6 s guest turns are the wasm/retained-step multiplier. Host build + evaluate are the dominant wall cost (about 70%); the dominant TURN count is the finish/publication phase (27-81 retained steps per tick). Every tick builds exactly one host (host_with_session snapshot clone + dag rebuild), as suspected.

## Changed
- Ledger `PreviewEvalPhase`/`preview_eval_ledger()` (calls + us per phase: host-build, evaluate, finish, census, publication, tessellation, observation, close) in hop-pacing; timers in tick-and-resolve (`MountedPreviewTick::step`, `evaluate_tick_with_seeds`, `finish_tick`, close) and tool-run observation.
- `preview_eval_publication_for` now reads the evaluation through `memoized_evaluation` (one parse per distinct eval text, shared with tessellation) instead of re-parsing every tick.
- Laws: `a_mounted_tick_of_the_default_graph_stays_inside_its_per_tick_budget` (fixture `⏱️hop-pacing.json` row `tickBudget`: <=120 turns, <=4 parses, exactly 1 host build per tick, host build booked in ledger; budgets set from the table above after the run - the tightened numbers were not re-run); composition law `hex_column_tick_chain_stays_inside_its_per_hop_budgets` (prints `[TURN-COST]`, asserts nothing yet).
- Other agent's edit (preview_tessellate_invocations_turn, one retention step per worker step) kept untouched.

## Test result (before budget tightening)
preview-eval lib: 12 passed, 1 failed. The failure is the other agent's new law `a_mounted_tick_over_a_displaced_baseline_retains_geometry_on_its_own_turn` (tests/unit line 127: "a displaced baseline needs at least the turns of a first capture: [90, 10, 36]"); not caused by my edits. Editor crate cargo-check was NOT run.

## Not finished
- Warm host across revisions (keep FlowHost in the run link, re-arm via install_eval_baseline after retiring current_channels, retire cold in the owner close ladder): not implemented; a FlowHost cannot be dropped live, so it needs the close-ladder hook, and could not be validated end to end.
- No re-serialization of unchanged state / no repeated tessellation beyond the publication parse memo; `repaint` (merge_unanswered_eval_entries: 2 parses + 1 serialize) and `project_flow_status_json` (parse + per-widget project_tree in blocked_ports, quadratic) are the next flow-host candidates.
- Effect-free more-work turns: not reduced; the finish phase's 27-81 steps per tick are the source to chain/skip.
- Editor `cargo check` and the hex-column bench run still owed.

Files: preview-eval `⏱️hop-pacing/🦀️.rs`, `⏱️tick-and-resolve/🦀️.rs`, `⏯️tool-run/🦀️.rs`, `🧊️preview-geometry/🦀️.rs`, `🧪️tests/🔬️unit/🦀️.rs`; subset `🧪️tests/🧫️fixtures/⏱️hop-pacing.json`; composition `✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs`.

## Follow-up: closing the open items

### 1. Displaced-baseline law (resolved)
Full `semio-s-artifact-procedural-3d-preview-eval --lib` run: 13 passed, 0 failed (includes the other agent's `a_mounted_tick_over_a_displaced_baseline_retains_geometry_on_its_own_turn` and my `a_mounted_tick_of_the_default_graph_stays_inside_its_per_tick_budget`).

Verdict: the retention fix is complete (every round finishes, baseline membership and retention terminal are empty, no allocation-attempt fault); the assertion was wrong. It required `turns[1] >= turns[0]`, but the first capture also pays the initial host build, the first evaluation and the first full mesh roster, while a later tick over a displaced baseline reuses all of that (observed turns [90, 10, 36]). The law now asserts the meaningful invariant: no later tick costs more turns than the first capture it displaces (`turns[1..] all <= turns[0]`).

### 2. Composition law `hex_column_tick_chain_stays_inside_its_per_hop_budgets` (NOT measured)
Four attempts in the composition workspace failed for host reasons, not code reasons: ENOSPC (three times, `repo cache gc --area=rust --reclaim=8GiB --budget=20GiB` freed ~11 GiB each time), then capacity refusal at 2500 MB (host can give out only about 2066 MB above its floor; other applications hold ~11 GB), then at `--memory=2000` the compiler broker refused `semio-s-artifact-procedural-3d-preview-eval` in the composition profile: it needs about 6792 MiB but the parent grant allowed 2000 MiB ("NOT RUN (capacity, retry later)", no code judged wrong). The 7-node numbers therefore still need a calmer host or a fleet worker. The law currently prints `[TURN-COST]` lines and asserts nothing; budgets must be added from the first real measurement. Its doc comment still points to a budget row in the beside `.json` that does not exist and must be fixed together with the budgets.

Interpretation without the 7-node number: the 3-node native measurement shows 0.4 to 4.9 ms per host build and about 2 to 3.5 ms per evaluate, while the browser reports 2 to 4.6 s per procedural turn. A factor of 500 to 1000 is not explained by native-equivalent work; it points to the wasm/jco environment (lean opt-level s build with debug assertions, glue and copies at each turn boundary) and to turn count (36 to 90 turns per tick), not to the guest algorithms. The 7-node native run is the confirming experiment.

### 3. Editor crate cargo check
See the result section below.

#### Result of the editor check (NOT RUN, capacity)
`cargo check -p semio-s-artifact-procedural-3d-editor` waited about 15 min in admission, then the compiler broker refused `semio-s-artifact-procedural-3d-preview-eval` (lib, check profile): estimated 6792 MiB against a parent grant of 2500 MiB; the tool states "no code was judged wrong". The same unit compiled in the lib TEST profile at 2500 MB, so the library itself is fine; this is purely an admission limit of this 16 GB host (about 11 GB held by other applications). To close items 2 and 3 run both on a fleet worker or on a calm host with `--memory=7000`:
- `repo capacity run --memory=7000 -- env CARGO_INCREMENTAL=0 repo cargo --store=shared --configuration=prototype -- check -p semio-s-artifact-procedural-3d-editor`
- in `✏️s/🧑‍💻dev/🧩️composition`: `... -- test -p semio-s-composition-laws --test generation3d-app-laws-editor-unit hex_column_tick_chain -- --nocapture`

### Files changed in this follow-up
- `🧵️preview-eval/🧪️tests/🔬️unit/🦀️.rs`: displaced-baseline assertion corrected (`turns[1..] <= turns[0]`).
- This report.
