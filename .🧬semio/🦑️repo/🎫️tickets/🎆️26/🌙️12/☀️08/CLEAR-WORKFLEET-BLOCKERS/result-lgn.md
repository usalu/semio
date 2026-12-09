# Lane LGN: fleet runs the last green generation

## Design (reused mechanisms, no parallel store)
- Payload transport is the existing fleet built-artifacts record (`fleet-fetch/🏗️built-artifacts`, signed setup record keyed by source cut + toolchain identity + host class, already published by every release build). New: a small **green receipt** per install in the group store `<store>/v1/fleet/green/<host class>/<time>-<binary12>.json`, written by temp file + rename.
- Receipt binds: host class (triple incl. libc), source cut digest, toolchain identity, built-artifacts identity, generation, binary and release-receipt digests and sizes, smoke (`--help`, tool dispatch), publisher, time. Published only when green and when its payload record exists; the same binary is never re-published (an install of an adopted generation cannot extend its age).
- Selection rule (pure, schema `🟢️green-generation/🧬️schema/🔣️.json`): drop other classes, failed smoke, older than 7 days, older than an optional floor; exact needed source cut first, else newest; ties by digest; result `adopt` (ordered fallbacks) / `current` / `build` + reason.
- Consumption: the readiness stage with `installsBinary` (repo-mcp) now runs with `SEMIO_REPO_INSTALL_SOURCE=green`. `buildFrozenRepoReleaseV1` then adopts before capturing the 19.5 GB snapshot or compiling: restores the payload (digests verified) to a staging dir, checks digests against the receipt, smoke-runs it, and only then places it in the build output; the unchanged `install` target publishes it atomically with its own authority. Any failure (missing record, digest, smoke) leaves output and installation untouched and tries the next receipt, then compiles locally (`build` only when nothing usable exists).
- Publication: new `PublishingInstallScript` (`📜️script.ts`) publishes after each successful `repo run repo-mcp:install`.
- A failed local build never touches the active generation (pointer moves only at publish); the previous generations stay under `g/`.

