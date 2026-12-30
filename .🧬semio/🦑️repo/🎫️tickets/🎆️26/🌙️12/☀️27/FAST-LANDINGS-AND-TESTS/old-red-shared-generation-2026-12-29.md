# Old red: "a current command recaptures a byte-identical door from before its start"

File: `🏗️build/🏛️sealed/🧪️tests/🧺️shared-generation/🟦️.ts`, line 74: `doorCaptures` expected 1, received 0.
Reading only. No test, build or edit.

## 1. Why `promote` is never called (read)

1. `startImplementationV1`: the environment carries no adoption value `heal`, so `automaticReinstallV1` is false; the mode is `sealed`, so there is no background admission. It goes straight to `startOnceV1`.
2. `startOnceV1`: `repo run repo-mcp:install` is a current command. `storedOnly` is false. `allKernels` is empty, because the test passes `options.entry`.
3. `startVerdictV1`, `🚦️trampoline/🟦️.ts` line 101 (`if(current)return ...`): the answer is `run`, because `sealedExactSourceV1` is true for the stored receipt.
4. `sealedExactSourceV1` (`🏛️sealed/🟦️.ts` line 347) asks for `exactSource`, a tree, a capture time, and no drift. It does not compare the capture time with the start of the command.
5. `promoteGroup` is never reached for the door, and `promoteGroup([])` for the kernels returns at once. No capacity or adoption step is involved.
6. The door from 60 s earlier runs. The log shows `DOOR A repo,run,repo-mcp:install`.

## 2. What brought it

Read:
- At `d9a463a0f42` (21 December 00:17) `sealedExactSourceV1` took `startedAtMs` and required `capturedAtMs >= startedAtMs`. The vector "old capture" had `adopt: false`.
- At `f7277870b18` (22 December 03:05) the parameter is gone. The vector is "earlier capture of unchanged source" with `adopt: true`, and the law is named "whatever their capture time".
- `f7277870b18` is also the first commit that holds this case.
- `exact-source.json` and `exact-source.test.ts` were last written on 21 December at 04:10. The shared-generation test file was last written on 21 December at 14:46.
- None of the later commits or today's landing matters for this case: the deciding line has the same form in `a654c062bcc`, `9351e548c80` and live.

Inferred:
- The rule changed on 21 December at about 04:10, as a direct edit of the shared tree. I found no stage and no ticket note that names it.
- The ticket `RESTORE-FLEET-READINESS-ON-G1-M12` introduced the exact-source check on 20 December (`exact-source-repair.md`). It does not record the removal of the start time.

Open: whether the case was written before 04:10 (green for a short time) or after it (never green). The 14:46 save may have touched other cases. A run log of this file from 21 December would tell them apart. It does not change the repair.

## 3. Outdated test or wrong product

The test is outdated. The rule was changed on purpose, with its vectors and its law title.

Live keeps a weaker, sufficient promise: a current command runs only a door whose captured tree equals the live tree at its start. It no longer promises a capture made after its start. Where it is enforced:
- `startVerdictV1`, for the door and each kernel: drifted or not exact means `promote`.
- `📤️promotion/🟦️.ts`: a current command adopts another result only if it is exact now.
- The check after promotion in `startOnceV1`: every held pointer must be exact, else the command is refused.

A door captured before the start runs only when its files, directory listings and recorded absences still match, so a new capture would produce the same source. As before, a file with an unchanged stamp is not hashed again.

## 4. Smallest repair (test only, not built)

In this case, keep the setup and:
1. Name it "a current command runs a byte-identical door from before its start and recaptures once the source moved".
2. After the first start expect `doorCaptures` 0, exit code 0 and the same pointer digest.
3. Move the fixture tree (`setFixtureTreeV1(root,"B")`) and start again. Expect `doorCaptures` 1, a new pointer digest whose `capturedAtMs` is at least the time before that start, and exit code 0.

This still fails if a current command runs an outdated door, which is the point of the case. The third case of the file says "a command that began later never adopts it"; its assertion holds only because the tree moved, so its name should say that too.

Not verified: that the second start passes as written.

## 5. Built: `shared-generation-says-what-holds-stage`

Test file only, on live, `after: []`. Generator: `shared-generation-stage.py` in this folder. It parses; it has not been run.

The case can fail in both directions, by a change of `sealedExactSourceV1`:
- First half red: make it refuse an earlier capture again, for example add `&&receipt.capturedAtMs>=Date.now()-30_000` (the stored door is stamped 60 s back). The verdict becomes `promote`, one capture happens instead of none, and the pointer's capture time moves.
- Second half red: remove `&&sealedTreeDriftV1(...).fresh`. The verdict stays `run` after the tree moved, no capture happens and the pointer keeps the old digest.

The second half ends by itself (read, not run): after the move the verdict is `promote`, the injected capacity runs the injected `promote` once, there are no kernels, so neither the coherence loop nor partition admission runs, the final exact-source check reads the new receipt, and the fixture door prints one line and exits 0. No background refresh starts for a current command.
