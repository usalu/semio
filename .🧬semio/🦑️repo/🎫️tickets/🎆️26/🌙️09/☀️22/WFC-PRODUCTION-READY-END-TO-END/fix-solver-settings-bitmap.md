# Solver settings in the bitmap artifact

Status: implemented end to end, NOT yet compiled in full (see Verification). Artifact: `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🖼️bitmap`, subset `S` = `🏅️standards/🔖️1/🪆️subsets/✳️any`.

## Design
- Snapshot field `solver {heuristic, maxBacktracks?, restart{kind, base?, factor?}, maxAttempts}`; default equals `WfcJobConfig::default()`.
- Mutation `change-solver` (payload `{"ChangeSolver":{"solver":{...}}}`, binary tag 13, text op `change-solver`, inverse carries the previous settings, no-op when identical).
- One mapping fn `BitmapSolver::job_config()` used by host inference (`WfcRestore::new` and `WfcJob::new`) and the fill tool.
- Refusal (`mutation.invariant`, target `solver`): maxAttempts 0; `never` with params; fixed/luby without base or base 0 or with factor; geometric without base/factor, base 0, factor not finite or <= 1.
- Fill tool reasons `backtrack-budget-exhausted` / `attempts-exhausted` (EN+DE, via `child.failure().kind`); editor fault notices `wfc-backtrack-budget-exhausted` / `wfc-attempts-exhausted` (EN+DE) for the host fault detail.
- Editor command `change-solver` (selects heuristic/restart, numbers maxBacktracks/restartBase/restartFactor/maxAttempts; empty = unset), EN "Change Solver" / DE "Solver ändern", plus `action_describe` EN+DE and set-active-example pushing `change_solver`.

## Deviations from the canonical design
- Typed Copy enums (`BitmapHeuristic`, `BitmapRestartKind`) instead of strings so the retained diff path stays bounded; `BitmapSolver` has a hand-written `ImmutableRootProjection` because the derive rejects enums.
- Bitmap has no settings panel; its input window is a canvas surface whose command catalog is the settings form, so the UI is the localized `change-solver` command form (accessible through the shared catalog renderer). No separate panel was added.
- Text DSL uses flat keys `solver-heuristic`, `solver-max-backtracks`, `solver-restart`, `solver-restart-base`, `solver-restart-factor`, `solver-max-attempts`; SQLite gets a 7th table `wfc_bitmap_solver`.
- Solve dep hash / cache key: the bitmap host solve has no separate hash; the whole snapshot (now including `solver`) is the dependency, so no extra key code was needed.

## Files (S unless noted)
- Schema: `🧬️schema/📸️snapshot/{🦀️.rs,🟦️.ts,🛰️.proto,🔗️.graphql,🔣️.json}`, `🧬️schema/🔺️diff/{🦀️.rs,🧳️retained.rs,🟦️.ts,🛰️.proto,🔗️.graphql,🔣️.json}`.
- Mutation: new `🧬️schema/🧬️mutations/⚙️change-solver/` (component, diff, inverse, payload schema, descriptor, tests `⚙️tightens`, `⚙️relaxes`); edited `🧬️mutations/{🦀️.rs,🟦️.ts,🛰️.proto,🔗️.graphql,🔣️.json,🧳️retained/🦀️.rs,🎯️history-target/🦀️.rs,🧪️tests/🔬️unit/🦀️.rs}`; mirrors `🧬️schema/📦️packages/🦀️rust/🦀️.rs`, `🧬️schema/📸️snapshot/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`, `🧬️schema/💡️inferences/📦️packages/🦀️rust/🦀️.rs`, `✏️editor/📦️packages/🦀️rust/🪞️mirror/🦀️.rs`, root `A/🦀️.rs`.
- IO: `🚪️io/📝️text/{📸️snapshot/🦀️.rs,📸️snapshot/🟦️.ts,🧬️mutations/🦀️.rs,🧬️mutations/📖️.grammar.semio}`, `🚪️io/💾️binary/🧬️mutations/📡️.protocol.semio` (+unit test), `🚪️io/🪶️sqlite/📸️snapshot/{🗄️.sql,🟦️.ts,🦀️.rs}` (+tests/fixtures).
- Editor: `✏️editor/{🦀️.rs,🎛️command-and-action-bridge,📝️artifact-editor,🧵️retained-commands,🎭️modes/✏️edit/🪟️windows/🖼️input,🎮️commands/🎬️set-active-example,🎭️modes/✏️edit/🛠️tools/🌡️fill,🧪️tests/🔬️unit}`.
- Host (`A/🔨️modules/🏠️host/💡️inferences/{🦀️.rs,🧪️tests/🔬️unit/🦀️.rs}`).
- Examples: `📚️examples/{🚪️rooms-16,🌸️flowers-24}` (Rust builders and `🗣️.dsl.semio` assets edited by hand).
- Fixtures/oracles: `🧪️tests/🧫️fixtures/🧬️mutations/⚙️change-solver/{⚙️tightens,⚙️relaxes}` (5 leaves each), `solver` added to all 51 snapshot/diff fixtures, 16 retained bases, resize-narrow, pin-batch; `🧳️retained/🔣️.json` +4 cases (applied, no-op, 2 refused); `🔮️oracles/🔣️.json`, `🧩️mount-contract/🔣️.json`, `🧩️mutate-bitmap-1/{🥒️.feature,🐍️.py}` (independent Python replay, refusal table, optional jsonschema check).

## Verification
- `python3 -I 🧩️mutate-bitmap-1/🐍️.py` (Pillow stubbed because Pillow is not installed on this machine; the stub only affects the retained-carrier check): 19 vectors, 9 pin-batch, 15 solver cases, 56 retained cases, 0 failures. jsonschema is not installed, that cross-check is skipped.
- `repo cargo ... check -p semio-s-artifact-wfc-bitmap-snapshot`: green (after fixing 2 own errors; one error in `🧳️retained.rs` came from a concurrent edit by another agent and cleared).
- `repo cargo ... test -p snapshot -p schema -p inferences ...` (also `-p schema` alone): NOT completed. Four attempts over ~5 h hit other agents' in-flight framework edits (`semio-os-store-codec-registry` imports, `semio-plugin-retained-command-operation` `provisional_witness`/missing struct fields), one transient "No space left on device", and finally a capacity-queue wait of over 5000 s. No error pointed at bitmap code. Logs: `🗑️generated/bitmap-solver-*.txt` (delete when done).

## Open issues
- Full test run pending: compile errors in explicit `BitmapSnapshot{..}` literals, exact printed form of the example DSL assets (hand-edited as `solver-heuristic=weighted-entropy solver-restart=never solver-max-attempts=1` after `seed=N`) and the host test with budget 0 on contradictory pins (asserts verdict or typed failure code, not a specific code) are unverified.
