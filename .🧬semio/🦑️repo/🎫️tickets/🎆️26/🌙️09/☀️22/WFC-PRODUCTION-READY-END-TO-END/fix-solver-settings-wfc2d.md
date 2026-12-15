# Solver settings in wfc2d (report)

Status: implemented end to end; Rust NOT yet compiled to green (see Open issues). Python oracle green.

## Files (A = artifacts/◻️2d, S = A/🏅️standards/🔖️1/🪆️subsets/✳️any)
Schema: S/🧬️schema/📸️snapshot/{🦀️.rs,🔣️.json,🟦️.ts,🛰️.proto,🔗️.graphql} (Wfc2dSolver, Wfc2dHeuristic, Wfc2dRestart(Kind), validate/from_parts/canonical text, snapshot field `solver`); 🔺️diff/{🦀️.rs,🔣️.json,🟦️.ts,🛰️.proto,🔗️.graphql} (`solver` lane); unit tests.
Mutation: new leaf S/🧬️schema/🧬️mutations/⚙️change-solver/ (🦀️.rs, 🔺️diff, ↩️inverse, 🔣️.json, 🧬️schema, 3 test cases); aggregate enum/KINDS (now 21) + builder; mirrors json/proto/graphql/ts; diff-crate, reseeds-crate and root mirrors, A/🦀️.rs.
IO: S/🚪️io text snapshot (flat DSL fields, native table ids 8..11), text/binary mutation codecs (ChangeSolver, wire tag 20, pre-validated), grammar specs, sqlite (🗄️.sql column, rs, ts, fixtures), examples (rs+ts), suite support ts, io unit tests.
Host: A/🔨️modules/🏠️host/💡️inferences/🦀️.rs: `solver_job_config(&Wfc2dSolver)` is the single mapping, used by both WfcRestore::new and WfcJob::new (no WfcJobConfig::default() left); tests added in 🧪️tests/🔬️unit.
Fill tool: S/✏️editor/🎭️modes/✏️edit/🛠️tools/🔣️fill/🦀️.rs uses the same mapping; new FillRunReason BacktrackBudgetExhausted / AttemptsExhausted (EN+DE, codes from WfcFailureKind::code(), danger verdict), routed via child.failure().
Editor: command enum/routes/retained ids/publication contract `change-solver`, dispatch (+ arg parsing, lenient restart normalisation), arg helpers arg_optional_u64/f64, graph command catalog with select/number args (EN "Change Solver", DE "Solver ändern"), action_describe EN+DE, 🟦️.ts kinds, imports, unit tests.
Fixtures/oracle: 63 existing fixtures got `solver`; new fixtures ⚙️change-solver/{retunes,rejects-zero-attempts,keeps-the-default-solver}; Python oracle (🧩️mutate-wfc2d-1/🐍️.py), 🥒️.feature rows, 🔮️oracles/🔣️.json.

## Differences from canonical
- Payload is nested `{solver:{...}}`; text DSL/binary/snapshot DSL carry flat scalars; sqlite stores one canonical-text column.
- No solve dep hash/cache key contains the seed in this artifact (only entropy deps on slots/tiles), so nothing to extend; both solve paths read the same snapshot field.
- Settings UI is the command's localized arg form (select/number fields) in the existing command catalog; no new panel section.
- no-op case fixture status is "rejected" (warning mutation.no-op) as the Rust fixture harness only knows applied/rejected; rejects-zero-attempts is not in the oracle JSON/feature (mutate law needs after!=before) but is replayed by Python.

## Commands
- `python3 -I 🐍️.py` in 🧩️mutate-wfc2d-1: "21 kinds, 0 divergence(s)" PASS.
- `repo cargo --store=isolated --configuration=prototype -- test --workspace --no-run` in A: first run found 2 borrow-after-move errors in my snapshot IO (fixed). Later runs failed in unrelated framework crates mid-edit by others (job-context LawHygiene duplicate import, store-codec OriginalPairJob imports), then disk-full, then capacity queue (>6000 s waiting, memory saturated by other agents).

## Open issues
- Rust compile and all cargo tests (schema, io, mutations, host, editor, mount-contract) are unverified; expect small compile fixes (unused imports in trimmed test files, DslEnum Option<u64>/Option<f64> support, guessed DSL line syntax in io unit tests, docstring emoji uniqueness after scripted replacement).
- Re-run: `repo cargo --store=isolated --configuration=prototype -- test --workspace` in A.
