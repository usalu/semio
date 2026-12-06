ready to land: CM1b (7 files, after CM1a,MM1g-b5), CM1d (6 files, after MM2b2,H445A0p,HR2b2h), CM1e (7 files, after CM1b,MM1g-b5,HR2g) precheck OK; CM1c (2 files, after CM1b,JH2b8) reports only the queue's own pre-existing chain-conflict:host-capacity@H447g (H447g, JH2b8, A1l fail the same way on the real queue; CM1a OK); stages under /Users/ueli/semio-wave-sp/1205/CM3/{b,c,d,e}, queued last.

# CM3: CM1 follow-ups b..e (wave 14)

## Dedupe (first)
- CM1a (queued, `after A1l,H447g`) holds the gate identity class, the gate bounds file, the width contract and the tool-admission wiring. CM1b..e stack on its tree files (`cargo-width`, `cargo-gate`) and do not build a second module.
- MM2a2/b2/c3 (queued) hold the durable invocation ledger. CM1d extends its store (`lowerBounds`) instead of a new reader.
- MM1g-b5 and HR2g (queued) hold the broker file and the admission law (`admitWaitersV1` moved to `admission/⚖️law`). CM1e patches that law, not the old broker location.
- JH2b8 (queued, last holder of the product gate file) is the base of CM1c.
- CM2 (shared memory/disk model and the wait status view) was not touched; `W/coordination.md` has the line.
- Nothing else in `W/result-*.md` or the queue covers a launcher width, a broker cap or a one-list reader of the bounds.

## What each part changes
### CM1b: one width contract at the launcher (`repo cargo`)
- Before: `launchRepositoryCargoV1` wrote `CARGO_BUILD_JOBS:String(tokens)` and `SEMIO_COMPILER_PARALLELISM:String(local)` itself. A caller's `CARGO_BUILD_JOBS=1` was overwritten by the grant (8 in the replay), the jobserver had 8 tokens.
- After: `cargoLaunchWidthV1` (`🧮️cargo-gate`, uses `🔀️cargo-width`) is the only place. The caller's `-j` or `CARGO_BUILD_JOBS` is the request; no request means the grant (the cores never limit a launched run, a fleet grant may exceed them); the grant and the memory above the measured unit size of this invocation identity (`gate-bounds`, same file as the tool admission) only cut it. The jobserver tokens, `CARGO_BUILD_JOBS` and `SEMIO_COMPILER_PARALLELISM` all come from that one result. A narrowed width prints the CM1a line (en/de); an unnarrowed one prints nothing, because the tool admission already said it.
- New pure rule `cargoRustcCapV1`: width, plus the one pipelined rustc only when the unit is measured and the room holds it. Message `held` en/de in the cargo-width schema.
- Files: cargo-width (module, schema, test, oracle), cargo-gate (module, test), launcher.

### CM1c: product gate (`repo cargo`)
- `buildCapacityAskV1` appends the identity class `cargo#<16 hex>` after the command classes for `cargo` (new `buildCapacityIdentityLineageV1`), the same function the tool admission uses, so both paths share one `bounds.json` and one learned class.
- `bound` of the request lifts to the lower bound of the identity (`admitCargoBoundV1`, the line is printed once), the quiet forecast is off while a bound holds, `learn` records or supersedes the bound (`learnCargoBoundV1`: cancelled run records, completed run replaces, other failures change nothing), the standard label skips the identity class.
- `test-file` gates are not touched: a test suite has no resolved flags and the Cargo-specific overlap booking would be wrong there (numbered follow-up 1).

### CM1d: one reader of the durable bounds
- `InvocationStoreV1.lowerBounds()` lists every retained bound (the larger of competing ones, none that a newer completed run retired, none of a torn or foreign record, no age) with the same `retainedLowerBoundV1` the broker applies per identity.
- The early memory check (`unit-cache/🧠️preflight`) reads that list as source `ledger` next to telemetry, warden alarms and carving. Before, the only bound source of the check was the warden alarm list with a 7-day age, so a cancelled unit disappeared from the early check after a week. The call site passes `invocationLedgerRootV1(workspace)`.
- The warden cancel record keeps its hour; `readHostWardenCancelsSinceV1` documents it as the requeue window of an owner, not evidence (docstring only, no behaviour change). The preflight schema names the fourth source.

