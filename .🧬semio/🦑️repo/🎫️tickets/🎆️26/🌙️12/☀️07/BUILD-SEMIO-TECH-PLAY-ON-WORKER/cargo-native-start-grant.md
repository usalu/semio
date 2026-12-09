# Native Cargo start refused under Nx tasks (typegen, generate)

## Cause

Not a root mismatch. The refusal is the installed native `repo` (`~/.local/bin/repo`, built 07:41) refusing an inherited capacity grant, not a snapshot/live lookup mix-up.

1. The Nx task child does receive `SEMIO_HOST_CAPACITY_GRANT` (inherited from the TS-held `repo run` grant).
2. That grant row is written by the TS gate and has no `revision` field (checked: `~/Library/Caches/semio/host-capacity/grants/*.json`, `operation: run` and `graph-plan`, format 6, no `revision`).
3. `tool_admission` (`host-capacity/⌨️command/🏃️run/🦀️.rs`) in the installed binary only accepted a revision-fenced (`versioned_grant`) parent; an unversioned parent returned `None`.
4. `None` from `tools::try_light_exec` is turned by the Cargo route (`⌨️command/🦀️cargo/🦀️.rs`, `unadmitted()`) into the catch-all text "no machine capacity grant or registered Cargo tool is available". The text printed in the build log is that old catch-all: the installed binary has 2 copies of it, no `native-carried` mark, and none of the new refusal reason keys (`inheritWithoutGrant`, `ledgerBusy`).
5. The same path serves all three tasks (`repo cargo test`, `cargo:command`, `native owner-command` through `cargo/📜️script.ts`), which is why they failed identically.

## Ruled out (snapshot lane)

- Grant ledger: lives in the user cache (`host_capacity::directory`), keyed by grant id; no checkout root is compared (`parent_grant_held`, `read_grant`).
- Registered Cargo: `repo tools verify` lists `cargo-nextest`, cargo and rustup tools `ok`; in the snapshot `.cache/b/t/m` and `.cache/b/r/m` are links to the live store, so `trusted_registry`, `native_registry`, `tool_resolver` and `cargo_home(root)` resolve identically for the snapshot root and the live root.
- `policy_holds(root)`: the policy (`📚️library/🏗️build/🔣️policy.json`) and host-capacity schema in the snapshot are byte-identical to live (sha1 equal) and the schema embedded in the binary equals the checked-out one (all 8 embedded copies parse equal).
- Run from the snapshot dir with the inherited unversioned grant, `repo tools exec cargo -- --version` runs (through the sealed implementation fallback, which prints `[implementation] ... running the sealed snapshot`), i.e. the grant and tool are valid under both roots; only the native fast path refuses.

## Fix (already in the working tree, from the native-cargo-refusals work; not installed)

- `host-capacity/⌨️command/🏃️run/🦀️.rs`: `ToolAdmission.carried`; `parent_of` reads the parent in every phase, waits for the writer lock and retries a `WouldBlock`; an unversioned live parent is carried by its holder plan (`carried_budget`, `run_carried`, `carried_status`) instead of refused; every refusal records a bilingual reason (`📖️texts/refusals.json`, `take_refusal`).
- `🎫️gate/📋️rows/🦀️.rs`: `LedgerTransaction::unversioned_grant`.
- `⌨️command/🦀️cargo/🦀️.rs`, `🎚️test/🦀️.rs`: print `Repository Cargo cannot start natively: <reason>`; the old catch-all stays only for refusals before any capacity decision.
- I changed no source file in this ticket: the code is complete for this failure and only needs the native `repo` rebuilt and installed (`repo run repo-mcp:install`). A sealed implementation promote does not replace the native binary.

## Tests

- `carried_budget_follows_the_holder_plan_of_the_same_grant`, `carried_status_maps_every_settlement`, `every_refusal_reason_has_an_english_and_a_german_text` in `🏃️run/🦀️.rs` (vectors `🏃️run/🧪️tests/carried-budget.json`), and gate test `an_upgraded_grant_without_a_revision_is_carried_with_its_sidecars`.
- `repo test-rust semio_framework_repo_cli::repo_cli::capacity_observation::scheduled_run::{carried_status_maps_every_settlement,carried_budget_follows_the_holder_plan_of_the_same_grant,every_refusal_reason_has_an_english_and_a_german_text}`: 3 passed, 0 failed (the module path needs the `repo_cli::` segment; without it the filter matches nothing). The cold test build of `semio-framework-repo-cli` takes over 10 minutes on this host, so earlier attempts under a `timeout` were cancelled.
- Not run: the gate test `an_upgraded_grant_without_a_revision_is_carried_with_its_sidecars` and `semio-framework-capacity-ledger` tests (separate crates, not compiled here).
- The refusal itself was not reproduced end to end: confirming needs the reinstalled native `repo` and a `repo run` of one Cargo-backed task (`repo run @semio-tech/ui-contract-rs:generate --exclude-dependencies`).

## Promotion

`SEMIO_REPO_SEAL=promote repo test-file --dry-run 🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🧪️tests/🧾️grant-record/🟦️.ts` promoted sealed snapshot `707b2377e9e8`; the dry run passed.
