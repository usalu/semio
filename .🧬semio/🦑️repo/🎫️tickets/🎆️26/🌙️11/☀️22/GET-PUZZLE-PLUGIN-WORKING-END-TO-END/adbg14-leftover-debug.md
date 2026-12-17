# Leftover debug and probe artifacts in Puzzle product sources (adbg14)

Read-only audit, Dec 14. No builds, no git writes, no ticket tools, no sources changed. Compared with `leftover-debug-dec13.md` (Dec 13). Scratch output went to this ticket's `🗑️generated` folder, which is removed at the end.

Scope: `✏️s/🔌️plugins/🧩️puzzle`, `🌎️hub/🧩️compositions/🧩️puzzle`, `✏️s/🧑‍💻dev`, `🧰️framework/🔨️modules/📡️replication`, reactor maintenance files, and any file under `✏️s`, `🧰️framework`, `🌎️hub` that mentions `🎫️tickets` or `/home/deck` (ticket folders excluded, `node_modules` and `.cache` excluded).

Verdict keys: **remove** (temporary, delete), **keep** (legit logging, CLI output, documented diagnostics, or a doc link), **owned by 3D import agent** (do not touch from this audit).

## Headline

- The reactor maintenance probe `LAST_MAINTENANCE_STAGE` is still in product code, and one of its reads changes control flow (see A2). This is the highest-priority item.
- The Dec 13 test-code prints in the Puzzle tree are all still present. None of the Dec 13 items is confirmed fixed. The Dec 13 cleanup (`list-editor` test print at `🪜️list-editor/🧪️tests/🦀️.rs:344`) was not landed, which matches the Dec 13 note.
- New since Dec 13: the reactor probe group (outside the Dec 13 scope), `✏️s/🧑‍💻dev` script and test prints (outside the Dec 13 scope), `[STATS]` prints in the generation3d tests, and three `#[allow(dead_code)]` macro helpers in the Puzzle 5d mutation rows.
- No `[DEBUG]`, `dbg!`, `console.log` debugging, or `TODO probe` hits in Puzzle or replication product code. `LAST_MAINTENANCE_STAGE` is the only probe static in scope.

Paths: the reactor maintenance files are not under `🧰️framework/🔨️modules`. They sit under `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/`, so they are listed by their real path. The six `🧰️framework/🔨️modules` files that mention both reactor and maintenance (`🎭️actor/📮️shard-client/…`, `⏱️trace/📏️ceilings-and-diagnostics`, `🎠️kernel/📜️history`, `🎠️kernel/🎛️activation-registry`, `⏳️async`) have zero print or probe hits.

## A. Reactor maintenance probe (product code)

| # | File:line | Snippet | Verdict | Status vs Dec 13 |
|---|---|---|---|---|
| A1 | `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⚛️reactor/🏃️runtime/📥️staging/🔌️reactor-app/🛠️runtime-helpers/🦀️.rs:102-103` | `/// 🐞️ [TRACE] last maintenance stage entered — temporary, ticket 26/09/02/PUZZLE-3D-END-TO-END.` / `pub static LAST_MAINTENANCE_STAGE: AtomicU64` | remove (the static and its doc, together with all users) | new (outside Dec 13 scope). Owned by 3D import agent for the measuring probe; the static itself is the probe. |
| A2 | `…/🔌️plugin/🧵️instance/🏁️close-maintenance/🪜️maintenance-ladder/🦀️.rs:90` | `returns += usize::from(LAST_MAINTENANCE_STAGE.load(Relaxed) == MAINTENANCE_SNAPSHOT_RETURN_STAGE_TRACE);` | remove, but this line changes behaviour: when the probe reads stage 8 it adds to the `returns` count that feeds `pass_continues` (`returns < MAINTENANCE_RETURN_STEPS_PER_PASS`). Removing it changes pass length in production. Needs a behaviour decision and a test, not a blind delete. | new. HIGH priority. |
| A3 | same file `:36` | `const MAINTENANCE_SNAPSHOT_RETURN_STAGE_TRACE:u64=8;` | remove with A2 | new |
| A4 | same file `:4` | `use semio_plugin_reactor_app::LAST_MAINTENANCE_STAGE;` | remove with A1 | new |
| A5 | same file `:139`, `:162`, `:166`, `:170` | `LAST_MAINTENANCE_STAGE.store(…)` on every maintenance unit (`:170` sits inside a closure, next to the real stage update) | remove. The stores are hot-path writes with no product effect. `:170` also carries the real `maintenance_stage` update, so keep that update and drop only the store. | new |
| A6 | same file `:116` | `eprintln!("[TRACE] document load stalled {}us: …")` | keep for now (gated by `runtime_diagnostics_enabled()`, a documented diagnostic channel). Do not confuse with A1. | new |
| A7 | `…/♻️reactor-lifecycle/🧯️cleanup-pumps/🦀️.rs:9` and `:184` | `use …{LAST_MAINTENANCE_STAGE, …}` and `eprintln!("[TRACE] maintenance stage={} elapsed_us={} outcome={:?}", LAST_MAINTENANCE_STAGE.load(…), …)` | remove the `eprintln!` and the import. The surrounding block is gated by `traced`, so it is not an ungated print. | new |
| A8 | `…/🔌️plugin/🧪️testing/🧪️artifact-app-laws/🏗️registered-app-construction-and-typed-operation-settlement/🦀️.rs:441`, `:448` | `let stage = semio_plugin_reactor_app::LAST_MAINTENANCE_STAGE.load(…);` used in a diagnostic `format!` | remove with A1 (test helper only). The message text loses `stage …` and that is fine. | new |
| A9 | `…/⚛️reactor/🏃️runtime/📦️instances/🔁️cleanup-turns/🦀️.rs:78` | `eprintln!("[TRACE] cooperative maintenance callback overran the interactive ceiling …")` inside `if runtime_diagnostics_enabled()` | keep (gated diagnostic) | new |

Other reactor `[TRACE]` lines (`debug_runtime_line` calls under `⚛️reactor/🔄️turn/…`, `⚛️reactor/🏃️runtime/🧰️ops/…`, `🧵️instance/🧾️typed-operations/…`, `🧵️instance/🧷️command-routes/…`) go through the gated `debug_runtime_line`, so they are keep. The bare `eprintln!("[TRACE] …")` at `⚛️reactor/🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs:72`, `:83`, `:207` and `⚛️reactor/⏲️tasks/🔗️extension-continuation/🦀️.rs:54` were not checked for gating in this pass. Verdict: review gating before any change.

## B. Puzzle product code (non-test)

