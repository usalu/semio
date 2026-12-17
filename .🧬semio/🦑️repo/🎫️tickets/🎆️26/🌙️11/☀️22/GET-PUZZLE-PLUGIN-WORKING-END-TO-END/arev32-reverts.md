# Lost aseal24 edits restored; the reverter is the fleet replica daemon (newer-code recovery)

## Culprit (evidence)
The replica daemon `semio-fleet-replica@deck` (pid 3101899, `…/🤝️shared-worktree/🔁️replica`) runs the "newer-code" recovery (`🔁️replica/🆕️newer-code/🟦️.ts`). When the store holds newer daemon/module code it applies the store's version of code files over the live tree and moves the displaced local copies to `/home/deck/semio/.cache/f/lost/newer-code-<UTC timestamp>/<path>`. Three such moves happened today (UTC names; local = +1 h):
- `newer-code-20261215125917473` = 13:59:17 local, 265 files: includes sealed `🔣️.json`, `🟦️.ts`, `✅️verification/🟦️.ts`, `📤️promotion/🟦️.ts` (exactly the files rewritten at 13:59:38) and many `⚡️caching/💾️storage/🔒️enforcement/…` files.
- `newer-code-20261215131122438` = 14:11:22 local, 15 files (host-capacity `📏️decision/🟦️.ts`, shared-worktree compaction, …).
- `newer-code-20261215141053267` = 15:10:53 local, 21 files: includes `host-capacity/📏️decision/🟦️.ts` and `🔒️enforcement/🟦️.ts` and `📦️budget/🟦️.ts` (the ~15:10 reverts); `boot.mjs`/`entry.json` were rewritten 15:10:57.
The preserved sealed copies in the 13:59 directory contain the aseal24 edits (`backgroundVariable`, `sealedPromoteDispatchV1`, `promoteNotRun`), so the loss is the daemon replacing local files with the store's older versions, not a sealed promotion. The sealed code was checked: no promotion or rollBack path writes the live tree (they write only the sealed store), so no repo code change is needed or made.
Current record `.cache/f/newer-code.json`: state `exhausted` (attempt 4, step `settle`, "Fleet segment 000000000124.jsonl of g1-m03 is corrupt … Closed fleet event required"; "Bootstrap refused: joined"; this machine g1-m04). The daemon still runs and applies incoming changes; health.json shows `blocked` publish-lag (local changes wait ~80000 s behind activity `compact`, ~457k blocked events), so local edits are not being published while the daemon keeps applying/recovering code. Not stopped or reconfigured. Every agent edit to code files can be displaced again until newer-code recovery stops (exhausted now) and publishing resumes. Lost originals stay in `.cache/f/lost/newer-code-*` for recovery of the other reverted files (host-capacity decision, enforcement).

## Restored (sealed, under 🏗️build/🏛️sealed)
Recovered verbatim from the 13:59 lost copy:
- `🔣️.json`: `backgroundVariable` = SEMIO_SEALED_BACKGROUND, message `promoteNotRun` (en+de).
- `🟦️.ts`: `backgroundVariable` in `SealedPolicyV1`.
- `✅️verification/🟦️.ts`: exported pure `sealedPromoteDispatchV1`.
- Already intact: `🚦️trampoline/🟦️.ts` (detached refresh sets the background variable), `✅️verification/🏃️promote/🟦️.ts`, tests, oracle `🐍️.py`. `refreshV1` is in the trampoline and has its part.
Peers' newer changes in the same files (captureRounds, recapturing, etc.) were kept.

## Tests
- `python3 -I ✅️verification/🧪️tests/🐍️.py --check`: exit 0 (vectors current, policy reads `backgroundVariable` and `helpTokens`).
- `repo test-file ✅️verification/🧪️tests/🟦️.ts --language=en`: started, but at report time still silent after 15+ min (the lane clone stall aseal24 saw); not yet seen green. The verdict test was not started separately for the same reason (it would queue on the same lane). The restored code is byte-equal to the pre-revert copy except for peers' later additions.

## Test update (after the report)
- The first `repo test-file` run (snapshot with my first wording): 29 pass, 2 fail. Cause 1: my first `promoteNotRun` wording lacked "was not run"; the original text recovered from the lost copy has it (fixed). Cause 2: the test `repo capacity status` expected "promote, run nothing", but by the oracle (non-leading word) it now dispatches "run"; the test now passes the background variable in `environment` (✅️verification/🧪️tests/🟦️.ts line 103).
- A rerun then failed at load for an unrelated reason: `🧰️framework/🔨️modules/🏃️process/🏗️build/📜️run-record/🟦️.ts` (modified 16:06 by another agent) declares `runOwnerBirthV1` twice. It still did at the time of writing. The sealed suite must be rerun once that file is fixed. The verdict test was not run.
