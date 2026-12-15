# Solver settings in grid2d (status: implemented, root crate NOT compiled or tested)

## Files created or changed (grid2d root = ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🔲️grid2d; S = 🏅️standards/🔖️1/🪆️subsets/✳️any)
- Schema: S/🧬️schema/📸️snapshot (rs, json, graphql, proto, ts: WfcHeuristic2d, WfcRestartKind2d, WfcRestart2d, WfcSolver2d with refusal() and job_config(); snapshot field `solver`); S/🧬️schema/🔺️diff (same five leaves, lane `solver`).
- Mutation: new S/🧬️schema/🧬️mutations/🎛️change-solver (json, rs, schema json, diff, inverse, fixture-replay test); aggregate rs/json/graphql/proto(tag 17)/ts; mirrors in the root rs, package mirror, schema package, inferences mirror and create-tile mirror.
- Fixtures: every snapshot fixture gets the default solver, every diff fixture gets `solver: null`; new case 🎛️change-solver/🎛️retunes-the-solve (mutation, diff, outcome, before, after). change-rule diff fixture had a stray tiles patch that the oracle rejected; corrected by hand.
- IO text: grammar, ts keywords, mutation DSL (change-solver), snapshot DSL (`solver` last, id 12) and native construct/project with refusal check.
- IO binary: protocol record change-solver tag=16 and original receive arm. IO sqlite: sql and ts schema (6 columns before the ieee754 columns), rs/ts reader and writer, fixture json, tests.
- Examples: terrain and pipes set the default solver.
- Editor: command change-solver (enum, ids, publication contract, dispatch, action parsing, description EN/DE, example loader); grid window command "Change Solver"/"Solver ändern" and six localized args; artifact panel section "Solver"/"Löser" with four rows that open the pre-filled form; unit tests for the panel and dispatch.
- Host: S/../🔨️modules/🏠️host/💡️inferences uses `snapshot.solver.job_config()` for WfcJob::new and WfcRestore::new, records the typed failure kind (`failure`), and recognizes all three engine fault codes; four host tests.
- Fill tool: uses `solver.job_config()`; FillReason gains backtrack-budget-exhausted and attempts-exhausted (EN/DE, warning verdict), chosen from the child's typed failure.
- Oracle: S/🔮️oracles/🔣️.json (kind + vector + manifest), S/🧪️tests/🔲️mutate-grid2d-1/🐍️.py (solver model, refusal rules, change-solver build/apply/inverse, 13-record admissibility matrix) and 🥒️.feature rows; mount-contract DIRECTORIES.

## Design differences
- Flat restart record `{kind, base?, factor?}` (same as grid3d) instead of a tagged union.
- Cached solve key is the whole snapshot, so no explicit seed dependency hash exists to extend; the solver rides along automatically.
- Any engine failure kind ends the host inference as a contradiction (unchanged commit shape); the kind is kept on the job only. Fill tool reports it as a distinct reason.
- No rejected-case fixture directory (not a pattern in this tree); refusals are covered by Rust unit tests and the Python matrix.

## Tests
- `python3 -I S/🧪️tests/🔲️mutate-grid2d-1/🐍️.py`: 17 vectors replayed, 0 failures (includes the 13-record matrix).
- Rust: see "Open issues"; bun is not installed here, so the TS tests were not run.
- Rust compile: `repo cargo --store=isolated --configuration=prototype -- check -p semio-s-artifact-wfc-grid2d --lib --tests`. The leaf crates grid2d-snapshot, -diff, -create-tile, -inferences and -schema (mutation leaf, mapping function, sqlite and text IO) compiled with warnings only. The root crate (editor, host, fill tool, panel, all new Rust tests) never compiled: no pass/fail counts exist.
- `cargo test` was not run for the same reason, so the new Rust tests (mutation forward/inverse/validation, job_config mapping, host failure kinds on an odd ring: default gives Unsatisfiable, maxBacktracks 0 gives BacktrackBudgetExhausted, fixed restart with 2 attempts gives AttemptsExhausted, editor dispatch, panel rows) and the mount-contract tests are unverified.

## Open issues
- Blocked by the machine, not by this change: over about two hours the build queue starved ("waiting 2900 s" for capacity), the disk filled once (ENOSPC), and the shared framework crates were mid-refactor by other agents (E0252 duplicate `LawHygiene` in framework job-context facade, E0432 unresolved pair imports in os-store-codec-registry, E0433 `semio_plugin_publication_mounted` missing in plugin-retained-command-operation). None are in grid2d. Re-run the check and the tests once those settle.
- The host tests assume the engine fails the odd ring through search (budget 0 gives BacktrackBudgetExhausted; fixed restart base 1 with 2 attempts gives AttemptsExhausted), derived from the engine recovery() code; unconfirmed by execution.
- FillReason codes shift: Cancelled and Fault move from 2 and 3 to 4 and 5; grep found no fixture that pins them, unconfirmed by running tests.
- bun is not installed on this machine, so the TypeScript sqlite and suite tests (including the new solver columns and fixture parsing) were not run.
