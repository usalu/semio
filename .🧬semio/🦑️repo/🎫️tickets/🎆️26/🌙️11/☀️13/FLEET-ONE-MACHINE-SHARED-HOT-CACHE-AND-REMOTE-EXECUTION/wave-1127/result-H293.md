READY (typecheck of the final edits by the train's gate): ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H293/stage-H91 (W8, 29 files) and ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H293/stage-H94 (W15, 15 files); gate check pending (train); independent of each other, land with --rebase

# Result H293: W15 sealed tool snapshot (H94) and W8 failure classes (H91) restaged on live

## Landed meanwhile
Nothing of either. Checked live: no `🏛️sealed/🧰️tool-snapshot`, `🧯️failure-classes`, `🛡️fail-open`, `🧯️failures`; `grep failureClass` and `toolStartOfV1` find nothing. The older `🏛️sealed` door store (trampoline, promoter) is live but `defaultMode` is `live` and its store is empty, so W15 is still open. H94 is the complement (sidecar roles, replica launcher, whole tool closure) and does not conflict with it.

## Stages (rebased with H236 rebase.py + hand merge; bases = live now)
- W15: `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H293/stage-H94` (15 files, 2 bases: `🛰️sidecar/🟦️.ts`, `🧷️sidecars/🟦️.ts`). Conflict resolved by hand in the sidecar: the live restart scope (`own`) is kept for the live watch, the sealed pointer watch comes first; the launcher keeps live `end()`/`shutdownBounded` handover code and adds `lastRun`.
- W8: `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H293/stage-H91` (29 files, 13 bases). Hand merges: ready `🟦️.ts` (ports `classified` + live `steps`/`draining`; timing writer uses live `put`), MCP build-surface fixture (`doctor_failures` + live `doctor_repair`), help snapshot regenerated from the merged catalog with the H91 regen script (live fixture equals live catalog render before: no drift).
- Order: independent of each other; H94 and H91 touch different files. Land with `repo land --rebase` after the current train.

## Fixes beyond the old stages
- Failure-class registry: new ready code `image-small` (added since staging) mapped to `disk.image-full` (data file and `T/🧰️scripts/H91/gen-registry.py`).
- Live test `🩺️doctor/🧪️tests/⌨️command`: doctor flags now include `--limit`, `--since`.
- Live test `🚦️ready/🧪️tests/🧷️failure-log`: the first line of the failed-log mirror is the `[failure-class]` line, the supervisor header is line two.

## Proven
- Typecheck (real overlay through the land gate port, no live file edited): H91 stage passed on g1-m10 and H94 stage passed on g1-m14, both BEFORE the last small edits (registry data row, two test edits); the train's gate typechecks those.
- H91 tests on workers (first run): 9 of 12 files green; the three reds (failure-classes `image-small`, failure-log first line, doctor flags) were fixed and rerun on the coordinator on a real-copy overlay (ts/mjs/json of the framework tree plus the staged files, one process at a time, load 27): failure-classes 7/7 (incl. throw-site law and Python oracle), fail-open 12/12, doctor failures 5/5, doctor command 9/9, doctor 17/17, ready failure-class 3/3, failure-log 8/8, mirror 2, store-writer 5, external-stop 2, stop-sender 10, source-transient 4, units 4, code-stop 4, HC sampling 14/14. Not run in that overlay (overlay artefacts): ready main file, operations tests (passed on the worker).
- H94 tests on the coordinator (symlink mirror with the staged files): tool-snapshot 26/26 (digest and fold equal Python oracle), sidecar code-record 5, priority 12, handover 3, restart 25, closure 7, handover-failed 1, shutdown 1, pool 7, drain 6+4, scope 7, supervised 2. Main sidecar test file 7 pass 1 fail (agent lease not renewed, ENOENT in scratch): same failure on the live tree without the stage.
- Worker reruns of both stages got no worker for 25 min (unavailable: infrastructure / requeue / queue-timeout); chain stopped, slot released.

## Not proven
- Worker run of the fixed H91 tests and of any H94 test; whole-fleet promotion across replicas, Windows junctions, phase B (door and kernels from the tool pointer), MCP surface test (vitest + Go) for `doctor_failures`, `repo doctor failures` through the real binary.

## After landing (W15)
H94 `defaultMode` is `sealed`: roles follow the promoted snapshot only once one exists (none: live fallback). Operator step after landing: `repo tool promote` once, then peers who edit the tool run their own commands with `SEMIO_TOOL_MODE=live`. The older `🏛️sealed` door store stays `live` by default (not flipped; phase B would replace it).
