ready to land: /Users/ueli/semio-wave-sp/1203/A1R/stage

# A1R: Rust twins of the capacity backfill (depends on A1, RM1)

Stage: 19 files (4 new), stage.json bases recorded, no symlinks.
- Backfill twin: `host-capacity/🔭️backfill/🦀️.rs` (earliest admission, run-ahead decision with the starvation guard, queue/forecast/yield wording en+de, yield marker request/take), reading the same schema as TS.
- Decision: `decision/🎫️queue/🦀️.rs`, `🤲️lend/🦀️.rs`, `🦀️.rs` thread a side-channel `Notes{line,backfill}`; run-ahead is consulted at both queue-order refusals; verdicts never depend on notes.
- Gate status snapshot gains `queue`; CLI gains `repo capacity yield <id>` and queue/forecast lines in `capacity status`; status schema gains `queue`.
- MCP: `capacity_yield` tool in build-surface assets and fixture (+2 vector cases).
- One fixture, both languages: Python oracle `--vectors` generates 131 earliest, 211 decide, 118 describe, 4 whole-queue cases.

Evidence
- Standalone harness crate (nightly-2026-07-20): 7/7 Rust tests pass.
- TS backfill tests in overlay: 14/14.
- TS/Rust parity test `decision/🧪️tests/🟦️.ts` with the harness binary as external evaluator: 1 test, 1180 expects, incl. 5 new backfill scenarios.

Caveats (unproven)
- `repo cargo check -p semio-framework-repo-cli-verbs` (gate status, command, status lines) did not get admitted: capacity queue starved by host load (swap, ~100 load). Those Rust files are not compile-proven.
- MCP build_surface cargo test and `repo typecheck` of the TS tests did not finish; the native yield CLI test is env-gated and not run.
- Rust `describe_wait`, `describe_upgrade`, `take_yield` have no Rust caller (the wait loop is TS-only); they are covered by vectors only.
- Expect stale-file conflicts if A1/RM1 land changes to the same bases first.
