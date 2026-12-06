restaged: JH1 -> JH1b, SI1 -> SI1b -> SI1c (after JH1b), LC1b -> LC1c (after SI1c); precheck OK for JH1b, SI1c, LC1c.

## SI1b
- Conflicts were only `⏱️profile/🟨️.mjs` and `⏱️profile/🧪️tests/🟦️.ts`; the other 14 files still equal live.
- Live landed a peer change that overlaps SI1: `profileCurrentPhaseV1` appends ` (done)` when every phase has ended (counter `openPhases`/`lastWasPhase`), and clears the progress of a finished phase.
- Hand merge keeps both intents on SI1's single model (stack of open entries + `lastEntry`): `profilePhaseStateV1` is unchanged; `profileCurrentPhaseV1` now returns `X (progress)`, else `X (done)` when no entry is open and the last start was a phase (a marker never ends), else `X`; `done()` clears the progress when the finished entry is the last started. Live's doc text kept. Live's counter variables dropped (replaced by the entry list).
- Tests: live's edits (lines 85-87, 116, and the "(done)" test) kept; SI1's phase-state test kept; both compatible.
- bases for the two files = current live sha256, blobs in `base/`; id SI1b.

## LC1b -> LC1c
- SI1b's gate and rust-change test tree files are byte-identical to SI1's, so LC1's same-path bases (SI1 tree files) stay valid; only ids changed: `LC1c`, `after: [SI1b]`. Precheck OK (no chain conflict).

## Proof
Overlay `1204/RS40/ov` (cp -cR of the framework tree, nice 15, BUN_RUNTIME_TRANSPILER_CACHE_PATH=0, SEMIO_TEST_PYTHON_BINARY=~/.local/bin/python3.14, bun --timeout 120000), SI1b + LC1c trees applied; deleted afterwards.
- profile tests: 14 pass, 2 skip, 0 fail.
- disk-recovery: 34 pass. rust-change (SI1 + LC1 cases): 26 pass.
- door tests: 9 pass, 6 fail = the same environment failures as SI1 reported (needs repo on PATH/.git); the heartbeat/cadence test passes alone (`-t "declared cadence"`, `-t "heartbeat|phase"`).
- command test: cannot start in a clone (`library-test-checkout-required`), as in SI1.
- tsc over the 14 stage TS files: 0 errors in them; 2 unrelated (live `graph/discovery` (84,34) read-only length; missing `.storybook` file in the clone).

## Not mine
Precheck also shows `JH1 conflict:profile,tests` (same two profile paths as SI1; needs a rebase onto SI1b's profile trees, since SI1b now lands the live "(done)" merge) plus many other stages in conflict.


## Addendum: JH1 (coordinator request)
- JH1 conflicted on the same two profile files, and its edit is not independent of SI1: JH1's `profileRunningPhaseV1` (innermost unsettled phase, a marker after it wins) changes what `profileCurrentPhaseV1` names, while SI1 and live name the phase started last. So the two profile paths are chained.
- JH1b: JH1's model kept; `profileCurrentPhaseV1` is the running phase plus live's ` (done)` (nothing open, last start was a phase, not a marker). Live's `(done)` test kept, its inner expectation changed to `lane.done-outer` (the outer phase still runs, JH1 semantics). Other 10 JH1 files unchanged (3-way merges onto live ok).
- SI1c: `profilePhaseStateV1` re-derived from the running phase (`ended:false` while the named phase runs; `{ended:true,open}` after a marker; `{ended:true}` when nothing is open); its test rewritten to JH1 semantics (outer named after an inner ends). Profile .mjs/.d.mts/tests bases = JH1b tree files, `after: [JH1b]`. Door files merge cleanly with JH1's door change (checked with merge-file).
- Queue: `JH1b`, `SI1c JH1b`, `LC1c SI1c`; JH2a `after` now names JH1b (HOLD-RS35 kept). JH2a still shows a chain-conflict on gate@MM1c-a2 (not profile).
- Proof (fresh overlay, JH1b+SI1c+LC1c applied, deleted): profile tests 16 pass 2 skip; disk-recovery 34; rust-change 26; door heartbeat/ended tests 2 pass; tsc over 25 stage TS files: 0 errors in them (unrelated: discovery(84,34), vitest ImportMeta, storybook file).