| # | File:line | Snippet | Verdict | Status |
|---|---|---|---|---|
| B1 | `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/🦀️.rs:46`, `:51`, `:84` | `eprintln!("usage: …")`, `eprintln!("this bridge does not answer …")`, `println!("{}", …to_string(&out))` | keep: CLI usage and JSON output | same as Dec 13 (still present, intended) |
| B2 | `…/🗿️artifacts/🧊️3d/…/🧬️schema/🧬️mutations/🧳️retained/📐️rows/🦀️.rs:38`, `:46`, `:54` | `#[allow(dead_code)] pub fn patch_mut(…)`, `put_ins`, `open_rem_n` (macro-generated helpers) | not a probe. Keep the helpers; drop the `allow` only if the helpers are really unused (outside references exist, so likely the allow is stale). Low priority. | new (Dec 13 did not look at `allow`) |
| B3 | `…/🗿️artifacts/*/🤖️generated/…/🦀️.rs:3` (4 files: `🧊️puzzle3d-default`, `🏢️nakagin`, `◻️puzzle2d-default`, `🖐️puzzle5d-default`) | `#![allow(dead_code)]` | keep: generated output | new |
| B4 | `🌎️hub/🧩️compositions/🧩️puzzle/📦️packages/🦀️rust/pkg/semio_puzzle.{js,d.ts}` | wasm-pack output | no debug hits in the generated glue; keep | n/a |

## C. Puzzle test folders (leftover measuring and debug prints)

Test code, but inside the Puzzle scope. "Still" means the Dec 13 report listed it and it is still there.

| # | File:line | Snippet | Verdict | Status |
|---|---|---|---|---|
| C1 | `🗿️artifacts/🧊️3d/…/✏️editor/🧪️tests/🔬️selection-scale/🦀️.rs:133` | `eprintln!("b46.panelBody objects=… firstRowPresent=… stampsTotal=…")` | remove (measuring print) | still |
| C2 | `…/🧪️tests/🔬️mutation-latency/🦀️.rs:17`, `:113`, `:135`, `:342` | `eprintln!("b44.native {row}")`, `eprintln!("b44.emit …")`, `eprintln!("b44.turns …")`, `println!("{small}\n{nakagin}")` | remove (benchmark-style prints) | still |
| C3 | `…/✏️editor/🎟️session/🧪️tests/🔬️unit/🦀️.rs:103` and `…/🍞️geometry-cache-and-step-budget-laws/🦀️.rs:101` | `println!("[wave-P sizes] slot=… state=… collision=… app=…")` (same line in two files) | remove | still |
| C4 | `…/✏️editor/🕹️roster-and-read-laws/🦀️.rs:93` | `eprintln!("local interaction read {request_id} turns=…")` | remove | still |
| C5 | `…/✏️editor/🧪️tests/🔬️unit/💡️suggestion-and-scene-laws/🦀️.rs:312`, `:322` | `eprintln!(` block and `eprintln!("nakagin lane paging: …")` | remove | still |
| C6 | `…/✏️editor/🧪️tests/🔬️example-switch/🦀️.rs:136` | `eprintln!("Nakagin world-3d surface presented …")` | remove | still |
| C7 | `…/✏️editor/🧪️tests/🧰️testkit/🦀️.rs:360`, `:369`, `:378` (the `[TRACE]` comment at `:339` belongs to the same block) | `eprintln!("{action} settled turn=…")`, `… FAULT page …`, `… turn=… window=…` | remove. Dec 13 noted the testkit prints were committed in HEAD under another ticket. Not ours, but still a leftover. | still |
| C8 | `…/✏️editor/🧪️tests/🧰️context/🏗️raw-app-fixture/🦀️.rs:474` | `parts.push_str(&format!("stage {stage} unit …", semio_plugin_reactor_app::LAST_MAINTENANCE_STAGE.load(…)))` | owned by 3D import agent (probe reader). Remove with A1. | new (scope) |
| C9 | `…/🧬️schema/🧬️mutations/🧳️retained/🧪️tests/🔬️strict/🦀️.rs:56`; `…/🔬️strict/📏️work.rs:31`, `:44`; `…/🧳️retained/🧪️tests/🦀️.rs:70`, `:96` | `println!("[turns] {id}@{body}: …")`; `format!("decision {}", …turn_state())`; `self.prep().turn_state()` | remove (`turn_state` is a debug helper for the strict-turn probe) | still |
| C10 | `…/🧬️schema/🧬️mutations/🧪️tests/🧪️selection-time-travel/🦀️.rs:101` (3D), `…/🔬️committed-fixtures/🦀️.rs:66` (3D), `…/🧪️selection-time-travel/🦀️.rs:105` (5D), `…/🔬️committed-fixtures/🦀️.rs:67` (5D) | `std::env::var("SEMIO_PUZZLE{3,5}D_WRITE_FIXTURES")` | keep: fixture writer toggle | same as Dec 13 (keep) |
| C11 | `…/✏️editor/⏳️precompute/🪣️fill/🧪️tests/🔬️unit/🦀️.rs:274` | `#[ignore]` | keep. Reason is in the doc comment above it, as Dec 13 corrected. | same as Dec 13 |
| C12 | `…/🚪️io/📝️text/📸️snapshot/🧪️tests/🔬️unit/🦀️.rs:62`, `:76` | `#[ignore = "maintainer: regenerates …"]` | keep | same |

Puzzle hub and dev tests with `console.log` (keep: test or script report output):
- `🌎️hub/🧩️compositions/🧩️puzzle/🧪️tests/🔬️rust-package-commands/🟦️.ts:13`, `:233`, `:235`, `:237`, `:239`, `:240`, `:241` — the fixture-contract CLI report. Keep.

## D. `✏️s/🧑‍💻dev` and `🧰️framework/🔨️modules/📡️replication`

