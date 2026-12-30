# Merge of the files edited on both sides of the replica overwrite

Base of a three-way merge: the committed `d9a463a0f42`. "Kept copy" means `.cache/f/lost/<id>/<name>`. Previous live versions: `🗑️generated/merge-before/`; results: `🗑️generated/merge-after/`; unapplied diff3 outputs: `🗑️generated/merge-candidates/`. No Rust was compiled.

Paths: `H` = `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity`, `R` = `…/🏗️build/📜️run-record`, `D` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard`, `L` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build`.

## Merged

| File | Kept copy | Had (lost side) | Had (live side) | Done |
|---|---|---|---|---|
| `H/🎫️gate/🚪️selection/🦀️.rs` | first list | waiter heartbeat, writer observation, `Wait::Ledger*` | `SwapBaseline` | both |
| `H/📡️sampling/🦀️.rs` | first list | `kernel_page_bytes`, `paged_swap_bytes`, traffic rate | `SwapBaseline` | both; `into_record` replaced by `swap_baseline()` |
| `H/…/🧪️tests/📡️sampling/🦀️.rs` | first list | | | adapted, rate fixture test added |
| `🦑️repo/…/🚀️exec/🦀️.rs` | first list | `try_attempt_exec`, `heal_installation` | `capture::supports` removed | both |
| `H/🛡️warden/🤝️handover/🧪️tests/armed.test.ts` | first list | | | clean merge |
| `H/🛡️warden/🔁️loop/🟦️.ts` | 1797794715598 | loop work | nothing beyond base | kept copy |
| `H/🛡️warden/🤝️handover/🧬️schema/🔣️.json` | 1797870437583 | `SuccessorDiagnostic` | `maxLength` 256, no `maximum` | added to live |
| `R/🦀️.rs` | 1797907592215 | active, failure scan, receipt, owner, launch, `start_attempt` | `read_record`, `run_of_process(_in)`, process-lookup tests | both |
| `D/🌀️daemon/✉️ipc/🦀️.rs` | 1797907606099 | protocol 7 | `run_id` | kept copy (holds both) |
| `D/🌀️daemon/🧠️supervisor/🦀️.rs` | 1797908137961 | | `run_id: None` | kept copy |
| `D/🖥️terminal/🌐️labels/🦀️.rs` | 1797907606552 | labels the fixtures use | same 9 keys, other wording | kept copy; the other wording is dropped |
| `D/🖥️terminal/🪟️windows/🦀️.rs` | 1797907612371 | `run_lookups` | `RunLookup` window, `incarnation`, `agent_jobs_age_check` | **my first write was wrong**: the kept copy is older and lacks the `RunLookup` window that panes and controls use. Another writer replaced it at 04:22 with the pre-merge live plus `run_lookups`; left as it is |
| `D/🌀️daemon/📦️packages/🦀️rust/Cargo.toml` | | run-record dependency | | line added |
| `H/🦀️cargo-grant/🦀️.rs` | a05 | split into `📈️peaks`, `🧬️schema` (files exist) | nothing beyond base | kept copy |
| `L/🚧️limits/⌨️command/📦️packages/🦀️rust/Cargo.toml` | 1797902820526 | `semio-framework-schema-validator` (needed by `🎚️policy`) | | line added |
| `L/🌡️host-capacity/🧹️disk-watermark/🟦️.ts` | a17 | needed by the controller | nothing beyond base | kept copy |
| `L/🦀️test-rust/🧬️schema/🔣️.json` | a26 | needed by the policy | nothing beyond base | kept copy |

`D/🌀️daemon/📡️status/🦀️.rs` was already restored by another session and equals its kept copy.

## Not merged: needs a file outside my set

