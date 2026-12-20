# Job Context Ledger Split Repair

## State found
- By 21:01 a peer had already written `📬️outcome/⏸️continuation/🎟️source/🎟️origin/🦀️.rs` (the `origin` module the ledger mounts), so no move was needed.
- `semio-framework-job-context-step` already depends on the ledger via `workspace = true`.
- `semio-framework-job-context` depended on the ledger twice (workspace and path), a duplicate key.
- The workspace root `🧰️framework/Cargo.toml` had the ledger as a member but no `[workspace.dependencies]` entry.

## Changes
- `🧰️framework/Cargo.toml`: added `[workspace.dependencies.semio-framework-job-context-ledger]`.
- `⏱️context/📦️packages/🦀️rust/Cargo.toml`: removed the duplicate path dependency.
- Dependency direction: ledger -> return-budget and other leaf crates; step -> ledger; context -> step and ledger. No cycle.

## Verification
- The cargo check was queued in `repo capacity run` for over 20 minutes and never admitted (other agents held the free memory). No compiler result was obtained.
- Logs: `/Volumes/SemioProcCS/logs/ledger-describe.log`; runner script `/Volumes/SemioProcCS/logs/ledger-run.sh` (uses `--memory=2048`).
