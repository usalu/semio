ready to land: TG5 (/Users/ueli/semio-wave-sp/1206/TG5, 8 files, queue line 1, no `after`): the land typecheck gate ends on measured compiler progress, never at a fixed wall budget; a loaded host only stretches wall time.

# TG5 (12/06): the typecheck gate must not depend on host load

## 1. Dedupe / findings
- Already in live: fleet offload of the typecheck (`viaFleet`, `pendingTypecheck` with local fallback), importers-only scope (changed files + importers), `unverified`/requeue plumbing (TG2b/TR1). Not rebuilt.
- Root causes found in code: (1) `budgetMs 600000` is a wall clock handed to the compiler call, so at load 65-100 the gate times out regardless of work; (2) the compiler cache dir is `hash(overlay root)`, and its incremental file is named by the hash of the file list, so no landing ever reused another's state; (3) the compiler asked for capacity as `batch`.
- TG4 (in flight) is based on an older gates file than live; TG5 is based on live gates and does not depend on TG4 (TG4 will need its gates base refreshed, its own problem).

## 2. What is staged (module `🚉️land/⏱️typecheck-progress`, schema first, en/de)
- (c) Progress instead of a wall budget: the compiler process CPU time is sampled (`ps`, posix; Windows/no `ps`: wall fallback stretched by load per CPU). Run ends only when CPU time passes the ceiling (4 x measured expectation, floor 600 s CPU: runaway) or does not rise for 900 s (stalled). Expectation = median of measured runs of the key (`project:warm|cold|live`, scaled by roots), kept in `land-warm/<key>/progress.json` via `📈️progress-rate` history. Expiry throws `[aborted] ...` (en/de) which `landCompilerAbortedV1` reads as unverified (infrastructure), never caused. The compiler call gets only the 6 h last ceiling. Progress lines every 60 s in the land log.
- Capacity reservation: the compiler asks capacity as `interactive` (critical path) through the host-capacity protocol variable; `🛂️capacity` takes the class from the environment (default `batch`).
- (a) Warm incremental state: the overlay compiler cache moved to `<overlay>/🗑️generated/🔬️typecheck-warm` (fixed relative place, so tsbuildinfo relative paths are identical in every overlay of the same depth), seeded from `land-warm/<tsc version key>/<project>.tsbuildinfo` and persisted after every settled run (tmp+rename, 256 MB cap). Proven with the real tsc 5.9.3: second overlay rechecks nothing (test).
- (b) Baseline reuse: the persisted state is the live baseline for tsc; the verdict-level baseline (live-reds ledger, TG1/TG2b) is unchanged.
- (d) Offload: unchanged and kept (fleet first, local fallback); the local fallback now no longer times out.

## 3. Measurement, one real stage (TC1o, 31 checked files, 147 files incl. 116 importers, load 75-100)
| run | result |
|---|---|
| before (live gate, cold, fixed 600 s) | `compiler.timeout 600 s` after 625 s: NOT VERIFIED (reproduces the 12/06 requeue) |
| after, cold first run (load 100 -> 75) | finished, verdict delivered in 447 s (24 real TC1o errors reported, not a timeout) |
| after, second overlay, warm state seeded | finished in 650 s at load 75 (no gain) |
| after, own 5 files, warm | passed in 594 s at load 60 |
- Honest limit: `tsc --extendedDiagnostics` of the warm run shows Check time 0 but Parse 52 s + Program 114 s + Bind 64 s (8,483 files): incremental saves only checking, parse+bind of the whole closure (~115-130 CPU s) remains. So (a) does not make cost independent of tree size; (c) makes completion independent of load (no more load-induced timeouts; a runaway or stall is the only end). Follow-up 1: cut the program (project references / declaration-only closure for importers) so parse+bind scales with the stage, not the library. Follow-up 2: warm slot per live generation instead of last-settled. Follow-up 3: a fleet worker with a resident warm program for the typecheck remote operation.
- The first stages through the new gate will show `typecheck library:cold` then `:warm` lines.

## 4. Proof (overlay `~/.l-H403/o/3f08/TG5`, APFS clone of live `🧰️framework`, pinned bun, nice 5)
- New test (7 tests): schema validates policy/vectors; JSON vectors (judge, expectation, fallback, `ps` parse, 11 whole runs on a virtual clock, incl. 1200 s wall run on a loaded host that finishes) agree with the hand-written values AND with the independent Python model `🐍️.py`; en/de expiry texts recognised as unverified by the gate; priority env reaches the compiler; seed/persist/history; real tsc relocatability. 7/7. Capacity test 3/3 (new case: class from environment).
- Gate-restricted tsc of the 5 staged TS files: passed (first run found 2 test typing errors, fixed).
- Not run: land `🧪️tests/🟦️.ts` and baseline typecheck tests (overlay clone was stale against live: `openDeadline` missing in a peer module); the land will run them.
- Proof slots were full for 40 min; ran direct, niced, small tests only.
