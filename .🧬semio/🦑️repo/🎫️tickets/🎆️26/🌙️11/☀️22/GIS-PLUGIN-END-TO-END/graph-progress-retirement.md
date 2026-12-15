# Graph progress generation retirement

Incident 2026-12-14 18:52: the graph image (3 GiB) held 2.0 GiB in `inference/progress/<scope>/xx.pack` (owner checkpoint packs); a dead generation (1.6 GiB, last write 18:27) was never retired.

## Cause

Whole-selection retirement (`retireBuildGraphSelectionsLruV1`, reached from `retireSelectionsHeadroomV1` and `repo cache gc` phase `selections`) already includes `inference/progress/<identity>` but referenced every unit by the pin rule "written since the oldest live generation builder began (`sinceMs`)". The run that needed headroom was itself such a builder and began before the dead generation's last write, so the dead generation counted as pinned. Nothing consulted the `holder.json` ownership proof that the checkpoint writes into each scope.

## Change

- `owner-checkpoint`: new `scopeHolderStateV1(directory)` returning `live`, `dead` (at least one well-formed holder, none alive) or `unknown` (missing, unreadable, empty, malformed). `scopeHeldV1` is `state === live`.
- Closure schema: new reference `holder` (SelectionUnit enum, `retirementSelection.references`, max 6) and member role `holder` (`holder.json`, removed last so a cut never leaves a dead scope without proof).
- `retireBuildGraphSelectionsLruV1`: a live holder adds reference `holder` (never retired, rechecked under the writer); a proven-dead holder removes its own scope's files from the `sinceMs` pin; unknown keeps the old conservative pin. Idle protection (10 min) and plan/pin/lease are unchanged.
- Doctor rule `storage.image-below-floor`: fix command is now the real `repo cache gc --area={partition}` (was `--dry-run`, which frees nothing); note names dead per-process publications and graph-inference progress generations as the dominant consumers. Oracle fixture rendered texts updated to match.

## Item 2 (receiver not ready)

Not a reproducible failure: `gc.graph.optional.unready` is a deliberate skip notice (law in `cache-gc/tests/unready`): the collector never runs the scoped optional recovery. The wording is alarming but accurate; the dead-progress retirement does not depend on it (it runs in `selected` headroom and the `selections` phase). Left unchanged.

## Tests

- `.../tests/♻️selections/🟦️.ts`: 9 pass, 105 expects (2 new: 9-vector fixture `🧫️progress-cases.json` validated with Ajv against `🧬️schema/🔣️.json` and compared with the Python oracle `🐍️.py progress`; holder reference/role/planner test).
- `owner-checkpoint/tests/🟦️.ts`: 24 pass, 140 expects (holder vectors extended to 9 with `state`, Python oracle returns the state).
- Not run: Rust doctor test (`🩺️doctor/🧪️tests/🦀️.rs`) against the edited oracle, because of the cargo rule.

## Leftovers

- Doctor does not yet compute the dominant consumer from the image (needs a Rust probe fact plus oracle regeneration; the probe area was being edited by others). The note is static.
- Scopes without a readable `holder.json` stay pinned while any live builder is older than their last write.

## Follow-up 2026-12-15: superseded generations, gc and headroom funding

Findings
- The installed `repo` binary is not the cause: it loads the TypeScript from source (the compiled binary contains none of the retirement code); `repo cache gc` additionally runs a cached implementation bundle, so a first run right after an edit can still use the previous bundle (the first dry-run after the edits printed no progress line, the next one did).
- The headroom funding path that raises "Authenticated graph cache cannot fund required physical headroom" (`recoverBuildGraphImageHeadroomHeldV1`) only retired closures, optional leaves (`retireBuildGraphOptionalHeadroomV1`, which never reached selections or progress), orphan admissions and publications. Whole-selection/progress retirement existed only behind `retireBuildGraphOptionalGroupsHeadroomV1` (gc scoped recovery), and there it was skipped on a partial or refused group pass.
- gc retired progress only as part of whole selections, only above the 1 GiB low-water mark of all selections, and only for units no plan/pin referenced; a generation of a finished run written after an older live builder began, or one sharing the identity of a selection under a retirement plan, stayed.

Change (only the current generation is ever retained)
- `planSupersededProgressRetirementV1` (closures `policy`, schema `ProgressPlan`/`ProgressScope`): current = every scope a living holder names, else the newest written scope; every other scope with bytes goes, oldest first, unless written within the protected idle time. No quota, pin or plan input.
- `retireSupersededBuildGraphProgressV1` (closures `members/scan`): removes only `inference/progress/<id>` (holder.json last) under the non-blocking selection writer, rechecking idle and holder under the writer; selections of the same identity are untouched; busy writers skipped; dry run plans; cancellable.
- Headroom: `retireBuildGraphSupersededProgressHeadroomV1` (closures) runs first in `retireBuildGraphOptionalHeadroomV1` (storage `.mjs`, the callback of the build path before the refusal), first in `retireSelectionsHeadroomV1`, and on the partial/refusal exit of `retireBuildGraphOptionalGroupsHeadroomV1`.
- gc: new graph port `progress` (command wiring + `reclaimGraphOptionalV1`, texts `gc.graph.progress.plan|done` en/de) runs right after the journals, before the pressure path and the quota-gated selection pass.

Tests
- New `closures/members/tests/superseded-progress/🟦️.ts`: 3 pass, 46 expects (9-case fixture `🧫️cases.json` validated with Ajv against `ProgressPlan`, compared with the independent Python oracle `🐍️.py`; filesystem tests for plan/dry run/real/busy/idle/excluded/cancel, selections untouched).
- `♻️selections/🟦️.ts` 9 pass. `inputs/storage/tests` extraction harness gets the new injected port.
- Pre-existing failures unrelated to this change (ReferenceError `callerMachineWorkspaceV1` in the extracted nx function, `/workspace` and `retainedOptionalBytes` shape drift in the storage writer tests, cargo delegate ENOSPC test in cache-gc): headroom tests 21 pass / 6 fail, inputs-storage 17 / 5, cache-gc 30 / 1.

Live verification (graph image held only the current generation f10d6a04 with a live holder)
- A synthetic 5 MB scope with a dead holder, last written 2026-12-14 09:00, was added: `repo cache gc --dry-run --area=graph` printed "Would retire 1 superseded owner checkpoint generations (4.77 MiB); 1 kept" and kept it on disk; `repo cache gc --area=graph` removed it and kept f10d6a04.
