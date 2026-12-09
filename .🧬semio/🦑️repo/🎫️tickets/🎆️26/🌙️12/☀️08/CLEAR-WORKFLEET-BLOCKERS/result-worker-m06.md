# Result worker-m06: g1-m06 stage `workspace` (`ui-contract-rs:generate` / `framework-actor-rs:typegen`)

## Exact error (from `ready-log-workspace-failed.txt`, 8 occurrences, same text in the live attempt 22)
Both failing nx tasks die in the native `repo cargo` ingress with exit 2:
`Repository Cargo cannot start natively: the registered Cargo tool, the launcher, the registry or the working directory was refused before any capacity decision.`
- `framework-actor-rs:typegen` runs `Cargo test: build (level fundamental, nextest)` and fails with `cargo:test failed (2)`.
- `ui-contract-rs:generate` runs `cargo:command` and fails with `cargo:command failed (2)`.
- It is NOT `Cannot find module '@semio-tech/...'`. `grep` for node_modules, namespace, detached, drift, attach and image in both logs finds nothing. The same run-many passed `framework-schema:generate`, `framework-rs:generate`, `dsl-derive-rs:generate-schema-index`, `ui-styling-tokens:generate`, `assets:build` and `norm-din4108-rs:build`, so the JS/TS side and the dependency image work on m06. Only Cargo launches refuse.

## Why the text is generic
That sentence does not exist in the current source (`grep -rI "before any capacity decision"` over the repo product finds nothing). It is the pre-typed-refusal text of an older repo binary, emitted when `tools::exec::try_light_exec` returns `None` without recording a reason. On this host the launcher `~/.local/bin/repo` (12:09 build) still contains it, while the generations `2a1d2c14` and `5fb19259` contain the typed text (`forbids native tool starts`). m06's binary (generation `ce5f7ee8...`, installed 2026-12-08 17:05 from an older sealed snapshot) behaves like the old one.

## Root cause (inferred, not provable from outside m06)
Same chain as `result-cargo-t.md`: an old binary refuses Cargo when the dependency namespace is `Drifted` (live pinned declaration files no longer match the pins embedded in the binary at build time). Cargo never reads node_modules, but the old gate applied it to every tool. Sources already fixed:
- `🧰️tools/🚀️exec/🦀️.rs`: `needs_workspace` limits the namespace gate to runtime tools and runtime scripts, so Cargo is no longer refused by drift.
- `🏃️script-runtime/🦀️.rs` `prepare_workspace`: drift runs `reinstall::heal` once (self-heal), and every remaining refusal records a typed reason (`workspaceDetached`, `workspaceDrifted`, ...) with the failing file.
- Readiness `repo-mcp` stage input list (`nativeSourceInputs`, `🦀️native-source`) already covers `build.rs`, every `🔣️.json` under the data dirs and `include_str!` targets, so a pinned declaration change reinstalls repo once the source reaches the worker.
So m06 is stuck on a stale binary that predates these fixes, not on a missing dependency mount. On this host (g1-server) the same command is healthy: `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-hash` finished in 12 s, exit 0 (no source-snapshot overlay attach hang occurred; I did not run `ui-contract-rs:generate` here because it is the same Cargo ingress).

## Code change (second round, coordinator request)
Structural fix: a worker whose installed `repo` is not the one the install stage produced no longer runs generator stages with it.
- Schema `🛰️sidecar/🚦️ready/🧬️schema/🔣️.json`: stage `repo-mcp` (already before `tools` and `workspace`) now declares `"installsBinary": true`.
- `🟦️.ts`: `ReadyStageV1.installsBinary`, `readyInstalledGenerationV1` (reads `current.json` of the native installation root via `nativeRepoLayoutV1`, all platforms), `readyBinaryStaleV1`. The generation installed when the stage finished is stored with its completion (`stages[repo-mcp].generation`, also at adoption and at applied completions). Each loop turn compares it with the installed generation; a mismatch, or a completion without a recorded generation (every state written before this change), drops the stage from the done set and says so, so the next run starts at `repo-mcp` and reinstalls before `tools`/`workspace`. An unreadable pointer is not judged (no deadlock).
- Test `🧪️tests/🧬️binary-generation/🟦️.ts`: 4 pass (plan declares exactly one install stage before workspace; stale rule; generation reader; decision starts at the dropped stage). The existing `🟦️.ts` and `🔁️resume` ready tests pass.
- `🧪️tests/🧾️stage-completion/🟦️.ts` had 10 failures unrelated to this change: its fake `repo` did not answer `--version`, so the current launcher check made the worker look binary-less (same fault `result-verify-q.md` fixed in step-overdue). I added the same `--version` line; the re-run (test5) was still cloning a lane when I stopped, so that fix is unverified.

## Why collect printed nothing
`SEMIO_REPO_SEAL=promote` makes the command a promotion-only run (the trampoline promotes the live tree and exits 0), so `repo fleet status` and `repo fleet collect` under it never ran their own code. Without the variable, `repo fleet collect g1-m06 --what=implementation --wait=900` wrote request `3ed5e8782b35`, and m06 answered within seconds: `refused, implementation is not a class this worker collects; the closed set is unit-cache, content-store, ticket-output, overlays, leaked-images`.

## Why nothing reaches m06 (blocker, physical)
m06's ready role is code from its own frozen tree. Attestations at 04:2x: g1-server at replica segment 312 / 834157 files; m06's cursor on g1-server is still segment 304, `apply` latency samples 0, 812718 files, different code hash (`cd66aaf9` vs `92e07dc5`). Its replica daemon applies nothing (the old daemon of `result-lane-sp.md` Follow-up 3 and `result-worker-v.md` Part 3/4), so neither the Cargo fixes, the new readiness gate, nor the `implementation` collect class can arrive; its binary stays the old one. `repo fleet run` has no install operation (remote operations allowed by the catalogue: test-file, typecheck, graph, tools setup/verify, cache gc, leases status, fleet clean, doctor), and `tools setup` does not install repo, so I could not trigger `repo run repo-mcp:install` on m06 remotely. Adding a remote install operation would still need the same replicated code on m06.

## m06 watch
03:25 to 04:20: attempts 22, 23, 24 all `backoff` at `workspace`, same generic Cargo refusal each time. Not ready.

## USER ACTION
On the m06 Mac mini: bring its replica daemon to the current code (physical bootstrap as in `result-worker-v.md` Part 3/4: `repo setup`/bootstrap run so the new daemon with `protocol.json` starts), then `repo run repo-mcp:install`. After that the new readiness gate and typed refusals are in place and m06 self-heals.
