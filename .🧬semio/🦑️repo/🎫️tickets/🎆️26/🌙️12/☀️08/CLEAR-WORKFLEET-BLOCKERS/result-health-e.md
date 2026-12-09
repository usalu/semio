# Result: health-e (compile-health `build:implementation-source` / "Cargo runs only through the native repo binary")

## Status
Diagnosed, NOT fixed and NOT verified end to end. No source file changed by this lane. The blocker is the missing native repo build/install (mcp-a lane), not a defect in the schedule job.

## What fails
`repo fleet status --section=health`: 0 of 822 jobs done; row `(cargo) [tests]: ... build:implementation-source ... Cargo runs only through the native repo binary repository:command failed with exit code 1`.
The text before the sentence is only the last progress line of the job's stderr (`[script] {"owner":"repository:build","command":"build:implementation-source","stage":"running"}`); `build:implementation-source` is NOT the failing step. It is just the last stage printed before the refusal.

## Where the job runs `repo cargo`
- `🏗️build/🏥️compile-health/🏃️round/🟦️.ts:104`: `brokenRunCheckV1(input, SEMIO_REPO_BINARY ?? "repo")` with argv from `healthArgumentsV1` -> `rustArgumentsV1` = `cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json [--manifest-path <ws>] --jobs N -p <crate>...` (prefix in `🦀️rust-change/🔣️.json` `gate.prefix`). It runs inside the `compile-health` source-snapshot lane (`SEMIO_SOURCE_SNAPSHOT=<digest>`).
- The faulty text is the refusal `command.cargo-native-only`, thrown at `🏗️build/⌨️command/⚙️runtime/🟦️.ts:53` when the TypeScript executor (bun door -> loader -> sealed implementation image) receives `cargo`. A call reaches it only when the native Rust ingress (`🏗️build/⌨️command/🦀️cargo/🦀️.rs` `try_run`, gated by `🛂️admission/🦀️.rs` `read_native`) did not take the call first.

## Root cause
The installed native `repo` (`~/.local/bin/repo`, 18 MB, built 2026-12-06 12:28, `~/.local/share/semio/repo/installed.json`) does not contain the native Cargo ingress: `strings` finds none of `Repository Cargo ingress unavailable`, `Repository Cargo cannot start natively`, `cargo.ingress.checked`, `SEMIO_NATIVE_CARGO_CONTRACT_SHA256`. Every `repo cargo ...` (health job, my manual repro) therefore falls through to the TS executor, waits for machine capacity and cargo custody, and ends in the `cargo-native-only` refusal. The reinstall source `.🧬semio/🦑️repo/⚡️cache/🗃️bin/prototype/repo/repo` is empty (directory wiped 12-08 05:30), so nothing can install a new native binary until `repo run repo-mcp:build` (control-plane compile) succeeds. That is the same chain that keeps ten workers at stage `repo-mcp` and m06 at `native` (m06 `ready-log-native-failed.txt`: `build:neutral-child failed`, previously `Native Cargo owner preparation failed ... Cargo workspace member has a missing or duplicate name: .../📦️packages/🦀️rust/Cargo.toml` for `semio-framework-repo-cargo-request`; today that name occurs exactly once on disk, so that fault is the member-b lane / a transient snapshot state).

So the health failure is downstream of the control-plane build (mcp-a: `current_assembly.rs`) plus `repo run repo-mcp:install`; there is no second, independent defect in the schedule job. `repo fleet schedule --plan --family=tests` itself works (plan printed, owners spread over g1-m01/02/07/10/14/16/18; the source snapshot step took 759 s under load).

## What to do (needs the coordinator)
1. mcp-a: get `repo run repo-mcp:build` green (a build by pid 25940 and an install by pid 15711 were running at 11:40).
2. Run `repo run repo-mcp:install` so `~/.local/bin/repo` embeds the cargo ingress; workers get it via their `repo-mcp` stage. After that `SEMIO_REPO_BINARY ?? "repo"` in the health round resolves to a binary that handles `cargo` natively, and the `(cargo) [tests]` row clears on the next round.
3. Source fixes that are not promoted (255 live changes, runs use sealed snapshot 7b23ed4a08d9 from 03:49) reach no fleet command until a landing or `SEMIO_REPO_SEAL=promote`.

## Verification attempted
- `repo cargo --store=shared --configuration=prototype -- check --tests -p semio-os-inference --jobs 2` (run 20261208T101305843Z-9290-9dnvf1): after more than 30 min it was still queued in the TS executor with empty output (exclusive `cargo-lock` held by another lane, machine memory below the floor); no result. Not a pass.
- `repo fleet schedule --plan --family=tests`: succeeded (exit 0).
- `~/.local/bin/repo cargo --help` is answered by the door catalogue (TS), which does not prove native ingress.

## Files changed
None.

## Addendum: the manual repro finished (after 1228 s)
`repo cargo --store=shared --configuration=prototype -- check --tests -p semio-os-inference --jobs 2` ended with `Internal error: [implementation] The pinned partition of this command holds no kernel for ⌨️command/🦀️cargo/🟦️.ts ... (reference 53c0170c)`. It also logged `snapshot-base-lock-busy` (ran on the live tree) and waited 573+ s at `door.capacity`. `⌨️command/🦀️cargo/` has no `🟦️.ts` at all (only `🦀️.rs` and subdirectories), so the TypeScript route has no cargo kernel by design: `cargo` is native-only. This confirms the diagnosis: the installed binary lacks the native ingress, so the call lands in the TS route and fails. It still compiled nothing, so the single-job check is not a pass.
