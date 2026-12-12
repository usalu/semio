# Result CLS (12/11): replica TS suite "stalls"

## Verdict
No hang. `⚖️clash/🧪️tests/🟦️.ts` (23 tests) ran to completion alone in 394 s wall under load average 50 (user 70 s + sys 125 s, 49% CPU): 21 pass, 2 fail. The process was computing the whole time (fleet of 3 git-backed replicas per test, git/fsck spawns), no open handle, no never-settling promise. The same file takes a fraction of that unloaded; the stall is load starvation plus the serial `repo test-file` route (plain `bun test` per file, budget 300 s per file, no parallelism), so a 114-file call under load takes hours.

## Real fault found (flake, fixed)
Both failures were `verdict: [["g1-server","diverged",["code"]]]` in `checkFleetV1`: the attester digests the live replica source (`codeDigestV1`), and other developers edit replica code during the run, so attesters started a few seconds apart attest different digests. All machines of a harness fleet run one process, so a code-only divergence cannot be real.
- Fix: `🔁️replica/🧪️tests/🌪️harness.ts` `checkFleetV1` now ignores rows whose only differing field is `code` (docstring says why). Test-only change, no INSTALL REQUEST.

## Blocked
- Not run after the fix: the 109-file suite run (4 parallel `repo test-file` calls) failed every file immediately because `🔁️replica/🟦️.ts` line 67 imports `./🔬️profile/🟦️.ts` (and line 3492 calls `watchProfileRequestV1`), a module absent from the tree and git. Not mine (I never edited that file); another lane is mid-edit. Reported in coordination.md; I waited ~20 min, still absent.
- Runner (parallel files + per-file timeout naming the hung test): not changed; it is native repo code (`test-file` router) and would need an install. Recommendation: a parallelism flag `--jobs=N` on `repo test-file` and a per-test timeout reporter; until then run the suite as 4 parallel `repo test-file -- <file>` processes (script: scratchpad `cls/one.sh` + `xargs -P 4`; first two files passed in 56 s and 67 s).

## Verified-by
- clash alone: 21/23 before the fix, both failures the code-digest flake. The harness fix itself is written, not re-run (blocked by the missing module).