| # | File:line | Snippet | Verdict | Status |
|---|---|---|---|---|
| D1 | `✏️s/🧑‍💻dev/📜️script.ts:40`, `:90`, `:92`, `:94`, `:110`, `:115`, `:120` | `console.log("[s-dev] …")`, `console.log("[mcp-client-e2e] …")` | keep: script report output | new (outside Dec 13 scope) |
| D2 | `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/…` (see Appendix 1, `[STATS]`/`[MEMORY]` lines in `🔁️extension-round-trip/🦀️.rs` and `🔁️generation3d-incremental-eval/🦀️.rs`) | `println!("[STATS] …")` and `println!("[MEMORY] …")` measuring prints | remove the `[STATS]` and `[MEMORY]` prints | new |
| D3 | other `[STATS]` and `[MEMORY]` prints in the generation3d and dev test folders (exact paths in Appendix 1) | `println!("[STATS] …")` | remove | new |
| D4 | `…/🧩️composition/🧪️tests/🧊️generation3d/…/⏱️calibration/🦀️.rs:113`, `:131`; `…/🧰️harness/🦀️.rs:263`, `:293` | `[CALIBRATION]`, `[BUDGET]`, `[STATS]` | keep the `[CALIBRATION]`/`[BUDGET]` lines (calibration report); remove `[STATS]` at `:263` | new |
| D5 | `…/🧩️composition/🧪️tests/🧊️generation3d/…/🚚️mesh-delivery/🦀️.rs:220`, `:221`, `:222` | `[DELIVERY-BOUNDS]`, `[DELIVERY]` | remove | new |
| D6 | `…/🕹️interaction-scope/🦀️.rs:106` | `eprintln!("[SCOPE] …")` | remove | new |
| D7 | `…/📦️artifact-package-graph/🟦️.ts:75`, `:105`, `:155`; `…/🕸️artifact-graph/🟦️.ts:75`, `:115`; `…/🛂️artifact-contract/🟦️.ts:81`; `…/🏃️artifact-commands/🟦️.ts:22` | `console.log("[stdio-package-contract] …")` | keep: test report output | new |
| D8 | `…/💬️agent-reply/🟦️.ts:56`, `:161`, `:191`, `:333`, `:342`; `…/🤖️live-agent-loop/🟦️.ts:165`, `:272`, `:304`, `:747`, `:753`, `:754`, `:757`; `…/🛡️security/🟦️.ts:59`, `:207`; `…/🚶️user-path/🟦️.ts:58`, `:193`, `:232`; `…/💼️inference-quartet/🟦️.ts:53`, `:258`; `…/🤖️hub-agent-participant/🟦️.ts:70`, `:98`; `…/🧩️plugin-coverage/🟦️.ts:69`, `:241`, `:395`; `…/🔁️peer-rebootstrap/🟦️.ts:159` | `console.log` PASS/FAIL tables | keep: live test runners print their own report | new |
| D9 | `eprintln!`/`println!` hop and sweep lines in dev and generation3d test folders (exact paths in Appendix 1: viewer run hops, interactionSelect published, run hops, `[HOP]`, `[dsl-fixture-sweep]`) | as listed | remove the per-run hop and `[HOP]` prints; keep the `[dsl-fixture-sweep]` sweep summaries | new |
| D10 | `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/📦️packages/🦀️rust/📜️script.ts:25`; `…/📐️cad/📦️packages/🦀️rust/📜️script.ts:16`; `🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/📜️script.ts:360`, `:449` | `console.log("native-service-runtime: …")`, `console.log(\`CAD geometry bindings …\`)`, `console.log("retained SPR resume oracle: …")`, `console.log("presence peer codec oracle: …")` | keep: script report output | new |
| D11 | replication `🎮️mutation/🧳️retained/🔺️diff/🫴️receiving/🧪️tests/same-source.rs:422` | `if let Err(failure) = &result { eprintln!("same-source close failed before authority retirement: {failure:?}"); }` | remove (debug dump in test) | still (Dec 13 listed) |
| D12 | replication `…/🫴️receiving/🧪️tests/same-source-cases.rs:5` | `…eprintln!("original close quote={demand:?} work={work} turn_work=… owned=… maximum=… failure_birth=… failure_slot=…")` inside `observe_close` | remove | still (Dec 13 listed) |
| D13 | replication `…/🪜️list-editor/🧪️tests/🦀️.rs:344` | `eprintln!("alias rows needing the original controller: {controlled}");` (the `controlled` counter at `:298`, `:322`, `:328`, `:335`, `:342` only feeds it) | remove the print and the counter (prepared in Dec 13 `T/ready/cleanup-dec13/`, not landed) | still |

## E. Absolute paths and ticket references

- `/home/deck` or `🎫️tickets` or `🗑️generated` in Puzzle, dev, hub-puzzle and replication scope: 39 files, all doc comments or manifest strings. Verdict keep under the CLAUDE.md rule that docstrings link related resources. Exceptions to check: `🔬️rust-package-commands/🟦️.ts:24` and `🧩️scope/🟦️.ts:15` and `🛂️artifact-contract/🟦️.ts:61` are excluded-directory lists (keep), and `🔮️oracles/🔣️.json:19`, `:43` are oracle spec pointers (keep). Full list in the appendix.
- Real absolute `/home/deck` path in product code within scope: none. `…/🔮️oracles/🔣️.json:19` uses a relative `../../../` path.
- `/home/deck` in the wider `🧰️framework` and `🌎️hub` tree (excluding ticket folders): 811 lines. 469 are under `🛍️products/🦑️repo/🔨️modules/📚️library/…` (test fixtures for the cache and build laws, for example `🧪️tests/🧳️portable/🟦️.ts`, `🧫️fixtures/…json`), 61 under `📺️renderer`, 19 under `🔌️plugin`. These are test fixtures or doc comments outside the Puzzle scope. Verdict keep. Not listed line by line.
- `🌎️hub/.🧬semio/🦑️repo/🎫️tickets` (180,834 lines): these are ticket folders, excluded by the task.

## F. Other markers checked (no hits in product code)

- `[DEBUG]` in Puzzle, dev, hub-puzzle, replication: none in product code. Hits in `🧰️framework/🛍️products/🦑️repo/…/📝️docstring-and-debug-census`, `🚧️limits`, `🚉️land/🔬️gates` are the repo's own debug-probe policy and its fixtures. Keep.
- `dbg!`: none in Puzzle or replication product code.
- `TODO probe`: 0 hits anywhere in scope.
- `console.log` debugging inside Puzzle product code (non-test): none. Only the test and script report lines in sections C and D.
- `probe` as a word: hits are the collision algorithm vocabulary (`overlap-state-machine`, `selection`), not leftovers.
- `#[allow(dead_code)]` for probes: none found. See B2 and B3.

## Summary of verdicts

- Remove (now): A1, A3, A4, A5, A7, A8, C1–C9, D2–D6, D9 (`[HOP]`, per-run hop prints), D11, D12, D13.
- Remove with a behaviour decision: A2 (changes `returns` count in maintenance pass).
- Owned by 3D import agent: C8 (`raw-app-fixture:474`) and the measuring probe that reads A1.
- Keep: B1, B3, B4, C10, C11, C12, D1, D4 (`[CALIBRATION]`/`[BUDGET]`), D7, D8, D10, A6, A9, and all doc-comment path references (E).
- Review gating first: the bare `eprintln!("[TRACE] …")` lines in `⚛️reactor/🔄️turn/🔦️more-work-sources-and-tracing/🦀️.rs` and `⚛️reactor/⏲️tasks/🔗️extension-continuation/🦀️.rs:54`.

## Appendix 1: every scoped print or tag hit (161 lines)

Verdict by family: `[STATS]`, `[MEMORY]`, `[HOP]`, `[SCOPE]`, `[DELIVERY]`, `b44.`, `b46.`, `[wave-P`, `[TRACE]`, `turn_state`, `Nakagin`, and bare test `eprintln!` dumps are remove. `[BUDGET]`, `[CALIBRATION]`, `[dsl-fixture-sweep]` summaries, `console.log` test and script reports, `usage:` and CLI output are keep.

