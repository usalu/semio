# Mounted owner "explicit mounted output authority" panics

Verdict: pre-existing, not caused by today's framework edits (`turn_release_share`, `TurnFloor`/`reserve_turn_floor`, `limits_releasable_within`).

Cause: the crate's native tests deliberately take their output location from the caller and refuse a default:
`SEMIO_MOUNTED_OWNER_RESULTS` (3 tests: lines 88, 248, 329 of `tests/🦀️.rs`; the 329 one has the quoted message),
`SEMIO_MOUNTED_OWNER_NESTED_RESULTS` (line 159), `SEMIO_MOUNTED_OWNER_CONTEXT_RESULTS` (line 221).
Plain `cargo test -p semio-plugin-mounted-owner` therefore panics on missing env, independent of any framework code.
The package script `runTestScript` supplies/validates these, but it only validated two of the three vars (CONTEXT was unchecked), so a missing CONTEXT var surfaced as a late panic.

Evidence (`zsh root-cargo.sh test -p semio-plugin-mounted-owner`, MIN_DISK_GIB=12; framework-cargo.sh does not resolve the crate, it is in the root workspace):
- Only RESULTS set: `test result: FAILED. 20 passed; 2 failed` (NESTED and CONTEXT tests: "explicit nested mounted result path", "explicit original context result path").
- All three set to bounded repo-owned paths: `test result: ok. 22 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out` (exit 0), including the alias, actor, nested and context tests. So today's edits compile and pass.

Fix: `tests/🔬️rust-package-commands/🟦️.ts` now validates `SEMIO_MOUNTED_OWNER_CONTEXT_RESULTS` together with the other two (explicit bounded repository-owned path), so the harness fails early with a clear message. No framework/wasm files touched; no pane build impact (a `semio-hub-stdio-component` build was running; not touched).
Run natively with:
`SEMIO_MOUNTED_OWNER_RESULTS=<repo path>/results.json SEMIO_MOUNTED_OWNER_NESTED_RESULTS=<..>/nested.json SEMIO_MOUNTED_OWNER_CONTEXT_RESULTS=<..>/context.json zsh root-cargo.sh test -p semio-plugin-mounted-owner`
