# wfc3d solver settings (worker report)

Artifact: `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d`. S = `🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Status
Implemented end to end. Rust compile/test NOT verified: the build host is out of memory (other apps hold 12.6 GB); the earlier framework E0061 is gone. Python oracle is green (24 vectors, 0 problems).

## Files changed (grouped)
- Schema: `S/🧬️schema/📸️snapshot/🦀️.rs` (Wfc3dHeuristic/RestartKind/Restart/Solver, validate, from_parts, canonical text, single `job_config()` mapping, `solver` field), `🔺️diff/🦀️.rs`, mirrors json/graphql/proto/ts of snapshot, diff, mutations (`parseChangeSolver` in ts).
- Mutation: new `S/🧬️schema/🧬️mutations/⚙️change-solver/` (leaf, diff, inverse, payload schema, descriptor, 3 test modules), aggregate enum/KINDS/builder, history-target, rust mirrors (2).
- IO: text mutations DSL + grammar (semio/g4/ebnf), binary protocol tag 20 + original wire, text/binary snapshot DSL (optional canonical solver text), native sqlite carrier, sqlite sql/rs/ts + fixture.
- Editor: command vocabulary, graph-view bridge (args, `wfc3d.solver.invalid` notice), command catalog + args + description (EN/DE), retained commands, window commands, ts roster.
- Host: `🔨️modules/🏠️host/💡️inferences/🧮️job-core` uses `snapshot.solver.job_config()` for `WfcRestore::new` and `WfcJob::new`.
- Fill tool: `WfcJob::new` uses the mapping; `FillRunReason` gains BacktrackBudgetExhausted/AttemptsExhausted (EN+DE, danger verdict), chosen from `child.failure()`.
- Examples: three snapshot literals get `solver: Default::default()`.
- Oracle: `🔮️oracles/🔣️.json`, `🧪️tests/🧩️mutate-wfc3d-1/🐍️.py` + `🥒️.feature`, mount-contract fixture.
- Fixtures: 3 new `⚙️change-solver` quintets; `"solver":null` added by hand to the 21 existing diff fixtures.
- Tests added: snapshot validation/canonical text/JSON omission, io round trips (mutation text+binary, snapshot text+pack, default unchanged, invalid refused), host (settings reach WfcJob: unsatisfiable / backtrack-budget / attempts-exhausted; mapping), editor command, aggregate fixture table (21 kinds), schema six->seven fields.

## Design differences
- Default solver is omitted from every carrier (skip_serializing_if), so existing fixtures and examples stay valid; snapshot JSON schema does not list `solver` as required. Diff keeps `solver: null`.
- Mutation payload nested `{solver:{...}}`; text/binary operations are flat scalar fields.
- No config/properties window exists in wfc3d (`🎚️config` is camera/orbit/tile only). The settings UI is the localized `change-solver` command form; a read-only Solver section in the artifact panel was NOT added (interaction-domain topology risk, not runnable here).
- No solve dep-hash/cache key includes the seed today, so none was changed.

## Tests run
- `python3 -I 🧪️tests/🧩️mutate-wfc3d-1/🐍️.py --fixtures ...`: 24 vectors, 0 problems.
- `repo cargo ... check --workspace --tests`: run 1 found 3 missing `solver` initializers (fixed); run 2 blocked by framework E0061 (since fixed upstream); runs 3-6 produced no Rust error from wfc3d but ended on capacity refusals (admission-tempfail, then `cargo needs at least 1664 MB ... machine could give out only 434 MB`). The wfc3d crates have therefore never been compiled.
- `cargo test`: not yet run.

## Open issues
- Verify compile and run touched crates' tests once the framework arity error lands.
- Host backtrack-budget/attempts tests use a 6-free-slot plus 3-cycle instance copied from the engine's thrashing fixture; unverified until run.
- Panel Solver section (see above).
