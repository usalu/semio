# Status 2026-11-29 12:30 (Process Plugin End to End)

## Progress

The work splits into product defects found by real-browser scenarios, fixed natively, then shipped by a hub wasm rebuild (~55-60 min each) and re-verified in the browser.

### Fixed (source + native laws; most also verified in the browser on a published hub)
| Feature / defect | Fix | Evidence |
|---|---|---|
| Hub guest panic on every document load (`sealed source requires original granted handback`) | resolved by later retirement source; rebuild | `sealed-handback-panic.md`, interactions 16/16 |
| Select All on flat `geometry` domain selected nothing | framework enumerates the app's interaction topology; `multiple` mode | `select-all-granularity.md`, browser B1 pass |
| Viewer Copy / Export / role switch back after refusal | framework viewer clipboard work + bridge semantic refusal no longer latched | `viewer-reserved-routes.md`, viewer 16/16 (20:00 hub) |
| Editor Copy / Cut / Paste (not implemented) | clipboard hooks + `paste_emit`/`cut_emit`, fragment media type | `process-clipboard.md` (browser: copy/paste works) |
| Placement commit killed the guest (`pending keyed document original authority disappeared`, `keyed cancellation claim lost its original document`) | cancellation issuer restarts admission on a fresh document scope | `placement-authority.md`, `scenario-world.md` |
| Cancel whole-document load poisoned the instance | lifecycle close effects carry the resident Source turn | `cancel-load-cleanup.md` (native 5/5) |
| Oversized Load Model file silently ignored | typed refusal + localized notice (wasm + native) | `load-model-size-notice.md` |
| Export Document refused (`document-transfer.shell-owned`) | shell performs transfer even when declared as program action | `regressions-e0000.md`, transfer X0-X16 pass |
| First Undo took ~24 s | per-prefix memoized kernel replay shared by all consumers | `undo-latency.md` (native 1.8 s → 0 ms) |
| Viewer refused documents with history | viewer declares cold replay catalog like the editor | `viewer-replay-import-history.md` (native 2/2) |
| Kernel: notch repeat, OBJ coplanar facets, coincident tests, preview failure reason swallowed | unify boundary edges, merge coplanar faces, surface notice | `kernel-coincident-subtract.md` |
| Kernel differential matrix 118/258 failing, 18 timeouts, 676 s | tracer/solver/cone/shell-count fixes | `kernel-differential-matrix.md` (69 failing, 0 timeouts, 20 s) |
| Row toggles had no pressed state; pane toggles no expanded state; duplicate "Artifact" names | `RowAction.pressed` through contract → `aria-pressed`; `aria-expanded`/`aria-controls`; Command groups as labelled tablist | `place-row-a11y.md`, `a11y-pane-toggles.md` |

### Fundamental (non-process) issues fixed on the way
- Shared `node_modules` store rewritten by a second checkout (`~/.l/hpilot`, fleet pilot) → semio imported foreign code; clone now copies the store (`shared-node-modules-links.md`).
- Capacity governor starved large requests (backfill without aging) → aged head + EASY backfill (`capacity-starvation.md`).
- Browser runner leaked orphaned Firefox (GBs each) and was not capacity-gated → gated + reaps its port + retries on guard cancellation (`run-forest-render.sh`).
- Hub build script misreported status and did not retry guard-killed rustc → success only on cargo `Finished`, retries (`hub-build.sh`).
- `recursion_limit` build blockers in stdio crates.

### Coverage
Feature audit (`feature-coverage-audit.md`): 164 features; scenarios added for history edit (25/32 pass), world/placement, all 29 extension machines, workshop update, imports. Acceptance now runs 19 browser scenarios + native suites (`acceptance.sh`).

## In flight
- Pane toggle `aria-expanded` is stale/inverted live → harness waits forever; agent fixing (blocks the whole browser acceptance right now).
- JSON/TXT import formats declared but unsupported; Undo disappears after a placement → agent.
- Kernel iteration 2: revolved annulus (16), non-manifold contact (31).

## Expected finish
- Next green browser acceptance: after the aria fix (TS, no rebuild) ~1 h.
- Remaining Rust fixes (import/undo, kernel iteration 2) need one more hub rebuild (~1 h) + acceptance (~1.5 h) + native suites: realistically **~4-5 h**, assuming no new shell rework lands under the harness.

## Problems faced
1. Memory: 16 GB host; process3d editor test links ~7 GB, hub build 3 GB, each headless Firefox ~2.5 GB. Parallel agents mostly *waited* in the capacity queue (often 30-60 min per cargo run) and the memory guard SIGTERMed builds.
2. A finishing subagent wiped the shared `🗑️generated` (≈40 GB of cargo caches, logs, reports) following the "delete generated when done" rule → full rebuilds.
3. Concurrent edits by other tickets: in-flight compile errors, a shell rework that removed the Actions panel (harness rewritten), TS hot updates mid-run.
4. Hub wasm rebuild latency (~55-60 min) dominates every Rust iteration.

## Resource use
Peak ~10 concurrent agents (Sonnet for fixes, Haiku for the audit). CPU was rarely the limit (load 4-7 of 10 cores); **memory was**: the machine ran at the capacity floor almost continuously. More agents would not have helped — they queue on the same memory. The fleet (other machines) is still under development, so all work ran natively here.

## Clean long-term speedups (recommendations)
1. **Split the hub wasm build**: incremental, per-crate cached build of the process hub (codegen-units/sccache-like content-addressed artifacts shared via the fleet cache endpoint) so a one-file Rust fix ships in minutes, not 55 min. Same for `process3d` editor tests: reduce the 7 GB link by splitting the test crate and using `-Zshare-generics`/dylib test harness.
2. **Fleet offload**: route cargo/browser jobs through the capacity governor to fleet machines (the governor already knows memory); a single 16 GB host cannot run >1 heavy job.
3. **Per-agent output dirs**: `🗑️generated/<agent>/` owned by its creator; shared caches (cargo target) live in `.cache/b/...` content-addressed, never inside a ticket folder; ticket close deletes only the closer's own dir. Change the CLAUDE.md rule accordingly.
4. **Stable test surface**: scenarios should address actions via the declared action ids (data attributes from the UI contract, e.g. `data-action-id`) instead of visible labels/layout, so shell reworks do not break all e2e tests; publish the contract as part of the renderer's a11y tree.
5. **Native browser-equivalent harness**: the process3d native laws should drive the same shell view model the browser sends (as done for placement), so most browser defects reproduce natively in seconds.
6. **Governor hygiene**: reap orphaned children (Firefox) by process group; record jobs' actual peak memory to right-size reservations; expose a "hold for build" priority for the critical path.
7. **Agent protocol**: agents must keep the shared tree compiling between edits (compile-check before writing the next file) and never `pkill` broad patterns.