| File | Line | Snippet |
|---|---|---|
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎟️session/🧪️tests/🔬️unit/🦀️.rs` | 103 | `    println!("[wave-P sizes] slot={slot} state={state} collision={collision} app={app} row={}", slot * PUZZLE3D_SESSION_` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️selection-scale/🦀️.rs` | 133 | `    eprintln!("b46.panelBody objects={objects} firstRowPresent={rows} continuation={paged} stampsTotal={stamped} bytes={` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️mutation-latency/🦀️.rs` | 17 | `        eprintln!("b44.native {row}");` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️mutation-latency/🦀️.rs` | 113 | `    eprintln!("b44.emit objects={} deleteOperations={} removed={first}", large.objects.len(), delete_operations.len());` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️mutation-latency/🦀️.rs` | 135 | `    eprintln!("b44.turns small={small_objects}objects/{small}turns large={large_objects}objects/{large}turns");` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️mutation-latency/🦀️.rs` | 342 | `    println!("{small}\n{nakagin}");` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️context/🏗️raw-app-fixture/🦀️.rs` | 474 | `    parts.push_str(&format!("stage {stage} unit {} {:.140?}; ", semio_plugin_reactor_app::LAST_MAINTENANCE_STAGE.load(st` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🕹️roster-and-read-laws/🦀️.rs` | 93 | `    eprintln!("local interaction read {request_id} turns={turns} bytes={}", capture.len());` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🍞️geometry-cache-and-step-budget-laws/🦀️.rs` | 101 | `    println!("[wave-P sizes] slot={slot} state={state} collision={collision} app={app} row={}", slot * PUZZLE3D_SESSION_` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/💡️suggestion-and-scene-laws/🦀️.rs` | 312 | `    eprintln!(` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/💡️suggestion-and-scene-laws/🦀️.rs` | 322 | `    eprintln!("nakagin lane paging: {}", census.lanes.iter().map(\|lane\| format!("{}={}leaves@depth{}", lane.key.trim_s` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️example-switch/🦀️.rs` | 136 | `    eprintln!("Nakagin world-3d surface presented {} nodes (cap {}) {}", census.nodes, semio_ui_contract::UI_DOCUMENT_NO` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧳️retained/🧪️tests/🔬️strict/🦀️.rs` | 56 | `                println!("[turns] {id}@{body}: decision {decided} inverse {inverted}");` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️testkit/🦀️.rs` | 339 | `/// since dispatch, and the lanes of every result page presented so far. Temporary `[TRACE]` capture for` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️testkit/🦀️.rs` | 360 | `            eprintln!("{action} settled turn={turn} ms={} census={} pages={lanes:?} fault={fault:?}", started.elapsed().` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️testkit/🦀️.rs` | 369 | `                eprintln!("{action} FAULT page operation={} turn={turn} ms={} census={} pages={lanes:?} fault={}", page.` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️testkit/🦀️.rs` | 378 | `            eprintln!("{action} turn={turn} ms={} total={} window={} pages={lanes:?} pending={}", started.elapsed().as_m` |
| `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/🦀️.rs` | 46 | `            eprintln!("usage: list-mutations <artifact> <standard> <subset> [<surface>]");` |
| `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/🦀️.rs` | 51 | `        eprintln!("this bridge does not answer {command} {artifact} {standard} {subset} {surface}");` |
| `✏️s/🔌️plugins/🧩️puzzle/🏭️bridge/🦀️.rs` | 84 | `    println!("{}", semio_framework_pack_json::to_string(&out));` |
| `✏️s/🧑‍💻dev/📜️script.ts` | 40 | `    console.log("[s-dev] checked retained Semio/Jack graph composition");` |
| `✏️s/🧑‍💻dev/📜️script.ts` | 90 | `      console.log(`[mcp-client-e2e] workspace folder ${folder}`);` |
| `✏️s/🧑‍💻dev/📜️script.ts` | 92 | `      for(const step of steps)console.log(`${step.ok?"PASS":"FAIL"}  ${step.step} — ${step.detail}`);` |
| `✏️s/🧑‍💻dev/📜️script.ts` | 94 | `      console.log(`mcp-client-e2e: ${steps.length-failed.length}/${steps.length} steps green over the two real .mcp.json` |
| `✏️s/🧑‍💻dev/📜️script.ts` | 110 | `      console.log(`[s-dev] stdio format claims preview: ${STDIO_FORMAT_CLAIMS_PATH} (${Buffer.byteLength(text)} bytes)`)` |
| `✏️s/🧑‍💻dev/📜️script.ts` | 115 | `      console.log("[s-dev] stdio format claims are current");` |
| `✏️s/🧑‍💻dev/📜️script.ts` | 120 | `    console.log(`[s-dev] generated ${STDIO_FORMAT_CLAIMS_PATH}`);` |
| `🌎️hub/🧩️compositions/🧩️puzzle/🧪️tests/🔬️rust-package-commands/🟦️.ts` | 13 | `    console.log(`puzzle-reserved-route-contributions: checks=${toolJobPuzzleReservedRoutesSelfTests({ toolJobPuzzleReser` |
| `🌎️hub/🧩️compositions/🧩️puzzle/🧪️tests/🔬️rust-package-commands/🟦️.ts` | 233 | `    console.log(`🧬️ ${targets.length} artifact mutation trees · ${totalLeaves} mutations · ${totalCovered} covered · ${t` |
| `🌎️hub/🧩️compositions/🧩️puzzle/🧪️tests/🔬️rust-package-commands/🟦️.ts` | 235 | `      for (const row of uncoveredByTree.sort((left, right) => Number(right.split("/")[0]) - Number(left.split("/")[0])))` |
| `🌎️hub/🧩️compositions/🧩️puzzle/🧪️tests/🔬️rust-package-commands/🟦️.ts` | 237 | `      console.log(`   ${uncoveredByTree.length} tree(s) with uncovered mutations — rerun with --by-tree to list them`);` |
| `🌎️hub/🧩️compositions/🧩️puzzle/🧪️tests/🔬️rust-package-commands/🟦️.ts` | 239 | `    for (const finding of errors.filter((f) => !f.what.startsWith("no 🧪️tests cases")).slice(0, 40)) console.log(`❌️ ${f` |
| `🌎️hub/🧩️compositions/🧩️puzzle/🧪️tests/🔬️rust-package-commands/🟦️.ts` | 240 | `    if (warnings.length > 0) console.log(`⚠️ ${warnings.length} derived-encoding gap(s) pending \`fixtures generate\` (c` |
| `🌎️hub/🧩️compositions/🧩️puzzle/🧪️tests/🔬️rust-package-commands/🟦️.ts` | 241 | `    console.log(errors.length === 0 ? "✅️ fixture contract satisfied" : `❌️ ${errors.length} error(s)`);` |
| `✏️s/🧑‍💻dev/🎭️variants/📘️stdio-pdf/🧪️tests/🚪️route/🟦️.ts` | 93 | `console.log("Selected Stdio PDF route agrees with TOML and opens the exact PDF 1.7 artifact through the product catalog"` |
| `✏️s/🧑‍💻dev/🎭️variants/📕️stdio-xlsx/🧪️tests/🚪️route/🟦️.ts` | 66 | `console.log("Selected Stdio XLSX route agrees with TOML and binds every XLSX variant to the owned development contributi` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🧩️service-composition/🧪️tests/🗺️document-open/↩️undo-owner-phases/🟦️.ts` | 190 | `  console.log(` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/🧩️service-composition/🧪️tests/🔁️peer-rebootstrap/🟦️.ts` | 159 | `      console.log("gis-map-peer-rebootstrap: clients=2 production-bootstrap=1 scene=controlled simultaneous=0");` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/💬️agent-reply/🟦️.ts` | 56 | `  console.log(`${state.toUpperCase().padEnd(4)} ${step} :: ${detail}`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/💬️agent-reply/🟦️.ts` | 161 | `  console.log(`\n=== ${label}\n    ${entry.command} ${entry.args.join(" ")}`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/💬️agent-reply/🟦️.ts` | 191 | `  console.log(`  (timed out waiting for ${label} after ${budgetMs}ms)`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/💬️agent-reply/🟦️.ts` | 333 | `  console.log(`\nscreenshot → ${SCREENSHOT}`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/💬️agent-reply/🟦️.ts` | 342 | `console.log(`\nos-mcp-agent-reply: ${outcomes.length - failed - skipped} passed, ${failed} failed, ${skipped} skipped of` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🛡️security/🟦️.ts` | 59 | `  console.log(`${ok ? "PASS" : "FAIL"}  [${seconds()} s] ${step} — ${detail}`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🛡️security/🟦️.ts` | 207 | `console.log(`security: ${green}/${rows.length} rows green in ${seconds()} s`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🤖️hub-agent-participant/🟦️.ts` | 70 | `  console.log(`${ok ? "PASS" : "FAIL"}  ${step} — ${detail}`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🤖️hub-agent-participant/🟦️.ts` | 98 | `  console.log(`hub-agent-participant-check: ${rows.length - red.length}/${rows.length} rows green against ${ORIGIN}`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🧩️plugin-coverage/🟦️.ts` | 69 | `const log = (line: string): void => console.log(`${new Date().toISOString()} ${line}`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🧩️plugin-coverage/🟦️.ts` | 241 | `  console.log(`${header}\n${table.join("\n")}`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🧩️plugin-coverage/🟦️.ts` | 395 | `  console.log(`${header}\n${table.join("\n")}`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🚶️user-path/🟦️.ts` | 58 | `  console.log(`${ok ? "PASS" : "FAIL"}  [${seconds()} s] ${step} — ${detail}`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🚶️user-path/🟦️.ts` | 193 | `      console.log(`INFO [${seconds()} s] the agent pane is bound to another space at withdrawal time; the user reopens t` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🚶️user-path/🟦️.ts` | 232 | `console.log(`user-path (${LOCALE}): ${green}/${rows.length} rows green in ${seconds()} s`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🤖️live-agent-loop/🟦️.ts` | 165 | `  console.log(`${state.toUpperCase().padEnd(4)} ${step} :: ${detail}`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🤖️live-agent-loop/🟦️.ts` | 272 | `  console.log(`\n=== ${label}\n    ${entry.command} ${entry.args.join(" ")}`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🤖️live-agent-loop/🟦️.ts` | 304 | `  console.log(`  (timed out waiting for ${label} after ${budgetMs}ms)`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🤖️live-agent-loop/🟦️.ts` | 747 | `  console.log(`\n  server-initiated requests seen: ${gateway.serverRequests.map((row) => row.method).join(", ") \|\| "(n` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🤖️live-agent-loop/🟦️.ts` | 753 | `console.log("\n=== transcript");` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🤖️live-agent-loop/🟦️.ts` | 754 | `for (const outcome of outcomes) console.log(`  ${outcome.state.toUpperCase().padEnd(4)}  ${outcome.step}`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🤖️live-agent-loop/🟦️.ts` | 757 | `console.log(`\nos-mcp-live-agent-loop: ${outcomes.length - failed - skipped} passed, ${failed} failed, ${skipped} skippe` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/📦️packages/🦀️rust/📜️script.ts` | 24 | `    const laws=await runAdmittedExactCargoLawsV1({control:exactCargoCallerControlV1(this.invocation,"exact-cargo:caller"` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/📦️packages/🦀️rust/📜️script.ts` | 25 | `    console.log(`native-service-runtime: exact=${laws.length} passed`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/💼️inference-quartet/🟦️.ts` | 53 | `  console.log(`${ok ? "PASS" : "FAIL"}  [${at()}] ${step} — ${detail}`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/💼️inference-quartet/🟦️.ts` | 258 | `  console.log(`inference-quartet: ${green}/${rows.length} rows green against ${ORIGIN}`);` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🌉️mcp-composition/🟦️.ts` | 37 | `  console.log(`services-mcp-composition: physical=${fixture.cases.length} independentAst=true independentAjv=true module` |
| `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/🧪️tests/🔌️service-composition/🟦️.ts` | 22 | `  console.log(`native-service-composition: cargo=1 real-owner=${fixture.services.length} generic-empty=1 passed`);` |
| `✏️s/🧑‍💻dev/🧩️service-composition/🧪️tests/🏷️ownership/🟦️.ts` | 138 | `  console.log(`s-dev-composition-source: neutral entries=${entries.length}, isolated neutral runtimes=2, independent AST` |
| `✏️s/🧑‍💻dev/🧩️service-composition/🧪️tests/🔄️lifecycle/🟦️.ts` | 71 | `  console.log(`s-dev-composition: ${fixture.cases.length} complete portable lifecycle vectors passed`);` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🔬️rust-package-commands/🟦️.ts` | 21 | `  await runAdmittedExactCargoLawsV1({control:exactCargoCallerControlV1(context.invocation,"exact-cargo:caller",0), invoc` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🎬️sequence-runtime/🪟️windows/🦀️.rs` | 137 | `            if let Err(error) = &outcome { eprintln!("[TRACE] Sequence exact-window runtime failure before close: {error` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🔁️generation3d-incremental-eval/🦀️.rs` | 205 | `        println!("[STATS] edit {} {} -> {} dirty={dirty:?}", row.widget, row.from, row.to);` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🔁️generation3d-incremental-eval/🦀️.rs` | 244 | `        println!("[STATS] burst {} = {value} dirty={dirty:?}", burst.widget);` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🔁️generation3d-incremental-eval/🦀️.rs` | 286 | `    println!("[STATS] height edit retessellations={retessellated} budget={}", row.max_retessellations);` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🔁️generation3d-incremental-eval/🦀️.rs` | 399 | `        println!("[STATS] chain scope censusMoved={census_moved} windows={window_bodies:?} panels={panel_bodies:?}");` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🔁️generation3d-incremental-eval/🦀️.rs` | 416 | `    println!("[STATS] chrome marks same={} different={}", fixture.chain_scope.chrome.same_marks.len(), fixture.chain_sco` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🧪️tests/🔬️flow-operators/🦀️.rs` | 150 | `            eprintln!("UnlinkedFlowExtensions: the process-wide registry was not restored: {reason}");` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️work-capacity/🦀️.rs` | 41 | `    eprintln!("interactionSelect reserved work items={} effects={}", ArtifactRetainedWorkCapacity::for_invertible_items(` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎚️slider-values/🦀️.rs` | 282 | `            eprintln!(` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🎚️slider-values/🦀️.rs` | 294 | `                        eprintln!("handed on to {owner}: {}", row_faults.join(" \| "));` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️fold-contract/🦀️.rs` | 163 | `    eprintln!("interactionSelect published: effects={}", settled.requested_effects.len());` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️tick-addressing/🦀️.rs` | 98 | `        eprintln!("run hops {}: attached={:?} hops={:?}", case.id, view.window_instances.iter().map(\|window\| window.id` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🦀️.rs` | 331 | `        println!("[MEMORY] {label}: retained={retained} peak={peak}");` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📈️hot-path-and-fault-laws/🦀️.rs` | 117 | `    eprintln!(` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📈️hot-path-and-fault-laws/🦀️.rs` | 233 | `        println!("[STATS] window-actions kind={kind_id} declared={} emitted={} emits={emitted_here:?}", declared.len(), ` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📏️surface-budget-and-retirement/🦀️.rs` | 60 | `            println!("[STATS] surface example={example_id} body={body_key} bytes={} bound={bound}", rendered.len());` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/📏️surface-budget-and-retirement/🦀️.rs` | 89 | `    println!("[STATS] pending_effects effects={}", effects.len());` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🧪️tests/🔬️brep-extension/🦀️.rs` | 219 | `            eprintln!("[HOP] {action} hops={} answered={} retained={:?}", receipt.hops, receipt.answered, cx.retained_pr` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs` | 74 | `    println!("[STATS] contributions payload chars={} pages={} page-bound={}", contributions.chars().count(), pages.len()` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs` | 129 | `    println!("[STATS] host-pushed chain finished: meshes={mesh_count}");` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs` | 131 | `    println!(` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs` | 185 | `        eprintln!("[STATS] shell burst rendering {body_key}");` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs` | 188 | `        println!("[STATS] shell burst {body_key} ok={} elapsed_ms={}", rendered.is_ok(), elapsed.as_millis());` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs` | 195 | `    println!("[STATS] shell boot burst total_ms={}", burst.as_millis());` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs` | 226 | `    println!("[STATS] served one-page contributions install chars={} elapsed_ms={}", contributions.len(), elapsed.as_mil` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs` | 266 | `    println!("[MEMORY] steady state: per-cycle={per_cycle} horizon={} headroom={headroom}", per_cycle * STEADY_STATE_CYC` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs` | 380 | `    println!("[STATS] before the install: {faulted_status}");` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs` | 384 | `    println!("[STATS] late install: pages={} page-bound={}", pages.len(), semio_framework::PUBLIC_INVOCATION_STRING_BYTE` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs` | 417 | `    println!("[STATS] late install ran {ticks} hops and painted meshes={meshes}");` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs` | 456 | `    println!("[STATS] re-push generations={before} -> {generations:?} owed={owed_per_run:?}");` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs` | 497 | `    println!("[STATS] requester deliveries={} worst work units/delivery={worst_work} worst turns/delivery={worst_turns} ` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🔁️extension-round-trip/🦀️.rs` | 499 | `    println!("[STATS] requester steps={} worst clock reads/step={worst} total={total_time:?} per step={:?}", reads.len()` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🕹️interaction-scope/🦀️.rs` | 106 | `            eprintln!("[SCOPE] {} {} windows={windows:?} panels={panels:?} measures={measures}", role.id, row.verb);` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs` | 129 | `        println!("[STATS] {}: kind={kind} unserved={unserved:?} pending={} owed={owed}", case.id, session.pending());` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs` | 170 | `    println!("[STATS] setContributions carried {owed:?} across {} page(s); restart ran {} hops", pages.len(), restarted.` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/⏱️flow-eval-tick/🧪️tests/🔬️unit/🦀️.rs` | 200 | `    println!("[STATS] run start: first={first:?} hops={} answered={} refreshes={owed_per_refresh:?}", receipt.hops, rece` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🕹️command-surface/🦀️.rs` | 55 | `/// the browser (`[TRACE] contributions scoped pack {"chars":272089,…}`) — the size a declared ceiling` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔓️flow-eval-release/🧪️tests/🔬️unit/🦀️.rs` | 24 | `    println!("[STATS] release hop capabilities={capabilities:?} addressable={}", semio_s_artifact_procedural_3d_preview_` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️unit/🦀️.rs` | 163 | `    println!("[STATS] window-actions kind={} declared={} emitted={} emits={emitted:?}", preview::WINDOW_KIND_ID, declare` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎮️commands/🎨️set-active-example/🧪️tests/🔬️unit/🦀️.rs` | 71 | `        println!("[STATS] viewer picker state {id} activeExampleId={picked:?} nodes={nodes:?}");` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎮️commands/🎨️set-active-example/🧪️tests/🔬️unit/🦀️.rs` | 98 | `    println!("[STATS] viewer viewed-document switch examples={} opened={opened:?}", seen.len());` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎮️commands/🎨️set-active-example/🧪️tests/🔬️unit/🦀️.rs` | 100 | `        println!("[STATS] viewer example {example_id} nodes={nodes:?}");` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎮️commands/🎨️set-active-example/🧪️tests/🔬️unit/🦀️.rs` | 133 | `        println!("[STATS] viewer setActiveExample {example_id:?} lanes={:?} carried={carried:?}", receipt.lanes);` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎮️commands/🎨️set-active-example/🧪️tests/🔬️unit/🦀️.rs` | 149 | `    println!("[STATS] viewer switch latch first={:?} second={:?}", run_actions(&first.effects), run_actions(&second.effe` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎮️commands/🎨️set-active-example/🧪️tests/🔬️unit/🦀️.rs` | 174 | `    println!("[STATS] viewer setActiveExample refusal={refused}");` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️eval-chain/🦀️.rs` | 87 | `        eprintln!("viewer run hops {}: attached={:?} hops={:?}", case.id, view.window_instances.iter().map(\|window\| wi` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🧪️tests/🔬️eval-chain/🦀️.rs` | 221 | `    println!("[STATS] viewer late install re-armed {ticks} ticks and painted meshes={meshes}");` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🔬️unit/🦀️.rs` | 81 | `        println!("[STATS] reason {} code={} verdict={:?}", reason.id(), reason.code(), reason.verdict());` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🔬️unit/🦀️.rs` | 120 | `        println!("[STATS] observation {id}: nodes={nodes:?} meshes={} tessellated={} stage={} progress={:?}", observatio` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🔬️unit/🦀️.rs` | 159 | `        println!("[STATS] scheduling {id}: {hop:?}");` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🔬️unit/🦀️.rs` | 201 | `        println!("[STATS] status {id}: cancellable={} cancelAction={} cancelArgs={}", status["cancellable"], status["can` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🔬️unit/🦀️.rs` | 292 | `    println!("[STATS] progress timeline: {} frames, {} non-idle, ratios {:?}", frames.len(), non_idle.len(), non_idle.it` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🔬️unit/🦀️.rs` | 317 | `    println!("[STATS] abort timeline: live={} cancelled={}", live["phase"], cancelled["phase"]);` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧊️generation3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧵️preview-eval/🧪️tests/🔬️unit/🖼️publication-and-cancel-laws/🦀️.rs` | 476 | `        println!("[STATS] onDemandRunEffects {id}: requests={requests:?} actions={actions:?}");` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧩️generation3d-example-geometry/🚚️mesh-delivery/🦀️.rs` | 220 | `    println!("[DELIVERY-BOUNDS] {} editPayload={:?} viewPayload={:?}", fixture.example, run.payload_bounds, run.view_pay` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧩️generation3d-example-geometry/🚚️mesh-delivery/🦀️.rs` | 221 | `    println!("[DELIVERY] {} roundTrips={} canonicalBytes={} triangles={} edgeSegments={} diagnostics={:?} payloadMeshes=` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧩️generation3d-example-geometry/🚚️mesh-delivery/🦀️.rs` | 222 | `    println!(` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧩️generation3d-example-geometry/⏱️calibration/🦀️.rs` | 113 | `    println!("[CALIBRATION] micros={measured} reference={} raw={raw:.2} factor={factor:.2}", calibration.reference_micro` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧩️generation3d-example-geometry/⏱️calibration/🦀️.rs` | 131 | `    println!("[BUDGET] {example}: {phase} {measured} us is over its {ceiling} us ceiling but inside the calibrated {scal` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧩️generation3d-example-geometry/🧰️harness/🦀️.rs` | 263 | `    println!("[STATS] {} handle={} triangles={} vertices={} edgeSegments={} edgeLength={:.9} closed={} boundary={} nonMa` |
| `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🧩️generation3d-example-geometry/🧰️harness/🦀️.rs` | 293 | `    println!("[BUDGET] {} evaluateMicros={} budget={} tessellateMicros={} budget={}", fixture.example, evaluate_micros, ` |
| `✏️s/🧑‍💻dev/🧩️puzzle/🧪️tests/🔬️typescript-package-commands/🟦️.ts` | 17 | `  console.log(`[owner-policy] Puzzle fill checks=${checks}`);` |
| `✏️s/🧑‍💻dev/🧩️puzzle/🧪️tests/🔗️browser-contribution/🟦️.ts` | 30 | `  console.log("Puzzle browser contribution: actual owner entry, package, engine and independent compiler/schema authorit` |
| `✏️s/🧑‍💻dev/💡️services/📦️packages/🦀️rust/📜️script.ts` | 14 | `    await runRepositoryCommand(this.invocation,"cargo",["check", "--locked", "--offline", "--manifest-path", manifest, "` |
| `✏️s/🧑‍💻dev/📐️cad/📦️packages/🦀️rust/📜️script.ts` | 16 | `class PreviewGeneratedScript extends BundleScript { async run():Promise<void> { const files=["cad_geometry.js","cad_geom` |
| `✏️s/🧑‍💻dev/🧹️fixture-sweep/🧪️tests/🔬️ownership/🟦️.ts` | 62 | `  console.log(`[dsl-fixture-sweep] exact native fleet receipt: ${JSON.stringify(evidence)}; assertions=${receipt.asserti` |
| `✏️s/🧑‍💻dev/🧹️fixture-sweep/🧪️tests/🔬️ownership/🟦️.ts` | 203 | `  console.log(`[dsl-fixture-sweep] ownership oracle: ${laws.length} fleet laws, ${dependencies.length} Cargo edges, ${fi` |
| `✏️s/🧑‍💻dev/🧹️fixture-sweep/🧪️tests/🔬️fleet-example-sweep/🦀️.rs` | 294 | `        eprintln!("[dsl-fixture-sweep] {} example dir(s), {} .semio fixture file(s) found, {} law-check(s) run across {}` |
| `✏️s/🧑‍💻dev/🧹️fixture-sweep/🧪️tests/🔬️fleet-example-sweep/🦀️.rs` | 296 | `            eprintln!("[dsl-fixture-sweep] unmapped fixtures (no registered ArtifactDsl app matches this extension — not` |
| `✏️s/🧑‍💻dev/🧹️fixture-sweep/🧪️tests/🔬️fleet-example-sweep/🦀️.rs` | 298 | `                eprintln!("  {entry}");` |
| `✏️s/🧑‍💻dev/🧹️fixture-sweep/🧪️tests/🔬️fleet-example-sweep/🦀️.rs` | 335 | `                        eprintln!("[dsl-fixture-sweep] soft-skip example coverage {}: missing {}/ with ≥1 .semio — mid-m` |
| `✏️s/🧑‍💻dev/🧹️fixture-sweep/🧪️tests/🔬️fleet-example-sweep/🦀️.rs` | 340 | `        eprintln!("[dsl-fixture-sweep] example asset coverage: {migrated} slug(s) on new 🖼️assets layout, {soft_skipped}` |
| `✏️s/🧑‍💻dev/🌊️flow/🧪️tests/🏷️ownership/🟦️.ts` | 24 | `  console.log(`Flow composition ownership: ${laws.reduce((sum, group) => sum + group.laws.length, 0)} exact native laws`` |
| `✏️s/🧑‍💻dev/🏗️fem/🧪️tests/🔬️typescript-package-commands/🟦️.ts` | 35 | `    console.log("[verify interactivity tool-jobs p6i] behavioural visual laws passed.");` |
| `✏️s/🧑‍💻dev/🏗️fem/🧪️tests/🔬️typescript-package-commands/🟦️.ts` | 41 | `    console.log("[verify interactivity tool-jobs p6h] behavioural microcursor laws passed.");` |
| `✏️s/🧑‍💻dev/🌊️flow/🧪️tests/🌿️catalogue/🦀️.rs` | 140 | `    println!("[STATS] app catalogue operators={} sections={} json_bytes={}", catalogue.operators.len(), catalogue.sectio` |
| `✏️s/🧑‍💻dev/🗄️stdio/🏘️composition/🏃️artifact-commands/🟦️.ts` | 22 | `    console.log(`semio member store producer source: ${verifySemioMemberStoreProducerSource(this.repoRoot)} self-tests p` |
| `✏️s/🧑‍💻dev/🗄️stdio/🏘️composition/🕸️artifact-graph/🟦️.ts` | 75 | `  console.log(`[stdio-package-contract] Cargo metadata packages=${contract.packages.length}`);` |
| `✏️s/🧑‍💻dev/🗄️stdio/🏘️composition/🕸️artifact-graph/🟦️.ts` | 115 | `  console.log(`[stdio-package-contract] Build graph rust=${contract.packages.length} typescript=${contract.packages.leng` |
| `✏️s/🧑‍💻dev/🗄️stdio/🧪️tests/📦️artifact-package-graph/🟦️.ts` | 75 | `  console.log(`[stdio-package-contract] source packages=${contract.packages.length} dag=valid`);` |
| `✏️s/🧑‍💻dev/🗄️stdio/🧪️tests/📦️artifact-package-graph/🟦️.ts` | 105 | ` console.log(`[stdio-package-contract] immutable pin fixtures=${fixture.cases.length} recordVersion=${manifest.version} ` |
| `✏️s/🧑‍💻dev/🗄️stdio/🧪️tests/📦️artifact-package-graph/🟦️.ts` | 155 | `  console.log(`[stdio-command-ownership] owners=${fixture.owners.length} routers=${fixture.routers.length} artifacts=${f` |
| `✏️s/🧑‍💻dev/🗄️stdio/🏘️composition/🛂️artifact-contract/🟦️.ts` | 81 | `  console.log(`[stdio-package-contract] AJV accepted=${fixture.accepted.length + 1} rejected=${fixture.rejected.length}`` |
| `🧰️framework/🔨️modules/📡️replication/📡️wire/🎮️command/📥️ingress/🧪️tests/🔬️unit/🦀️.rs` | 85 | `    eprintln!(` |
| `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔺️diff/🫴️receiving/🧪️tests/same-source.rs` | 422 | `    if let Err(failure) = &result { eprintln!("same-source close failed before authority retirement: {failure:?}"); }` |
| `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔺️diff/🫴️receiving/🧪️tests/same-source-cases.rs` | 5 | `pub(super) fn observe_close(poll:&semio_framework_value_native_owned::native_decoding::NativeReceivingEffectPoll<semio_f` |
| `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🪜️list-editor/🧪️tests/🦀️.rs` | 344 | ` eprintln!("alias rows needing the original controller: {controlled}");` |
| `🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/📜️script.ts` | 360 | `    console.log(`retained SPR resume oracle: ${fixture.resume.cuts.length} exact prefixes, next sequence/previous offset` |
| `🧰️framework/🔨️modules/📡️replication/📦️packages/🦀️rust/📜️script.ts` | 449 | `    console.log(`presence peer codec oracle: ${fixture.cases.length} neutral Rust/TypeScript vectors, ${fixture.cases.fi` |
| `🧰️framework/🔨️modules/📡️replication/📐️format/🔎️verification/🧪️tests/🔬️unit/🦀️.rs` | 79 | `    eprintln!("SPR resume: 6 verified prefixes survive byte-exactly; chain/sequence/offset continue; 12 wrong sink lengt` |
| `🧰️framework/🔨️modules/📡️replication/📐️format/🔎️verification/🧪️tests/🔬️unit/🦀️.rs` | 174 | `    eprintln!("retained SPR: 2 real writer commits, 224 LastCommit prefixes at 3 fuel grants; exact EOF required; one sp` |
| `🧰️framework/🔨️modules/📡️replication/📐️format/🔎️verification/🧪️tests/🔬️unit/🦀️.rs` | 236 | `    eprintln!("retained SPR: 26 hostile header/frame/commit/limit denials and 10 compressed grammar cases at 3 grants; c` |

## Appendix 2: `/home/deck`, `🎫️tickets` and `🗑️generated` lines in scope (non-ticket)

| File | Line | Snippet |
|---|---|---|
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧊️mutate-puzzle-3d-1/🥒️.feature` | 10 | `  `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/SEMANTIC-MUTATIONS-OVERHAUL/📓️derivation-rules.md`, and` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧊️mutate-puzzle-3d-1/🐍️.py` | 20 | `  `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/SEMANTIC-MUTATIONS-OVERHAUL/📓️derivation-rules.md`.` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️main/🪛️utilities/🔄️transform/🦀️.rs` | 11 | `//! `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️30/NON-DESTRUCTIVE-HISTORY-EDITING/📋️design.md` §5, §8). Both hosts` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🔣️.json` | 19 | `      "rationale": "A second implementation of the `s.puzzle.3d` scene document and its thirty-eight typed mutations, in` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🔣️.json` | 43 | `        "specificationSource": ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/SEMANTIC-MUTATIONS-OVERHAUL/📓️derivation-rules.m` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/◻️mutate-puzzle-2d-1/🐍️.py` | 29 | `  `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/SEMANTIC-MUTATIONS-OVERHAUL/📓️derivation-rules.md` — the` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/◻️mutate-puzzle-2d-1/🥒️.feature` | 10 | `  `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/SEMANTIC-MUTATIONS-OVERHAUL/📓️derivation-rules.md`, and` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/👁️overview/🪛️utilities/🖱️select/🦀️.rs` | 11 | `//! mutations are (design `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️30/NON-DESTRUCTIVE-HISTORY-EDITING/📋️design.md` §5, §8).` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🔣️.json` | 19 | `      "rationale": "A second implementation of the `s.puzzle.2d` board document and its twenty-six typed mutations, in P` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🔣️.json` | 43 | `        "specificationSource": ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/SEMANTIC-MUTATIONS-OVERHAUL/📓️derivation-rules.m` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🔌️handle/🪢️connect-handles/🦀️.rs` | 6 | `//! `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️30/NON-DESTRUCTIVE-HISTORY-EDITING/📋️design.md` §22.13).` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🖐️mutate-puzzle-5d-1/🥒️.feature` | 10 | `  `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/SEMANTIC-MUTATIONS-OVERHAUL/📓️derivation-rules.md`, and` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🖐️mutate-puzzle-5d-1/🐍️.py` | 20 | `  `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/SEMANTIC-MUTATIONS-OVERHAUL/📓️derivation-rules.md`.` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🪟️windows/🧊️3d/🪛️utilities/🔄️transform/🦀️.rs` | 13 | `//! `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️30/NON-DESTRUCTIVE-HISTORY-EDITING/📋️design.md` §5, §8).` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🔣️.json` | 19 | `      "rationale": "A second implementation of the `s.puzzle.5d` assembly document and its twenty-eight typed mutations,` |
| `✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🔮️oracles/🔣️.json` | 43 | `        "specificationSource": ".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️12/SEMANTIC-MUTATIONS-OVERHAUL/📓️derivation-rules.m` |
| `✏️s/🧑‍💻dev/📐️cad/🧪️tests/🔮️spatial-kernel/🧱️brepjs/🟦️.ts` | 4 | `/** 🧭️ `@semio-tech/cad-js/brepjs` — `SpatialKernel` backed by brepjs + OpenCascade WASM, kept ONLY as a vitest differen` |
| `🧰️framework/🔨️modules/📡️replication/📡️wire/🦀️.rs` | 3 | `//! contract: `.🧬semio/🦑️repo/🎫️tickets/26/07/27/PROTOCOL-BINARY-OP-LOG-LAYER/contract.md` `## Amendment`` |
| `🧰️framework/🔨️modules/📡️replication/📡️wire/🛰️server-frame/🦀️.rs` | 17 | `    /// `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️08/☀️16/MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS/`.` |
| `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🦀️.rs` | 7 | `//! Frozen contract: `.🧬semio/🦑️repo/🎫️tickets/26/07/27/PROTOCOL-BINARY-OP-LOG-LAYER/contract.md`` |
| `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🌐️foreign/🦀️.rs` | 4 | `/// dependency-edge law at `.🧬semio/🦑️repo/🎫️tickets/26/08/16/PLUGIN-DEPENDENCIES-ARTIFACT-CONTRIBUTIONS-AND-COMPOSITE-M` |
| `🧰️framework/🔨️modules/📡️replication/🎮️mutation/✏️edit/🦀️.rs` | 118 | `    /// `.🧬semio/🦑️repo/🎫️tickets/26/08/16/PLUGIN-DEPENDENCIES-ARTIFACT-CONTRIBUTIONS-AND-COMPOSITE-MUTATIONS/📋️contract` |
| `🧰️framework/🔨️modules/📡️replication/🎮️mutation/🚦️outcome-and-message/🦀️.rs` | 97 | `/// codes (`.🧬semio/🦑️repo/🎫️tickets/26/08/16/MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS/` |
| `🧰️framework/🔨️modules/📡️replication/📐️format/🦀️.rs` | 7 | `//! contract: `.🧬semio/🦑️repo/🎫️tickets/26/07/27/PROTOCOL-BINARY-OP-LOG-LAYER/contract.md` (`## protocol_format`).` |
| `🧰️framework/🔨️modules/📡️replication/⚔️conflict/🦀️.rs` | 6 | `//! `.🧬semio/🦑️repo/🎫️tickets/26/08/16/MUTATION-OUTCOMES-MERGE-POLICIES-AND-FIRST-CLASS-CONFLICTS/📋️contract-freeze.md`` |
| `🧰️framework/🔨️modules/📡️replication/🔗️causal/🦀️.rs` | 7 | `//! `.🧬semio/🦑️repo/🎫️tickets/26/07/27/PROTOCOL-BINARY-OP-LOG-LAYER/contract.md` `## Amendment` §`protocol_causal`.` |
