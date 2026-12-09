# repo-cli crate split (crate-size gate)

Gate: `semio-framework-repo-cli` library unit had 18512 active source lines (limit 18500). Measured with the gate's own reader (`crate-size-gate-audit.mjs`, `readRustSourceClosureV1`): 18509 before.

## Result

| step | active lines of semio-framework-repo-cli |
| --- | --- |
| before | 18509 |
| after my extractions | 13473 |
| after another agent's concurrent `semio-framework-repo-capacity-command` split | 11626 |

No limit raised, no re-export shims: moved modules are imported directly; the facade `repo_cli` keeps only private `use ... as <module>` aliases, which the build-generated native handler table (`super::<module>::try_run`) and sibling modules resolve through (the same pattern as the existing `session_store`, `version`).

## New crates (workspace members + build-owners entries)

| crate | taxonomy location | lines moved |
| --- | --- | --- |
| semio-framework-repo-run-record | `🏃️process/🏗️build/📜️run-record/📦️packages/🦀️rust` | ~275 |
| semio-framework-repo-tool-process | `repo-cli/🧰️tools/🚀️exec/🧒️process/📦️packages/🦀️rust` | ~215 |
| semio-framework-repo-compiler-scheduler | `🏃️process/📦️artifacts/🏗️native-build/🎟️admission/📦️packages/🦀️embedded` (root `🧩️embedded.rs`, unix-only dependency of cli) | ~1000 |
| semio-framework-repo-typecheck-command | `🔬️typecheck/⌨️command/📦️packages/🦀️rust` | ~1130 |
| semio-framework-repo-scheduler-command | `🗓️scheduler/⌨️command/📦️packages/🦀️rust` | ~1460 |
| semio-framework-repo-claim-command | `🏷️claims/⌨️command/📦️packages/🦀️rust` | ~335 |
| semio-framework-repo-land-stage-command | `🚉️land/🗃️staging/⌨️command/📦️packages/🦀️rust` | ~285 |
| semio-framework-repo-land-status-command | `🚉️land/📋️status/⌨️command/📦️packages/🦀️rust` | ~65 |
| semio-framework-repo-rust-change-command | `🦀️rust-change/⌨️command/📦️packages/🦀️rust` | ~160 |

Moved helpers: `build_operation_index`, `build_value_option`, `native_registry`, `runtime_environment_supported` now live in the launcher-context crate (`🔖️version`), so every command crate imports them directly; the callers in cli, doctor, cache status, execution status, help, admission and tools were updated.

Scheduler: it embedded the 138 KB host-capacity schema; it now embeds the existing 15 KB runtime subset (`🗜️runtime`) and `supports` compares the authored `Protocol` definition (what it reads) instead of the whole file, which keeps the new crate under the byte limit (about 183 KB).

The scheduler test seam (`test_seam::scheduler`) moved with the scheduler as `semio_framework_repo_scheduler_command::seam`; the companion scheduler tests depend on that crate instead of the cli.

## Tooling (this folder)

`cli-split-mkcrate.py` (manifest generator + registration), `cli-split-move.py` (command-module mover), `cli-split-deps.py` (internal module dependency matrix).

## Verification

- `repo cargo -- check -p semio-framework-repo-cli --all-targets`: see final status below.
- Tests passed: run-record 6, compiler-scheduler 25, land-stage 2, rust-change 1, tool-process 1, typecheck-command 8, scheduler-tests 18 (needs `SEMIO_TEST_ARTIFACT_DIR`, which the repo test runner sets).

## Follow-up splits (same gate)

- `semio-framework-repo-cargo-unit-hashes` (263508 B > 262144) -> 182244 B: new crates `-policy` (schema + policy/say/size/area/store), `-kick`, `-relief`, `-headroom` under `unit-hashes/`; root keeps private aliases; the two cli callers use the policy crate directly.
- `semio-framework-repo-capacity-command` -> 199164 B: new `semio-framework-repo-disk-admission` (`host-capacity/💽️disk/📦️packages/🦀️rust`, with the disk-watermark schema).
- Gate reader over the whole cli closure (232 units): 0 over. Final cli count 11628 lines.
- Not verified: compile and tests of the unit-hashes and disk-admission splits; the last check died because the machine-wide repo install was SIGKILLed under memory pressure (not the gate).

## Follow-up 3: graph-generation-reader and the early warning

`semio-framework-repo-graph-generation-reader` went from 255988 to 185066 of 262144 bytes (71%), 27 to 20 of 32 files.

New crates, all beside their domain files, callers import them directly, no shims:

| Crate | Moved |
| --- | --- |
| `semio-framework-repo-suites-aggregate` | `⚡️caching/🗂️suites/🧮️aggregate` (was `#[path]` mounted by the reader, derived-config and generate); `js_space` is `pub` |
| `semio-framework-repo-graph-tree-epoch` | `📖️documents/🌳️tree-epoch` (was `tree_epoch.rs`) |
| `semio-framework-repo-graph-pinned-snapshot` | `📖️documents/📌️pinned-snapshot` (was `pinned_snapshot.rs`); its callers (`🗂️queries/pinned_inputs.rs`, cli script-runtime) import it, the graph facade no longer re-exports it |

The whole cli closure (235 units) reports 0 over.

Early warning, in the gate's owner `📥️source/🎟️admission/🟦️.ts`:
- `cargoSourceBoundaryPressureV1(limits, observed, ratio = 0.9)` names every count above 90% of its limit and not yet exhausted; `cargoSourceBoundaryWarningV1` renders the line.
- `admitOnceV1` calls the optional port `warn` for each such unit after the refusal checks; the actual port prints it to stderr, so every `repo cargo` admission reports crates over 90% before an install fails.
- Test in `🧪️tests/🟦️.ts` (boundary cases, custom ratio, message); `repo test-file` 12 pass.

