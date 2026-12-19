# Workspace stage failures: lost evidence and causes

## Why the causes were lost
`ready-timings.json` of g1-m15 shows every recent workspace row with `attempts: null` and `endEvidence: exit-receipt`. That is the timing row of the "physical stage differs from the planned row" branch of `runReadyV1` (`🚦️ready/🟦️.ts`): a stage adopted from a former supervisor (or switched by `onStage`) ended, the supervisor wrote a timing row and did `continue`. No `-failed` mirror, no closing reason line, no `state.failure`, so no `lastFailure`, no back-off (the stage reran at once). Failures of stages the supervisor started itself did go through the full path.

Two more silent paths: the green-signer wait and the one-time out-of-space sweep mirrored nothing.

## Fix
- `🚦️ready/🟦️.ts`: a foreign stage that ended not-ok now continues into the normal failure path with `row` set to the ended stage (single timing row, `-failed` mirror, closing reason line, `state.failure`/`lastFailure`, blocker report, back-off). Signer-wait and space-sweep paths mirror `-failed` with the reason line.
- Test: `🚦️ready/🧪️tests/🧷️failure-log/🟦️.ts` (exit 1 and SIGTERM variants).

## Causes found (from `ready-log-workspace*.txt` in the store)
1. Current, deterministic (m14, m15, every worker since 2026-12-17 21:11, commit a4148354808): `framework-rs:generate:prototype` runs `cargo test -p semio-framework-schema-projection`, but the crate had no manifest (the commit removed `mod typegen_tests` from `semio-framework` and never created the crate). Log: `package ID specification semio-framework-schema-projection did not match any packages`, Nx then ends 130 (only a consequence). Fixed: new crate `🧰️framework/🔨️modules/🧬️schema/📽️projection/📦️packages/🦀️rust` (Cargo.toml, lib root, project.json), member and workspace dependency in `🧰️framework/Cargo.toml`, lock entry in `🧰️framework/Cargo.lock`. Verified with `repo cargo`: the crate compiles and the test runs; it fails only because the checked-in generated manifest TypeScript is stale, which `generate` rewrites (generate could not be run here, the local graph service failed).
2. Speculative preemption (graph-plan cancelled for an interactive request, SIGTERM) followed by the 10 s grace exit of the termination guard killing the re-run: exit 143 (m03, m07, m08, m11, m14, m15, m16 on Dec 16-18). Already fixed (`workspace-stage-memory.md`).
3. Memory starvation: `run-many` waits up to 2 h to grow its reservation (512 -> 4287 MB) behind graph-service and cargo grants on 16 GB (m07, m10, m11 live logs); ends by stall or deadline. Not changed.
4. Host warden cancel (m04, m18), lost wrapper / SIGKILL (m05, m13), unexplained SIGTERM to the wrapper (m17: no record explains it). With the fix above these now also reach `lastFailure`.
5. Source churn compile errors (m16 `Settlement`, m02/m20/m06 exit 1): content of the shared tree, not infrastructure.

`outside-child` signals: no record on the machine names a sender in the m17 case; candidates remaining are sibling `repo` session sweeps; the stop-sender line now lands in `-failed` for the next occurrence.
