# `repo` binary (`semio-framework-repo-cli`): compile and pending tests, 2026-12-22

## State

- 04:40: compiled (file set kept in `🗑️generated/compiling-0440/`).
- 04:41–04:59: g1-m01's waves replaced or changed files here. Merged with g1-m01's design as base.
- 05:01:59: compiles again, 0 errors. 05:05: all test targets of the 15 pending crates compile.

## How to build here

- `~/.cargo/registry/{cache,src}` was emptied around 04:50 (cause unknown). Offline builds need `CARGO_HOME=<repo>/.cache/b/r/m/cargo/home`.
- Scripts: `native-cli.sh`, `native-cli-run.sh`, `native-pending-run.sh`, `keep-merge.py` (`verify` compares the live files with `🗑️generated/merge-after/`).

## Merge decisions against g1-m01

- Capacity command: `Diagnostic = fn(&[u8]) -> io::Result<()>` (g1-m01) carried through the run, wait relay and status code; `try_run` and `tool_admission` keep g1-m01's signatures.
- Repo CLI: `run-record show` is g1-m01's `🧾️run-record`; `write_terminal_diagnostic` is a line helper over g1-m01's byte writer; `heal_installation` is gone, callers use `reinstall::heal`.
- Reinstall: public `heal`/`is_install` as g1-m01; restored behaviour kept (lazy cancellation observer, plan-only install, refused snapshots, detached root check).
- Run record: g1-m01's `read`/`outcome`/`run_of_process` plus this machine's receipt, owner, launch and active modules, which the daemon supervisor and `test rust` use.
- Daemon fleet: latest-only unsent frame carried into g1-m01's version.
- Terminal fleet: g1-m01's public `PendingWorkerSelection`/`PendingWorkerDecision`, with the waiting, cancel, notice and status behaviour this machine's panes call.
- `task_plan_reply.rs`: the HEAD version, which g1-m01's `current_plan.rs` calls.
- Launcher workspaces: g1-m01's `exact_file`. This machine's chunked variant and `exact-source.json` test are dropped.
- Binary entrypoint: g1-m01's early task plan over this machine's `NativeBuildRoute`; `allows_early_task_plan` removed.

## Later fixes (05:07–05:40)

- `🏃️execution/🧬️schema/🌐️remote-execution.json`: duplicate `demandWindowSeconds`/`demandMaximumEntries` removed.
- `🌡️host-capacity/🧬️schema/🗜️runtime/🔣️.json`: missing `GrantLadder` added (ladder sidecars were accepted unvalidated). Open: add `GrantLadder` to `CAPACITY_RUNTIME_ROOTS_V1` in `🗜️runtime/🟦️.ts`.
- `🏃️process/🧬️record-schema/🦀️.rs`: missing broker id pattern (every unit-wait publication was rejected).
- `🔁️reinstall/🦀️.rs`: the comparable prior record is checked before the source snapshot is read.
- `🗂️queries/🧬️schema/current-plan.json`: set to the HEAD version, which `current_plan.rs` needs. Open: the replaced copy (`🗑️generated/merge-before/*current-plan.json`) had extra definitions (`BeforeMesh`, `BorrowedCase`, `BorrowedScope`, `Deadline`, `IngressCase`, `ReadCase`); the right end state is probably the union.
- `📜️run-record`: `Cargo.toml` dependency and gate `Cargo.toml` test targets put back; duplicate test module removed; reap fixture directories made unique (not yet run).
- Test-only fixes: fleet reader import, tool environment closure lifetime, reinstall `guard` import, custody serving receipts.

## Test results (25 crates; last runs 05:21–05:45, last re-checks from the built binaries 05:46–05:49)

Pass: repo-limits-command, repo-remote-execution-status, repo-limits-inventory, capacity-ledger, capacity-sampling, repo-fleet-status (and reader, contract), repo-cache-custody, repo-cache-status, process-lease-status, repo-scheduler-tests, repo-capacity-command, repo-claim-command, filesystem-file-claims, repo-dashboard-daemon, repo-dashboard-terminal-core, agent-sessions.