## Gate sizes of every split crate (final)

Measured with the gate's own reader (`crate-size-gate-audit.mjs`, 237 units in the cli closure, 0 over). Limits: 32 files / 262144 bytes / 4000 lines for each crate except the cli (212 / 3145728 / 18500).

| Crate | Files | Bytes | Lines | Highest share |
| --- | --- | --- | --- | --- |
| semio-framework-repo-cli | 119/212 | 1486637/3145728 | 11787/18500 | 64% |
| semio-framework-repo-capacity-command | 17/32 | 195328 | 1564 | 75% |
| semio-framework-repo-graph-generation-reader | 20/32 | 185577 | 1702 | 71% |
| semio-framework-repo-scheduler-command | 14/32 | 183431 | 1466 | 70% |
| semio-framework-repo-cargo-unit-hashes | 13/32 | 182230 | 2601 | 69% |
| semio-framework-repo-typecheck-command | 14/32 | 96384 | 1132 | 44% |
| semio-framework-repo-sealed-status | 6/32 | 75967 | 458 | 29% |
| semio-framework-repo-disk-admission | 4/32 | 63486 | 387 | 24% |
| semio-framework-repo-cargo-unit-hashes-policy | 2/32 | 44700 | 43 | 17% |
| semio-framework-repo-suites-aggregate | 3/32 | 31708 | 252 | 12% |
| semio-framework-repo-graph-pinned-snapshot | 3/32 | 29574 | 193 | 11% |
| semio-framework-repo-claim-command | 3/32 | 32350 | 338 | 12% |
| semio-framework-repo-run-record | 3/32 | 32753 | 276 | 12% |
| semio-framework-repo-tool-process | 1/32 | 12775 | 248 | 6% |
| semio-framework-repo-land-status | 4/32 | 13669 | 134 | 13% |
| semio-framework-repo-graph-tree-epoch | 1/32 | 9753 | 104 | 4% |
| semio-framework-repo-cargo-unit-hashes-kick / -relief / -headroom | 1/32 each | 20755 / 6620 / 10730 | 292 / 88 / 141 | 8% |

No split crate is over 90%. Next split candidates of the closure, by highest share of any count:
- `semio-framework-repo-discovery`: 3580/4000 lines (89.5%), 227461 bytes, 21 files. Nearest to the 90% warning; split next.
- `semio-framework-repo-dashboard-terminal` (89%), `semio-framework-repo-cli-help-catalogue` (87%, 226810 bytes): watch.

## Follow-up 4: discovery, dashboard-terminal, cli-help-catalogue

| Crate | Before | After |
| --- | --- | --- |
| semio-framework-repo-discovery | 3580/4000 lines (89.5%), 227461 B | 2270 lines, 148825 B, 19 files (57% by lines) |
| semio-framework-repo-dashboard-terminal | 3547/4000 lines (88.7%) | 3417 lines, 217963 B (85%) |
| semio-framework-repo-cli-help-catalogue | 226810 B (87%) | unchanged, no clean seam |

New crates, beside their domain files, callers import them directly, no shims:
- `semio-framework-repo-js-regex` (`🔍️discovery/🔡️js-regex`, 748 lines): the leaf JavaScript regex engine. Callers in discovery, parser-projection (`🔡️json-text` and the others) and schema-scope-catalog now import it; their manifests gained the dependency.
- `semio-framework-repo-ecma-command-routes` (`🔍️discovery/🛣️ecma-command-routes`, 558 lines): the ECMAScript command-router reader; it carries the `ecma-syntax` dependency, which discovery no longer has.
- `semio-framework-repo-dashboard-terminal-keys` (`🖥️terminal/⌨️keys`, 141 lines): the action table, `Flow`, `fit_hints`, `spec_of`, `event_of`, `input_of`. The terminal's `testing` re-export lost these names; the laws crate imports them from the keys crate.
- The derived-config and generate crates import the earlier `suites-aggregate` crate directly.

Why the terminal stops at 85%: `windows`, `panes`, `sessions`, `controls`, `plane`, `fleet` and `sources` are one strongly connected cluster (every module is an `impl Dashboard` block over the struct in `windows`, and inherent impls cannot live in another crate). Only the pure parts were extractable. Further room needs the `Dashboard` state split from its behaviours behind traits, an architectural change rather than a seam. `semio-framework-repo-dashboard-terminal` is now the next candidate by share (85% of lines).

`cli-help-catalogue` is one 210058-byte embedded runtime JSON (`⚙️operations/🗜️runtime`) plus 10 KB of code. Moving the JSON to a crate only relocates the 80%; the real fix is a smaller runtime subset of the operations schema, which is another owner's schema.

Verification: `check --all-targets` exit 0 over js-regex, ecma-command-routes, discovery, terminal-keys, dashboard-terminal, terminal-laws, schema-json-text, schema-parsers, schema-scope-catalog and the cli. Tests: discovery 137, terminal-laws 13 and 7, schema crates passed. The js-regex and ecma-command-routes tests initially failed on fixture paths that were one level off after the move; both are fixed and the target files exist, but I could not rerun them because an install is now failing (below).

Install blocker not caused by these splits: `semio-framework-repo-cli-replica-verbs` is now 273835 of 262144 bytes (25 of 32 files); the replica agent is adding to it. The self-contained `🧲️adopt` subtree (`adopt`, `steps`, about 48 KB) plus two embedded replica texts could move to its own crate; `adopt/commands` depends on the verbs root (`crate::{both, locate, ..}`) and stays. I left it alone because it is being edited concurrently.
