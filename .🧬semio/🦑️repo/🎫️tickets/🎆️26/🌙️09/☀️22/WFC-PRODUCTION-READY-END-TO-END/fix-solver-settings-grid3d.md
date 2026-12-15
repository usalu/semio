# Solver settings, grid3d

Artifact `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧱️grid3d` (S = `🏅️standards/🔖️1/🪆️subsets/✳️any`). Status: **implemented end to end, NOT yet compiled or run** (see Open issues).

## Files
- Schema: `S/🧬️schema/📸️snapshot/🦀️.rs` (`Grid3dHeuristic`, `Grid3dRestartKind`, `Grid3dRestart`, `Grid3dSolver` with `refusal()` and the ONE mapping `job_config()`; snapshot field `solver`), `🔺️diff/🦀️.rs` (`solver: Option<..>`); mirrors json/ts/proto/graphql of snapshot, diff, mutations.
- Mutation `change-solver`: new dir `S/🧬️schema/🧬️mutations/🎛️change-solver/` (descriptor, payload schema, component, diff, inverse, test `🎛️retunes-the-solve`); aggregate `🧬️mutations/🦀️.rs` + history-target; mut-family and mirror packages; mutations unit tests (refusal table, no-op, rejected, apply+invert per restart kind, default == `WfcJobConfig::default()`).
- io: text grammar (ebnf, g4, grammar.semio) + `📝️text/🧬️mutations/🦀️.rs`; binary `📡️.protocol.semio` tag 17 + round-trip tests; sqlite snapshot (`🗄️.sql`, `🦀️.rs`, `🛬️native/🦀️.rs`, `🟦️.ts`, tests, semantic-admission fixture: 15 columns, 1068 bytes).
- Fixtures/oracle: all 51 snapshot/diff fixtures hand-fixed (`solver` default / `"solver": null`); new `🧪️tests/🧫️fixtures/🧬️mutations/🎛️change-solver/🎛️retunes-the-solve/*`; language-agnostic admissibility table `🧪️tests/🧫️fixtures/🎛️solver-settings/🔣️.json` (16 cases); `🔮️oracles/🔣️.json`; python replay `🧪️tests/🧩️mutate-wfc-grid3d-1/🐍️.py` + `🥒️.feature` (fixed a pre-existing wrong fixture path); root generator `🧪️tests/🔬️unit/🦀️.rs`, `🔬️store-fixture`; examples `blocks`, `pipes-3d`.
- Host `🔨️modules/🏠️host/💡️inferences/🦀️.rs`: both `WfcJobConfig::default()` sites (WfcJob and WfcRestore) now `snapshot.solver.job_config()`; inadmissible solver refused at admission. Host tests: odd-ring grid -> `wfc-backtrack-budget-exhausted` (maxBacktracks 0), `wfc-attempts-exhausted` (restart fixed 1, 2 attempts), mapping test, refusal test.
- Fill tool `S/✏️editor/🎭️modes/✏️edit/🛠️tools/🪣️fill/🦀️.rs`: same mapping, `FillReason::{BacktrackBudgetExhausted, AttemptsExhausted}` (EN+DE, Danger, `FillReason::of(kind)`), driven from `child.failure()`; tests added.
- Editor `S/✏️editor`: `Grid3dEditorCommand::ChangeSolver`, action `changeSolver` (retained ids, publication contract, describe, bridge), command in `🪟️windows/🧱️grid` with args heuristic/maxBacktracks/restart/restartBase/restartFactor/maxAttempts ("Change Solver" / "Solver ändern"), example switch emits `change_solver`, action-arguments fixture case, tests; settings UI = new "Solver" section in the existing artifact panel (`📌️panels/🗿️artifact`): activatable heuristic and restart rows (current marked), numeric settings as rows, EN+DE.

## Design differences
- `solver` is the LAST snapshot/diff field (proto 16) so positional sqlite ids stay stable. Payload of `change-solver` is flat, not nested under `solver`.
- `refusal()` rejects at mutation time (`mutation.invariant`); `job_config()` only clamps. Restart rows in the panel use defaults base 100 / factor 2.0. Numeric settings are edited via the palette form (no inline inputs).
- Cache key: the solve identity already hashes the whole snapshot, so the solver is included; `operation.seed` is only the RNG seed.

## Tests
- `python3 -I .../🧩️mutate-wfc-grid3d-1/🐍️.py`: PASS, 18 vectors / 18 kinds (jsonschema cross-check skipped, package absent).
- `repo cargo --store=isolated ... check --workspace --lib --tests`: snapshot crate compiled; later runs blocked (below). No `cargo test` result yet.

## Open issues
- The machine is saturated (capacity queue waited over 2 h; one disk-full episode; foreign in-flight framework breaks in store-codec-registry). Workspace tests, bridge bin tests, mount-contract and the ignored fixture generators (`debug_emit_mutation_fixtures`, `debug_emit_example_assets`) are still to run. Example `🗣️.dsl.semio` assets need regeneration with the latter.
- Unverified until compiled: DSL derives on nested `Grid3dSolver`; engine behaviour of the odd-ring tests (attempts/budget expectations); native sqlite field ids.
