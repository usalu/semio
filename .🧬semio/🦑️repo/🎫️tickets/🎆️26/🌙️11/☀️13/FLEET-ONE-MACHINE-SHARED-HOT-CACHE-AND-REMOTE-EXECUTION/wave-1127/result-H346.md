# H346: why g1-m04 (Linux) failed readiness stage `tools` 22 times

## Verdict
- "nx:source-verification" is NOT the failure cause. It is the last progress resource in `watchdog.lastActivity` of the run records (counter 11648 = the verification of the 11648 build-tool entries had finished; the same value is on the 3 `ok` runs). It only says where the stage was when it ended.
- m04 is READY now: ready.json state ready/ready:true (readyMs 11/30 01:36, last write 02:47), tools ok at 11/29 18:40 and 11/30 00:13, workspace ok 01:36. Nothing is held: memory.json is `absent` (no swap hold is recorded, the 8.9 GB swap hold was not the cause of these 22 runs and is not active now).
- Product defect (loop design), triggered by a Linux environment fact.

## Cause chain (ready-timings.json, ready-log-tools-failed.txt, ready-log-native*.txt)
1. 11/28 14:46 - 11/29 16:16: 27 consecutive `tools` runs, all exit 1, outcome stage-failed, 152 s - 6344 s each (about 28 h wall), 17 of them past the full verification (watchdog nx:source-verification 11648), 10 earlier (javascript-preserving-source 324).
2. The stage log ends with `[tools:setup-refusal] {"id":"rustup","status":"differs","pin":"1.29.0","found":"1.29.2","location":"/home/deck/.cargo/bin/rustup"}` and `repository:command failed with exit code 1`. rustup is a bootstrap-owned tool (`setup.kind: bootstrap`): `setupToolsV1` never installs it, it logs "installed by the bootstrap script, not by this command; run the bootstrap again" and refuses. The Linux machine had rustup 1.29.2 (user-installed newer), the pin is 1.29.0.
3. Only the stage `native` repairs it (bootstrap script reinstalls rustup when found != pin; table row `{"found":"1.29.2","pin":"1.29.0","reinstall":true}` in native/bootstrap/tests/toolchain). But `native` was recorded done with an unchanged input digest, so `readyDecideV1` (first stale stage) never ran it. The loop retried `tools` with growing back-off, each try re-verifying 11648 entries (hours under load).
4. It ended only by accident: at 11/29 16:59 an edit changed the native input digest, native became stale and ran (native failed 3 x in 1 s: no root for pacman and `go build` VCS stamping `exit status 128`, that launcher bug is already fixed live: install script uses `-buildvcs=false`), then native ok at 17:19 (`Installing rustup 1.29.0…`), tools ok 18:40.
5. Linux-specific part: a pacman/SteamOS machine with a user-owned newer rustup (and no root, no `make`). Not case-sensitivity, inotify, symlinks or permission bits; volume census says caseInsensitive false, symlinks true.

## Fix (staged)
`sidecar/🚦️ready/🟦️.ts` (stage tree below):
- `readyBootstrapRefusalsV1(stage, lines)`: tool ids of the `[tools:setup-refusal]` evidence lines of stage `tools` whose pin was resolved (a refusal with pin `-` is not bootstrap-owned). Reuses the existing bounded reader `readToolSetupRefusalLineV1`.
- `readyBootstrapRerunV1({stage,ids,native,sent})`: true when such tools were refused, `native` is recorded done and was not yet sent back for this digest.
- In the loop, after a `stage-failed` of `tools`: the done record of `native` is dropped (same mechanism as the tooling-compiler drop of `dependencies`), the failure back-off is the first step (not the grown one), a bilingual line says why. Once per digest per process: if native runs and tools still refuses, tools keeps its ordinary back-off (no native/tools ping-pong).
Cross-platform: pure, no path/OS logic; applies to macOS and Windows bootstrap-node refusals too (`bootstrap-node` on win32 is not a manual tool and is provisioned, so it never reaches the refusal).

## Tests (test-driven)
`sidecar/🚦️ready/🧪️tests/🔩️bootstrap-refusal/{🔣️.json,🟦️.ts}`: language-agnostic table (6 rows: rustup differs, duplicate+two tools, pin `-`, garbage line, other stage, native stage) plus loop tests (native runs between two tools runs; second refusal does not repeat native; a non-refusal failure leaves native done). Oracle for the table is the JSON of the refusal lines themselves (JSON.parse, built-in; the schema is the existing SetupRefusal).
- Proof overlay (stage on live, nice 10, load 20): 5/5 pass. Same test file against live code: fails (export `readyBootstrapRefusalsV1` missing; the loop behaviour test cannot pass without it).
- Not run: tsc/land typecheck (train gate), a real m04 run.

## Stage
/private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H346/stage (stage.json, base = live hash c72cb80287b9 of sidecar/🚦️ready/🟦️.ts; 1 changed + 2 new test files). Rebase note: H345 and H335 also stage the same file (different hunks: mine is two new exports before `readyRefreshV1` and the failure write at the end of the loop, ~l.815); use --rebase after them.

## Verification
m04 verifies on its next readiness run: when a tool pin of the bootstrap table drifts, the status line "stage tools refused <ids>, which only the stage native installs" appears, native runs next, tools follows within one back-off step. Today m04 is already ready, so there is nothing to see until a pin moves.

## Open items
1. Swap/warden: m04 memory.json says absent; I found no swap hold in the store evidence, so no warden change was staged. If a future hold appears, the m04 run records (`ready-wedge.json`, `memory.json`) are the place to look; the 8.9 GB note has no trace in the files read.
2. The 10 early runs ended in javascript-preserving-source 324 (installer silent, the H345 growth sampler addresses it).
3. Last-failed log keeps only the final run: the first refusal (11/28) is not preserved, the rustup cause is inferred from the 11/29 16:16 log with the same digest 45186867323e for all 27 runs.