### CM1e: broker-side cap of concurrent rustc
- `AdmissionStateV1.maximumRunning`, `startAdmissionBrokerV1({maximumRunning})` (positive integer or an error) and `admitWaitersV1` stops the admission sequence at the cap. It holds for every wrapper that asks this broker, whoever spawned the rustc, so a wrapper of one job cannot run the second rustc Cargo's pipelining starts. A held unit stays queued and starts when a unit is done (no deadlock: the running unit never waits for a queued one). The admission law's self-test checks the cap.
- The launcher passes `maximumRunning:launch.rustcCap`. Decision documented in the cargo-width schema: the extra rustc of the pipeline overlap is allowed only when the unit is measured and the broker memory holds it; otherwise one job means one rustc. The 12/05 incident (unit 5522 MB, room 4096 MB) gets cap 1.
- A foreign `RUSTC_WRAPPER` that never asks this broker cannot be capped by the broker; that case is follow-up 2.

## Before / after (measured)
| | before | after |
|---|---|---|
| launcher with caller `CARGO_BUILD_JOBS=1`, grant 8 | jobserver 8, env 8 | jobs 1, `SEMIO_COMPILER_PARALLELISM` 1, cap 1, no overwrite (incident test) |
| `-j 12` under a grant of 4 | silent narrowing | width 4, line "Cargo-Breite 4 von 12 verlangt (durch das Flag -j), bestimmt durch die Kapazitaetszusage" |
| broker with plentiful memory, 2 units | both start | `maximumRunning:1` holds the 2nd (`admitted:false`), it starts at `done` of the 1st; cap 2 holds the 3rd |
| 4 broker tests on the unpatched live broker | n/a | 4 red (live), 4 green (patched) |
| `repo cargo` classes of `build -p semio-txt` (dev, release, 1 codegen unit) | `cargo`, `cargo:build`, `cargo:build:semio-txt` (one learned peak) | the same plus 3 distinct `cargo#<digest>` identities, equal to the Python model of `gate-identity` |
| `repo cargo` run cancelled at 5522 MB, retried with a bound dated 1970 | forgotten | bound recorded, retry books at least bound x 1.25, line printed once, completed run replaces it, a sibling identity is not raised |
| a cancelled unit in the early memory check after 30 days | gone (alarm age 7 days) | listed with source `ledger`, en and de |

## Proof
- Overlay `ov` (live process module + products/repo + CM1a tree + the live-based variant of the CM1a run file), pinned Python 3.14.4, `bun test --timeout 120000`, each run through `proof-slot.sh CM3`:
  - cargo-width 6 and cargo-gate 7 tests (CM1a's 9 plus the rustc cap, its incident replay and the launch contract: 600 generated launches equal the Python `launch` rule, all five authorities reached), existing `cargo-grant` 17 pass 1 skip (Windows);
  - `rustc-cap` 4 tests: named fixture cases, 500 generated states equal the Python model, the real broker over a socket with cap 1 and cap 2, invalid caps refused; 4 red on the live broker;
  - product `cargo-identity` 2 tests (identity equals the Python oracle of CM1a, incident replay through the real `withBuildCapacityV1`).
- Overlay `ov2` (live + MM2a/b/c trees + CM1d files): listing 1, the MM2 ledger tests (regression), preflight ledger 2, existing preflight tests; 16 pass 0 fail.
- tsc over the new and touched files: 0 errors in my files in both overlays; the remaining errors are the partial overlays' (startMs, missing `💻️os` modules, a pre-existing `joined` return at the product gate).
- Not run: `repo stage chain` (too many predecessors for a proof slot today). The chain variants of the launcher, broker, law, generation, product gate, invocation and warden files are the same textual patches as the live variants, applied to the predecessor trees (parse-checked with `bun build --no-bundle`); the precheck replays the chains on live and prints OK.

## Rules
- Schema first (the `held` message, the preflight source), en/de, Python oracle per behaviour, emoji docstrings, no comment inside definitions, no legacy path, cross-platform (no OS calls beyond file reads).
- Live files untouched. Overlays `ov`, `ov2` and the work files stay under `/Users/ueli/semio-wave-sp/1205/CM3` until the stages land; `🗑️generated/CM3` deleted at the end.

## Follow-ups (numbered)
1. `test-file` and `tsc` gates: a cancelled suite teaches nothing today. Needs its own bound class keyed by suite, without the Cargo overlap booking.
2. A foreign `RUSTC_WRAPPER` that does not ask the broker: cap it where the wrapper chain is built (`unit-cache` scheduler), or refuse a foreign wrapper under a grant.
3. Rust scheduler (`admission/🦀️.rs`) learns the cap as an environment value for the lines it prints; today the cap is only visible in the launcher line.
4. `repo stage chain CM1e` once the chain before it has landed (the broker law is hot-swapped by generation: confirm the adopted generation passes its self-test).
