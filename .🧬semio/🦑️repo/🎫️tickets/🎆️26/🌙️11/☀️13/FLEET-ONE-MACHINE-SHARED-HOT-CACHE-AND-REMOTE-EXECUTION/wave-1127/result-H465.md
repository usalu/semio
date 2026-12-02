# H465 result (12/02)
Stage /Users/ueli/semio-wave-sp/1201/H465/stage (after H456; sidecar base = H456's staged file).
## Reasoned cause (not yet measured live)
Every collection (maintenance timer, size trigger, relief) ran pinLive over all ~75k slots: flattened refs into arrays, a 75k Map of sizes, planRemoteCachePinsV1 (set + pinned array + released sort) and host.pin of 75k hashes; planBlobBound also rebuilt a row (refs Set, rows array) per index entry every pass. None of it was incremental.
## Changes
- pin-budget: allocation-free fingerprint fold + pass rule (renew 10 min, pin TTL 1 h), python oracle 🔏️fingerprint.py.
- store: pinLive/planBlobBound skip when fingerprint unchanged (blob plan only when the last plan dropped nothing); writePins uses the bound of this pass (fresh blobBoundBytes, lastBound fallback) and updates lastBound; per-phase heap marks (judge, dangling, blobBound, pins) via observeHeap/phases(), sidecar logs them as `phases` in memory-facts.json.
- Test pin-steady (3): 75k pinned slots, heap delta < 4 MiB over 60 ticks, zero pin writes; bound change rewrites with fresh ceiling; fold/rule equal python.
## Verified (overlay, nice 10)
pin-steady 3/3, pin-ceiling, pin-budget, handover, consistency, incremental pass; responsive 5/6 (the 120k-sort comparison test fails identically on the live tree: pre-existing). tsc on touched files: 0 errors in them (1 unrelated error in native-build).
## Open
Read phases in memory-facts.json after landing to confirm which phase (judge/dangling/blobBound/pins) was the retainer; the live +1.2M arrays/min is not yet re-measured.
