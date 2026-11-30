ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H274/stage-view-verdict (gate check pending (train)); AND /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H268/stage-selfcheck AND /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H268/stage-hostname. Land order: H253/stage -> stage-hostname (--rebase); stage-selfcheck -> stage-view-verdict (--rebase; its replica texts file already contains selfcheck's text).
Proven on workers 16:20-16:30 (proof overlay of all three stages): whole-stage typecheck of 14 staged files PASSED on g1-m10 (via the land gate port landRemoteFleetV1, 0 errors); fleet-status tests 39/39 (g1-m03), attest tests 148/148 (g1-m14), replica agree.ts 4/4, replica tests 70/70 (g1-m15), scratch-full.ts 2/2 (g1-m11); Python oracle 104/104 (coordinator). NOT green in the overlay: replica boot.ts 22/24 (self-check scratch copy cannot resolve a relative import because the overlay rewrites import depths); the LIVE boot.ts passes 24/24 on g1-m10, so this is an overlay artifact, but boot.ts was never run against the staged selfcheck code. Fixes made after the first proof run: attest test/fleet --diff now exits 0 with only a view difference; stage-hostname's German status-line expectation reverted to the live text (H268 had changed an expectation whose source text it never changed).
# H274 (continues H268)

## 1. New stage: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H274/stage-view-verdict (8 files)
Root cause of the flipping "diverged": view.digest was a compared divergence field, but views of two machines are read at different moments and differ in every file edited/deleted in between (435 tracked, deleted tcA files + other churn). Changes in attest module (🩺️attest):
- `judgeFleetV1`: an origin whose only differing field is view.digest is no longer diverged and no longer in `differing`; the report carries a new warning kind `view` (detail = bucket/digest value, texts en/de `fleet.warning.view`, schema enum). View plus another field (manifest...) stays diverged in both.
- `undecided`: the view track no longer makes an origin `lagging` (a slow/old view checkpoint, like the server's, is irrelevant for the verdict).
- Fixtures (3 cases updated, 3 added: mixed view+manifest diverged, old view checkpoint not lagging), Python oracle updated, attest test and agree.ts churn test rewritten to expect the warning and no divergence, README updated.
- Proven: ONLY the Python oracle (python3 -I, 104 vectors, 0 mismatches; the 3 new cases fail under the old oracle: lagging/diverged). Never ran: typecheck, attest test, agree.ts, replica tests, fleet-status tests, scratch-full.ts (proof overlay T/🧰️scripts/H274/proof built, files.txt, try-slot.sh queued at 16:1x, no slot ever free; delete the proof folder afterwards).

## 2. H268 stages
Unchanged, not proven (typecheck/test never ran), so no READY. The proof run for them is in the same queued batch (files.txt: fleet-status tests, attest tests, scratch-full, agree, boot, replica command tests).

## 3. Stale server view
See findings-H274.md: server view pass 471 s, duty pacing (deliberate) keeps it behind; the verdict no longer depends on it. Not changed in the pacing code.

## 4. tcA
435 tracked files, all deleted: archivist `git rm --cached` (findings-H274.md).