## Files
- New: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🟢️green-generation/{🟦️.ts,🧬️schema/🔣️.json,🧪️tests/{🟦️.ts,🔣️.json,🐍️.py}}`; `.../💻️client/🔌️mcp/🔨️build/🟢️green/{🟦️.ts,🧪️tests/🟦️.ts}`.
- Edited: `🔌️mcp/🔨️build/📦️release/🟦️.ts` (adopt hook), `🔌️mcp/📜️script.ts`, `🚦️ready/🟦️.ts` (`readyStageSourceEnvironmentV1`), `🚦️ready/🧪️tests/🟦️.ts`.
- Scratch: `publish-green-seed.ts` (seeded the first receipt).

## Tests (all pass)
- green library: 8 (22 JSON vectors vs independent Python oracle, publish/keep/read, receipt of build, texts).
- green adoption: 6 (publish then second machine adopts without compiling; republish does not refresh age; current vs older installed; smoke failure/no receipt/no store leave output untouched; vanished record falls back to older receipt).
- ready suite 66/66 (incl. new env test), installation 9/9, release 7/7.

## Fleet chain check (coordinator follow-up)
- (a) Published: `/Users/Shared/semio-store/v1/fleet/green/darwin-arm64/001796824004244-e32d210ff5c80962.json` = generation d32a3d233e47 (g1-server), source cut 2200eef7f7ab, binary e32d210f..., smoke help+toolDispatch true; payload record present in `fleet/setup`. Triple is `darwin-arm64`; Linux/Windows (m04, m05) have no receipt until one install there publishes, they build locally as before.
- Real end-to-end check on this host with the real store (`verify-green-adopt.ts`): restore, digest check, real `--help` smoke, placed; result `adopted`, binary digest identical to the installed one. Unit tests cover the rest.
- (b) BROKEN, not in this lane: workers did NOT take the promoted code. Every `collect-last.json` says `replica-behind` ("replica applies none of 0 queued events", failures error x10 000+, loop-blocked x30), worker roles are `current:false`, and the server's own journal head has not moved since 14:00 (segment 312; replica daemon pid 40223 is stale ~20 min, 100% busy applying). So the implementation reaches no worker until the replica/journal lanes (RJ, SP) fix delivery; I cannot verify a worker reaching ready from green (m10/m11 still run the old code and compile). Nothing in my code can deliver itself around the replica.
- (c) Fixed: the loop now supersedes an adopted in-flight `repo-mcp` build once per supervisor when a green generation different from the installed one is available (`supersede` port writes the stage cancel file; next turn starts with the green env and adopts). Test: `a stage in flight that installs the binary is superseded once ...`. Promoted again (`promote2.txt`); collect after the replica heals.
- Verify once replicas deliver: a worker ready-log `ready-log-repo-mcp.txt` shows `[green] installing the green generation d32a3d233e47 ...`, `repo` generation equals d32a3d23..., and the stage ends in seconds.

## Not done / notes
- No Rust change, so lane IN needs no install for this. Stale-binary handling already exists (`🔁️reinstall`: refuses the unservable call, one background flight per machine, settled per source snapshot). That flight still builds from the live tree; making it adopt green needs a distinct "current is stale" semantic (adopting the already-installed binary would loop), so I left it.
- Linux/Windows have no receipts until an install on those hosts publishes one (they build locally as before).
- Workers whose repo-mcp stage was already in flight keep the old (live build) run until it ends; the green env applies to the next start.

## Round 3: stale-binary heal and contract-compatible selection

- Receipt carries `contracts`: digests of the four contract inputs `[stale-binary-contract]` checks (Cargo request schema, `dependencies.json`, host-capacity ledger schema pointer subtrees, build `policy.json` `hostCapacity`). `greenContractsV1(root, binary?)` computes them from a checkout; selection requires exact equality (`incompatible` otherwise, `noContracts` refuses adoption).
- `greenSelectV1` has a "current is stale" rule: with `stale` set, the installed binary and every receipt published at or before the installed one are dropped, so only a strictly newer, contract-compatible generation is adopted (`noNewer` otherwise). No loop on the already-installed binary.
- Rust `background_command` (reinstall flight) sets `SEMIO_REPO_INSTALL_SOURCE=heal` (keys `installSource`/`installSourceHeal` in `🔁️reinstall.json`); `buildFrozenRepoReleaseV1` passes `stale` for `heal`. Lane IN must run the install to activate the Rust change. The cargo test run was queued on the capacity ledger and may not have finished; check `repo cargo ... test -p semio-framework-repo-cli --lib reinstall`.
- Tests: 32 selection vectors + 17 contract vectors (Python oracles), 9 adoption tests, supersede test fixed to provide contracts (ready suite 69 pass).
- Seed receipt re-published with contracts via `publish-green-seed.ts`.
- Fleet verification still blocked by replica delivery (lane RJ).
- Cargo test of the reinstall change aborted with a custody 'Source changed while reading' conflict from concurrent replica churn (exit 2, not a compile verdict); it needs a rerun by lane IN together with the install.
- Promotion attempt 3 failed: the partition group was not admitted (receipt-missing for a peer file command/🧰️utility/🟦️.ts after restaging); the sealed snapshot kept running, no pointer moved. Retried as promote4.
- Attempt 4 failed on trees-incoherent in ⌨️command/⚙️runtime/🟦️.ts (churn); looping attempts 5-7.

## Round 3 outcome: promotion and collect (2026-12-09 ~16:25)

- Promotion landed on attempt 5 (sealed snapshot 82707e51b6fe); attempts 3 and 4 failed on `⌨️command/` churn (`receipt-missing`, `trees-incoherent`).
- `repo fleet collect --all --what=implementation --wait=900` (no SEAL): 18 requests; g1-m06 and g1-m17 refused ("implementation is not a class this worker collects", they run older code); g1-m03 freed 0 B; the other 15 (including m02, m07, m08, m10, m11, m12, m15) expired without answering within 15 min.
- `[green]` appears in no `ready-log-repo-mcp.txt` of m02, m07, m08, m10, m11, m12, m15. Their last line is still a `.cache/b/t/m` capacity line, so the stage has not reached selection. No worker has been verified ready from a green generation.
- Next: workers must apply the delivered code (lane RJ); then rerun collect and re-check for `[green]`.
