# Owner inference "row plateau" in the slice worker (pid 80072), 2026-12-15

Verdict: not an algorithmic plateau. No code changed, nothing promoted, nothing killed, no build started (a component build check: only the waiting `repo run semio-hub-note-component` 70730 and its retry shell 92865 exist; no `semio-hub-*-component` build is running).

## What the rows are
`rows` in "Inferring projects" are the observation rows an owner has read so far (`project-nodes/🟨️.mjs`, `parkedOwnersV1`: no new row for N s means parked). Both plateau owners root their walk at a TS script closure (`📜️script.ts`, `closure-graph` global row, kind `command-sources`, then `native-closure`, `compile-closure`): ~5800 rows is simply the size of that shared module closure, which is why different owners stop at nearly the same count (5845 / 5804 / 5844). It is the same work for each owner, not a loop over a common set.

## Evidence it is not per-row complexity
- `.cache/f/graph-costs/owner-costs.3.json`: the very same owners finished earlier with the same row counts in a fresh process: `os-plugin-native-transpile-rs` 5866 rows in 159 s, `repo-script-providers` 6166 rows in 156 s, peaks 0.9-1.4 GB. In the child run the phases were command-sources 64 s, compile-closure 16 s (log line 468). Now: 3590 s and 1 row in 3 minutes. Same code, ~25x slower.
- `top -pid 80072`: MEM 3196 MB, of which CMPRS (compressed) 0.7-2.1 GB, resident only ~0.5 GB; 1.13 billion page faults, ~80k faults/s sampled over 15 s, 100% of one core; `slice-memory.json` cpuSeconds: system 7231 s > user 6320 s (a CPU-bound JS loop has user >> system). Host: 4.7k free pages, swap 2.6 of 4.0 GB, 3.1 billion decompressions.
- `sample 80072 5` (T/🗑️generated/graph-slow/sample2.txt): main thread 100% busy in JIT/interpreter frames with memcmp/memmove, lstat/openat only ~6% each; no single JS hotspot, no child process; heap helper threads present (GC).
- Heap (slice-memory.json): 10.4 M objects, 4.9 M strings, 2.5 M Objects, 0.94 M WeakRefs, 0.9 M Arrays; JSC heap 1.6 GB + extra 1.1 GB, footprint 3.2 GB vs the governor budget 2.85 GB ("3372 of 2836 MB reserved", released 20 times, 2 fruitless). Named collections only explain ~0.45 GB (sourceAnalysisImages 228 MB, settledReads 104 MB, rowPool 32 MB, rowTable 29 MB), so ~2 GB of the heap is unattributed.
- Earlier `workspace` owner plateau (40 min at 5844 rows, then finished) fits the same picture: the walk is slow only while the process heap is compressed.

## Root cause
The long-lived slice worker, after 853 owners, holds a 3.2 GB footprint (above its own 2.85 GB budget) of which most is in the macOS compressor. Every GC cycle (full mark over 10 M objects and ~1 M WeakRef/FinalizationRegistry cells) and every walk step that touches an old object faults pages back in: the work degrades from minutes to hours without any row being added. The "waiting for memory headroom" reservation makes it worse (the other owners queue behind the two oversized in-process ones; fleet farm refused by the disk reserve, so no fresh child can take them).

## Fix (not applied)
No clean in-code fix can be verified in this state: reproducing needs the thrashing process, and a synthetic 6000-row closure test would pass in milliseconds (the closure-graph Tarjan, `forgetAbove`, `rustSourceFiles` and the compile-closure queue are linear with memoisation; no O(rows^2) path was found). The needed changes are policy and design, to be ticketed:
1. Operator, now: restart the slice (stop worker 80072 or its graph service 68119) so the owners are inferred in fresh children (0.9-1.4 GB, ~160 s each) instead of in the bloated process; free disk below the 61.4 GiB reserve so the fleet farm accepts offloads.
2. Governor: when the worker's own footprint is above budget and does not release, stop inferring in-process ("inferring here when no child can") and recycle the worker between owners (the retained collections of finished owners are not needed once their result is taken).
3. Heap attribution: add the ~2 GB unattributed part to the slice-memory collections report (heap summary by retainer), starting with the 0.94 M WeakRef tuples of `createWitnessSharingV1(true)` and the row-table views.