- `H/🎫️gate/🟦️.ts` (1797768158069, merges cleanly) imports `formatHostWardenUncoveredV1`, `hostWardenUncoveredPressureV1`, which live `🛡️warden/🟦️.ts` lacks. They are in 1797794715615 (lost 14:10); its three-way merge has 5 conflicts and live `hostWardenStateFreshV1` must stay. Restored `warden-admission.test.ts` fails on this.
- `L/🌐️remote-execution/🚀️offload/🚦️admission/🟦️.ts` (1797749539222, merges cleanly) imports `REMOTE_EXECUTION_FLEET_QUEUE_V1`, `…_ROSTER_V1`, which `🌐️remote-execution/🟦️.ts` lacks. They are in 1797784900644 (merges cleanly). Restored `🖥️server/🟦️.ts` already imports them, so the server does not load now.
- `L/…/🚀️offload/🚛️beyond-host/🟦️.ts` (1797749539222) and its test (1797751951635): need the `cause`/`signal` side of `🚀️offload/🟦️.ts` (1797856955035, 1 conflict with later final-cost edits). Live offload passes `budget`; restored unit-cache scripts pass `cause`.

## Not needed: live already holds it or is newer

identity schema, `📖️help/🦀️.rs`, `🚀️exec/capture.rs` (`exact_file` may now be unused), cache bootstrap native tools, bootstrap parsers schema, physical-charges test and charge-report JSON, help runtime JSON, script-runtime, and the other diverged rows with no user outside the file. `📡️status` of host capacity (ledger document, stale waiter polls) is optional: no user outside it.

## The four "Not restored"

| File | Kept copy | Recommendation |
|---|---|---|
| `…/📡️stdio/🎟️capacity/serving.ts` | 1797840651250 | keep live (newer: `standby`, preparation capacity); only look at the lost `live > 1` idle guard |
| its `serving.test.ts` | 1797840196849 | keep live (9/0) |
| `D/🖥️terminal/📡️sessions/🦀️.rs` | 1797840677561 | keep live (adds `run_id` carry-over, `selected_run_id`) |
| `…/📦️dependencies/🏗️native/🟦️.ts` | 1797858382646 | restore: its `nativePythonDependencyProjectV1` is imported by `🐍️routing.test.ts` and live lacks it |

## Files that no longer existed

Handled by the coordinator (`overwrite-restoration.md`). No reason found against restoring those that code names.

## A further overwrite wave, 21 December 14:06–14:18, not covered by the audit

79 files have a kept copy that differs while live equals the committed version. Not all are losses. Among them: `🛡️warden/🟦️.ts`, `🌐️remote-execution/🟦️.ts`, `⌨️cli/🧭️repo-cli/🦀️.rs` (1797840683399, the only definition of `heal_installation`, which live code calls), `🤝️shared-worktree/🔁️replica` files, several `Cargo.toml` (terminal core lacks dev-dependency `serde_json`, 1797819535348; gate lacks the ledger `[[test]]` entries, 1797822512135).

## Names used and not defined

- `heal_installation` (compile error).
- The opposite, defined twice: `Dashboard::poll_run_lookups` in `D/🖥️terminal/🗂️plane/🦀️.rs` (03:43) and `📡️sessions/🔎️run-lookups/🦀️.rs` (04:05); compile error.
- `jumps`, `payloadsV1` (replica), `contentRunsV1` (blind journal): tests and `🔁️replica/🟦️.ts` import them; in no kept copy found.
- `hostsSummaryV1` and two siblings (fleet-status hosts test), `sourceClosureLoaderV1` (defined in `🍞️bun/🟦️.ts` but not exported), and test-only imports in hold-and-wait, decision, sampling, disk-watermark, cache-gc, CAS partition: in no kept copy.
- `R/🧪️tests/🔎️process-lookup/🦀️.rs` is declared and absent.

## Generated runtime copies

Host-capacity runtime schema matches its source. Fleet-status runtime has keys (`schema`, `standing`, `metrics`, `cas`) that its `🧬️schema/🔣️.json` lacks at the same place; not traced to its generator. The help runtime catalogue differed from `🔣️catalog.json` when tested; the catalogue changed at 04:18 and the two matched afterwards.