| Crate | Failure | Judgement |
| --- | --- | --- |
| capacity-run-admission | `an_override_is_recorded…`, `real_host_decision…`, `real_policy_run…` (Deadline), `stress::many_concurrent_processes…` ("a live row was reclaimed") | Unresolved. 4 fail at load 9, 2 in an earlier run. Host load is the likely cause for the deadline ones; the reclaim of a live row could be a real gate defect under load |
| repo-cas-status | `shared_status_cases` effective cap | Stale or host-dependent expectation (uncommitted WIP fixture) |
| repo-doctor | oracle 74 vs 73 rows | Stale `📄️oracle.json` (TS regenerates) |
| repo-mcp | `build_report_schema…` | Resource `repo://build-report-schema` not found in any revision checked: missing feature, older than today |
| repo-mcp | `deadline_cancels_running_child` | Passes run directly: environment of the background test run (signal disposition assumed) |
| repo-cli-build-request | `cancelling_live_install…` | Passes run directly, as above |
| repo-cli-build-request | `the_route_follows_the_shared_vectors` ("off" vs "Off") | Stale test: its match lacks `Route::Off => "off"` |
| repo-run-record | reap tests, `File exists` | Flaky test (same directory name); fixed, not yet run |
| repo-cli | `every_verb_accepts…`, `native_entrypoint_matches…` | Stale fixtures: verb `run-record` missing |
| repo-cli | `workspace_commands_match…` | Stale fixture: `dev` help text differs (`dev mcp build os`) |
| repo-cli | `workspace_help_is_answered…` | Stale fixture: command `clean` is not in the registry |
| repo-cli | `only_the_owning_cargo…`, `capacity_probe_reads…` | Environment: empty stray directory `🧰️framework/🧰️framework` (since 12-18) makes the tests take `🧰️framework` as the root |
| repo-cli (raw-verb-help) | `root_hygiene_accepts_language…` | Real, minor: `repo verify root-hygiene --help` prints the `verify` page |
| repo-cli | `admitted_tool_returns_while_detached…` | Hung over 12 min in the background run (I stopped my process); passes run directly |

## Open

- Replica wave at 05:45:02–05:45:13 (origin g1-server): 37 files replaced, `Cargo.lock` again without the console crates. Not restored (edit freeze for the install).
- `capacity-custody-reasons.patch`: not applied (after the install).
- The many 14:06 wave entries outside the Rust compile and test path are not restored.
- Not examined: os renderer shell `Cargo.toml`s replaced at 04:29. Untested: Windows run lookup.

## Merge candidates for the 05:45 wave (not applied)

`🗑️generated/merge-candidates/0545/`: `out/NN-*` is the candidate, `index.json` maps it to its path with the sha256 prefix of the live file it was built from, and lists two files to delete. Parse-checked only (Rust, TypeScript, JSON); not compiled or tested.

- Replica: g1-server's version is the base. Carried over: `automatic_order`/`rebaseline_discard_verdict` with TypeScript twins, schema and vectors; the seal lookup by code digest (initial check moved after `fleet.code()`); the "unsealed is not receive-only" test; the unpublished-edits scenario test; `engine-follow/sets` follows the new `holds_published_bytes` signature. Seal question module, its schema, texts and tests dropped.
- Blob case: covered by g1-server's `content_standing`/`kept_clash_verdict` rule (a blob alone does not make a differing file replaceable).
- Expected test conflict: `🛡️unpublished-edits.json` cases "an older published version is replaced" and probably "a guard order replaces an older published version" expect `theirs`, while g1-server's rule keeps a revert written after the apply.
- Sealed named-exports test: g1-server's version only; this machine's import-capture cases have no implementation in the live promotion script.

## Replica failures after the merge (fixed, 07:10–07:25)

- Unpublished edits: a file set back to an older version stays (vector changed); a vector for an untouched file that is behind was added.
- Far-behind register: an automatic order publishes never-published files again. It no longer does so for a path the fleet deleted or whose lineage is known without a head (`edited_after_marker`, `keepsUnpublishedV1`, `Lineage::knows_path` in the journal).
- Membership reconcile: Rust, TypeScript and the Python oracle skip multiline strings. The function has no production caller.
- Ensure vectors carry `ruleGateVersion`; the fixture schema lists the fields the vectors already had.
- `⚙️engine/🧬️lineage/🦀️.rs` is an unused duplicate of `📒️journal/🧬️lineage/🦀️.rs`.
- Passing: replica-apply 26, replica-engine (244 scenarios, 11 ignored), replica-daemon 67, mesh-ensure 8, replica-journal 26.
