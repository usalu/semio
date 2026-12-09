# Repo self-heal

## What was already there (found, not written by this change)

- `🛂️admission/🔁️reinstall/🦀️.rs` and its schema `🧬️schema/🔁️reinstall.json`: a stale Cargo contract runs `repo run repo-mcp:install` once (machine-wide single flight through the scheduler lease, progress every 10 s, Ctrl-C cancels), then re-executes the original command with `SEMIO_REPO_SELF_REINSTALL_ATTEMPTED=1`. A failed install prints the failure and its last 200 lines and exits 1. Opt-out: `SEMIO_REPO_SELF_REINSTALL=off`. Wired in `🦀️cargo/🦀️.rs` for the Cargo contract (`contract_refusal`).
- `🚪️dispatch/🦀️.rs` `forget(...)`: an install whose `dispatch-native.json`, `dispatch-pending.json` or `current.json` names a collected generation drops that record and recreates the generation (test `an_install_recreates_generations_a_collection_removed`).
- Precise refusal reasons: every `deny(...)` in `prepare`/`tool_admission` records a bilingual reason (`refusals.json`); the innermost wins; `unadmitted()` prints it. Verified in this session: a failing workspace prepare printed "The workspace of the checkout could not be prepared ... Path ...; value: cargo", not the generic text.

## What this change adds

1. Capacity policy `x-contract` stale (the third trigger): `policy_admitted(root)` in `🌡️host-capacity/⌨️command/🏃️run/🦀️.rs` (records `contractChanged` when the policy does not fit this binary). `🦀️cargo/🦀️.rs` `try_run` checks it before any environment change; when not admitted it uses the same `reinstall::heal` door (single flight, progress, cancellation, bounded failure, one re-execution) and otherwise clears the record so the normal admission refuses with its precise reason. Rust test `an_unfit_policy_is_not_admitted_and_names_its_contract_reason`.
2. Generation retirement (none existed; the earlier deletion was manual):
   - `💻️client/🔌️mcp/📥️installation/🧬️generation/🧹️retirement/🦀️.rs`: `Store::retire(now, running, check)` under the installer lock, and an install step `after_install` that runs it after every successful install (best effort, never fails the install; an unknown process list retires nothing).
   - Kept: a generation named by `current.json`, `dispatch.json`, `dispatch-native.json` or `dispatch-pending.json` (reason `referenced:<key>`); one a live process runs from (`in-use`; Linux `/proc/*/exe`, macOS and BSD `ps -axo comm=`, Windows `Get-Process`); one younger than 600 s (`recent`, covers a process that read `current.json` just before an activation); one whose removal fails (`busy`). A record that cannot be read or names no valid digest retires nothing (fail closed).
   - Rules: `🧬️schema/🧹️retirement.json`. Neutral cases: `🧫️fixtures/🧹️retirement.json`.
   - Tests: Rust `retirement_matches_the_neutral_cases`, `an_unreadable_record_retires_nothing`, `a_digestless_record_retires_nothing`, `the_live_process_list_names_this_test_binary`; oracle `🧪️tests/🧹️retirement/🟦️.ts` replays the same cases in SQLite (bun, 2 pass).
3. Reasons on the cargo start path: verified, no change.

## Limits

- A generation named by the frozen dispatcher but missing on disk cannot be healed by the dispatcher itself (nothing is left to run); retirement now prevents it, and the next install recreates the generation.
- `repo cache gc` has no generation concern; retirement is an install step and a `Store` API, not a new CLI verb.
- A truly unreadable capacity policy also triggers one reinstall attempt; the re-execution then refuses with the precise reason.

## Verification status

- Bun oracle: 2 pass.
- Rust: `repo cargo --store=shared --configuration=prototype -- test -p semio-framework-repo-installation retirement` was refused by "workspace could not be prepared" (a peer is editing `🚀️launcher/📦️workspaces`), so the Rust tests had not run when this was written. `repo run repo-mcp:install` not run.
