# Graph read "restart loop" (gis-c62-1), 2026-12-15

## Verdict: the read does not restart
Nothing in the log restarts it. Evidence (slice log `.cache/f/slice-log/001797354723265-99218.log`, run log `gis-c62-1.txt`):
- One `[graph-snapshot]` (digest e99b7a68dcdc, `repo-3` store unchanged since 18:11): the read already pins its snapshot. No digest change, no "new pass over the owners" text, no "started again", no recycle, no "no progress in phase" in `host-log/host-45364bbe4849.log` for this run.
- `[graph-settle] round 0 settled:true` with 63 paths changed between owners: "every owner keeps its own consistent snapshot and a later read re-checks only the owners of the newer state". Convergence under peer edits is already the design.
- `[graph-owner-stale]` entries (workspace via Cargo.toml, repo-script-providers via closure-graph) are memo and checkpoint entries older than the pinned snapshot being re-derived once; `[graph-memo] partial ... "did not finish"` pairs are progress publications of the admission memo, not restarts.
- The counter that falls back to 0 s is a stall timer: `sliceReadStepV1` shows `movedAt`, reset whenever the progress signature of the step changes (`📋️slice-report/🟨️.mjs`, lines with `movedSign`). Every reset means a new completed owner check, verified-row count, or similar. Max 217 s = longest gap between two progress steps.
- Real progress: scan stage finished (888 -> 966 owner checks, 4 closure passes 890 -> 909 owners), then "Inferring projects" 52 -> 153 -> 252 -> 449 -> 756 -> 804 of 907 within the same worker (uptime 3300 s+).
- The `no progress in phase source.served for 120 s` stops of the earlier note build come from the client start watchdog (`🚪️client/🛰️plan/🟨️.mjs`, `startStallMilliseconds`, mode `phase-stall`) while the service boots; it fired twice (2 of 2) in `runs/20261215T090924369Z-43082-we25q3/output.log`. It is not involved in this read (service already connected).

## Why it is still slow
Worker footprint 3.1-3.2 GB (heap 1.5 GB + external 1.1 GB, resident-compressed) against a 2.85 GB budget: the governor lets only one owner run ("waiting for memory headroom 989 of 1154 MB reserved, 1 projects running"), so ~650 owners run serially, and the fleet farm refuses offload (507 capacity, disk reserve). The existing heap recycle never fires here: the owner-recycle ports measure `heapUsed` only (1540 MB < 1638 MB threshold) and the inference stage had no owner-boundary hook at all.

## Fix
- Pure functions in `🧠️memory/♻️recycle/🟨️.mjs`: `sliceFootprintBytesV1` (heap plus external) and `sliceFootprintRecycleDecisionV1` (above budget after a collection, owners remaining, recycles left, not futile). New policy `footprintEveryOwners: 8` in the schema (en/de).
- `🕸️graph/📥️inference/📦️project-nodes/🟨️.mjs`: every 8 settled owners the in-process inference collects and, if the footprint is still above `parentBytes` (the worker's budget), fails the pass with the standard recycle error (`failStalled(sliceRecycleErrorV1(...))`); in-flight owners finish and are stored, the pool hands the read to a fresh worker which adopts them as present. Bounded by `maximumRecycles` (3) and the futility rule.
- Tests: `🧠️memory/♻️recycle/🧪️tests/🟦️.ts` (11 pass); project-nodes stopped-wave, parent-budget, store-changed, resident recycle, owner-recycle (all pass).

## Not done / open
- The load-stage `createOwnerRecycleV1` ports still measure `heapUsed` only; switching them to `sliceFootprintBytesV1` is the same one-line change but changes the recycle cadence of the scan stage, left for a deliberate decision.
- The step timer text could say "since the last progress" instead of looking like total elapsed.
- Not promoted: `pgrep -fl "semio-hub-.*-component"` shows the live `repo run semio-hub-gis-component:component:prototype` (pid 98220). Final copies are in `🗑️generated/flight67-backup/good/`.
