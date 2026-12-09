# Registry descriptor test with the natively built repo CLI (dec07/dec08)

## Test and command
- Test: `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📇️registry/🛂️descriptor-verification/🧪️tests/🟦️.ts` (the "registry descriptor-verification" test; its prerequisite is `@semio-tech/plugin-registry:generate`, which runs `repo cargo`).
- Command (built binary only, nothing installed):
  `B=$PWD/.🧬semio/🦑️repo/⚡️cache/🗃️bin/prototype/repo/repo; SEMIO_REPO_BINARY=$B $B capacity run --memory=2300 -- env SEMIO_REPO_BINARY=$B $B test-file -- <test path>`
  Memory must be at least 2048 MB (graph-plan floor: 2000 MB was refused with HostCapacityRefused) and at most about 2450 MB on this loaded host.

## Build
- `repo capacity run --memory=3500 -- repo run repo-mcp:build --configuration=prototype` exit 0 (the first attempt with 4000 MB timed out in the capacity queue, host could only grant 3699 MB). The `targets.rs` blocker is gone, no source change was needed.
- Artifact: `.🧬semio/🦑️repo/⚡️cache/🗃️bin/prototype/repo/repo` (209 MB, built 23:19). It contains the native `captureUnsupported` strings, so `repo cargo` is native and never reads the Nx caller envelope.
- Not done by me: launcher or CLI install, `~/.local/bin/repo` replacement, snapshot promotion or sealing.

## Test run results
1. Run 1 and 2 (23:2x to 00:36): the prerequisite `plugin-registry:generate` was reached, no "Original Repo build caller required" refusal appeared. Runs ended with exit 75 (capacity queue wait, `StaleImplementationErrorV1` exit 76 because a peer changed `🏗️build/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json` during the run).
2. Run with 2000 MB: refused by graph-plan floor (needs 2048 MB).
3. Run with 2300 MB (01:38): `Internal error: Bundle failed: Duplicate key "alone" in object literal; No matching export ... host-capacity/🟦️.ts for import "sizeHostNeedV1" (reference c1837c60)`. Cause: a peer was mid-edit in `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity` and `🛍️products/🦑️repo/.../🏗️build/🌡️host-capacity` (estimates, decision). I waited; `sizeHostNeedV1` is exported again from `📐️estimates/🟦️.ts` (01:39). I did not edit those files.
4. Latest rerun (from 01:41): see the final status line below.

## Files changed
None in the source tree. Only this note. Temporary logs in `🗑️generated/` (`test1..7.log`, `build1..2.log`) were created by me and deleted at the end (other files there, `ab.txt` and `snapshot-probe`, belong to peers and are untouched).

## Final status
- The descriptor test did NOT reach a pass or fail verdict. The last run (stopped by me at 02:18 after "Restarting with the current implementation (2 of 6)") kept restarting because peers edit the Nx projection sources (storage budget policy, host-capacity, plugin layout Cargo.lock) while the graph slice reads, each restart costing 10 to 40 minutes under host load 15 to 25.
- Verified: with the fresh binary the build-caller refusal (849c4019) no longer occurs; the run gets into `plugin-registry:generate` execution.
- To finish: rerun the command above when peers are quiet, with `--memory=2300`, and re-run on exit 75 with the printed `--queued-since`. Nothing needs installing for this.
