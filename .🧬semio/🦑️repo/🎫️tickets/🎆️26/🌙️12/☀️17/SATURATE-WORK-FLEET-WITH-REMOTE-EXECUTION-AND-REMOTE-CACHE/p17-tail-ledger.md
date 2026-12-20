# p-17 error, failure tail and ledger boundary error (2026-12-19)

## 1. p-17 / p-22 "real rustc errors"
Not source errors: E0433 `cannot find module or crate semio_framework_job_context_ledger`, a new path crate missing from the pass workspaces' `Cargo.lock` (refreshed by the remote-cargo agent with `play-refresh-locks.sh`). No source patch made. My local `repo cargo ... check --target wasm32-wasip2 --configuration=release` of `semio-os-history-schema` (p-17) and `semio-plugin-actor-input-wire` (p-22) were started; the coordinator's capacity ledger refused many cold units as `admission-tempfail` (memory), so no verdict was reached locally in the time spent (p-22 had compiled 145 units without an error; p-17 8). Re-verify on a worker after the lock refresh.

## 2. `remoteFailureTailV1` (policy `🛰️remote-operation/📐️policy/🟦️.ts`)
- Drops `process didn't exit successfully: ...` command lines and the `Caused by:` line above them (plus the old footer/notice noise).
- When `error:`/`error[E....]:` blocks (each up to its blank line, with `-->` lines) other than the closing summaries (`could not compile`, `aborting due to`) exist, the tail is those blocks, then the summaries, bounded to the FIRST `characters` (first error is the cause). Otherwise the remaining lines, last `characters`.
- Tests: `🧪️tests/failure-tail.json` (7 vectors), `failure-tail.test.ts`, independent Python oracle `failure-tail.py` (multi-line regex). `bun test failure-tail.test.ts`: 2 pass.

## 3. `Owned single-link file on the selected volume required` (capacity ledger)
Root cause: the ledger rows are published by `rename` (replace). A reader that opened the old inode before the rename sees it with 0 links, and `observe_owned_file_bytes` refused it as `Boundary`; only `Busy/Conflict/absent path` were mapped to `WouldBlock`. So a row replaced under a waiter (other agent's heartbeat, revise) killed the whole tool call (g1-m10 p-20, coordinator). No hard links or other volume involved (`device: None`; clone/cache restore not involved).
Fix (`🎫️gate/📋️rows/🦀️.rs`): one `observe_row` for `read_stamped_row` and `read_text`; a `Boundary` refusal is contention (`WouldBlock`, the existing ledger wait) when the pathname now names a non-directory with at most one link (zero = replaced again meanwhile). A stable hard link (2 links), symlink, directory stay hard refusals.
Test: `a_row_replaced_under_its_reader_is_contention_and_a_stable_hard_link_stays_refused` (writer thread renames the row 20k reads; failed before the fix with exactly this Boundary error, passes after; hard link still refused). `repo cargo test -p semio-framework-capacity-ledger --lib`: 50 passed.

## Rollout
`repo doctor --only=tools` promoted (one foreign file `💾️storage/🟦️.ts`, duplicate export `relieveUnitCacheHeadroomV1`, held back at its proven bytes - another agent's). `repo run repo-mcp:install` finished (exit 0, waited on another install); workers need `repo fleet collect --what=implementation` and the new native binary for both fixes.
