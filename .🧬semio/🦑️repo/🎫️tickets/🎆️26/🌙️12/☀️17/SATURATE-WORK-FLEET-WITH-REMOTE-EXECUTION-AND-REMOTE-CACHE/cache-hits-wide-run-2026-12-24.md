# Wide test run of the evening landing (`stage-evening-20261223T223215-7a8798`), 24 December

## Result
**The run did not happen: 0 of 1110 files ran.** No worker accepted a batch between about 06:45 and 08:00. So there are no new reds to report, and this says nothing about whether the landing broke a test. Nothing was run on the hub.

## Selection
- Script: `cache-hits-wide-run-select.ts <stage folder> <output.json>`. It calls the gate's own functions, `landDeclaredTestsV1` and `selectAffectedTestsV1`, with `affected.maximumTests` raised from 64 to unlimited.
- Input: the 57 paths of `~/.local/share/semio/cache-hits/stage-evening/stage.json`.
- Result: 31 declared, 1109 affected, **1110 in total** (the gate said about 1104).
- Difference to the gate: computed on the live tree of 24 December, which includes later landings, not on that evening's overlay.
- Changed files by selection mode: 21 `wide` (selected their owning suite), 19 `leaf` (selected their importers), 17 `test` (selected themselves).
- Known live reds (`.cache/f/land-baseline/live-reds.json`): none of the 3 listed at 07:50 is in the selection.

## Attempts
- `cache-hits-wide-run-drive.py <folder> 8 12 7 <workers>`: width 8, 12 files per batch, one pinned `repo fleet run` per worker, `SEMIO_FLEET_RUN_FALLBACK=off`.
- Workers tried: m02, m07, m08, m10, m11, m14, m15, m16, m17, m18, m20, m21, m22.
- Left out: g1-m03 (asked), m13 and m06 (sync held), m01 (switched off by the operator), m19 (retired), g1-server (it is the hub).
- 142 batch attempts, all refused:
  - 56 `unavailable` (no headroom, cooling, queue)
  - 50 `worker-checkout-unavailable` (working, or setup record missing or stale)
  - 19 `worker-registration-missing`
  - 9 `worker-observation-missing`
  - 8 `no-cut` (no live replica cut from the hub)
- `repo fleet run --on=any`: once waited in the queue until the 1800 s limit (`queue-timeout`), once was declined at once.
- `repo test-file --remote-only` on 3 files: all refused with `no-idle-machine`. It reports them as `failed`; they did not run.

## Why the fleet refused (`repo fleet why-not-ready`, about 07:50)
- m02, m07, m11, m15, m17, m21, m22: refused by the launcher check (`stage-held`).
- m14: working, `semio-framework-repo-cache-custody` does not compile there.
- m20: working, the live tree could not be promoted and no green generation could be adopted.
- m16: ready but degraded, too little disk space for the dependencies image.
- m18: ready but degraded, frozen release cargo preflight failed.
- m08, m10, m13, m03, m04: readiness loop not running.

No hold was released and no code was changed. Filed as blocker `g1-server-1370`.

## To finish the run
Once `repo fleet why-not-ready` shows several workers ready, run from the checkout root:

```
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE"
bun "$T/cache-hits-wide-run-select.ts" ~/.local/share/semio/cache-hits/stage-evening "$T/🗑️generated/wide-run/selection.json"
python3 -I "$T/cache-hits-wide-run-drive.py" "$T/🗑️generated/wide-run" 8 12 7 g1-m02,g1-m07,g1-m11,g1-m14,g1-m15,g1-m16,g1-m17,g1-m18,g1-m20,g1-m21,g1-m22
```

- Create `🗑️generated/wide-run` first. The selection took a few minutes on the loaded hub.
- The driver resumes from `results.jsonl`. It has not yet received a successful batch, so check its row parsing on the first one.
- A red file still has to be compared with the state before the landing; the stage's `base/` folder holds that state.
