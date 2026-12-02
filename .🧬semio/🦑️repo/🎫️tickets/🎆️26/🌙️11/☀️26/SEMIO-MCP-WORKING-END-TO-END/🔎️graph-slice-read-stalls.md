# Graph Slice Read Stalls: Audit of the Note Build

Read-only audit. No source file was changed, no git command that modifies state was run, no build was started, and no process was killed.

Evidence base:
- Log: `🗑️generated/gw-component-build8.txt` (6176 lines, 2.2 MB, 10032 progress segments, last progress at slice 551 s and "still working after 9812 s").
- Probes: `🗑️generated/probe-stderr15.txt`, `🗑️generated/probe-stderr16.txt` (predecessor-generation wait, pid 65267).
- Source: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/` (abbreviated below as `build/`).

## 1. Timeline of the graph read (build8)

The run took about 9,812 s (163 min) of wall time as reported by `[repo] still working after N s`. Each progress segment was attributed to the wall time between two consecutive "still working" anchors, split by the share of progress segments in each state. This is an approximation (the log is per progress tick, not per second), so treat each share as roughly +/-10%.

| State of the read | Wall time | Share | Progress segments |
|---|---|---|---|
| Waiting for host capacity (gate queue, "held by the host", "worker quiet") | 53.8 min | 33.0% | 4093 |
| Checking the file inventory / verifying memo and fleet records | 36.2 min | 22.2% | 1762 |
| Host warden holds the machine (no worker started) | 30.1 min | 18.4% | 1797 |
| Actual owner reads ("reading the owners", "owners done") | 27.6 min | 16.9% | 1120 |
| Worker over plan limit, cut smaller, live-heap recycle | 6.2 min | 3.8% | 401 |
| Restart because paths changed (new pass over the owners) | 3.9 min | 2.4% | 266 |
| Opening graph store and taking the state lease | 3.7 min | 2.3% | 157 |
| Handover to a fresh worker | 1.7 min | 1.1% | 119 |
| Waiting for previous service generation | 0 in build8 | 0% | 0 (626 lines in probe15, pid 65267) |

Discrete events found in build8 (distinct values, not repeated progress lines):
- Worker grew over its plan limit three times: to 3754 MB (limit 3018 MB), 6659 MB (limit 6553 MB), and 7602 MB (limit 6553 MB). Cut steps 2, 3 and 4 of 6 were taken for these; the cut is restart-based and re-verifies the inventory afterwards.
- Live-heap recycle fired at 2745 MB and 3457 MB against a 2048 MB threshold. Handover reached "1 of 3" and "2 of 3".
- Pass restarts on changed paths: rounds 1 to 4, each with 1 path changed and 1 owner forgotten. The log says `265 x 1 path(s) changed ... 1 owner(s) forgotten` in total.
- Host capacity grants of 2682, 3018, 3767, 4627, 4874, 4886, 5018, 5190, 5797 (twice) and 6553 MB; the gate reported "3 active grants, 1 queued" to "5 active grants, 2 queued" while the run waited. Admission at start: 512 MB reserved with 7607 MB available and a 2048 MB floor.
- The run started at 46% of the default capacity ("sized at 46% of the default from 1 earlier run").

The probe logs (probe-stderr15, probe-stderr16) show the other stall: a new service generation waiting for the previous one (pid 65267) to finish its single running slice read. The message repeats for every tick with "(0 s)" and a 30 s "slice worker has reported nothing" note.

## 2. Source of the messages and design

All status texts are templates in `build/🏡️resident/🧬️schema/🔣️.json` (English and German, `definitions/Policy/const/messages`). The producers are:

- `build/🏡️resident/🏗️composition/🌐️host/👷️slice-pool/🟨️.mjs` (325 lines). Bounded pool of slice worker processes for the host service. Holds the wait loops, restart loop, drift handling and hold logic.
  - Line 1: a slice load runs in its own process (never a thread), so the event loop of the service keeps answering. Loads of one workspace root run one after the other because they share one fact store.
  - Line 136: when the memory verdict refuses a plan and holding is allowed, the worker is suspended with SIGSTOP and a "held" event is said; a claim keeps the memory booked.
  - Lines 186-190: the predecessor loop ("waiting for the previous service generation"). Its bound is `predecessorBoundMilliseconds`, whose default in the signature (line 43) is `Infinity`.
  - Lines 192-196: the warden loop ("the host warden holds the machine"). It polls `readHostWardenStateV1()` and waits while `hold` is true. The wait is re-entered on every poll.
  - Lines 223-228: restarts. A recycle (`slice-recycle`) restarts without counting; a cut (`memory-budget`, `memory-pressure`, `slice-killed`) sets a smaller level and restarts; any other `restart` error goes through the restart policy.
  - Lines 232-246: restart policy. On a worker exit caused by changed code, the pool waits for calm, then for `error.drift` paths to settle (`awaitImplementationQuietV1`, up to the quiet maximum), then restarts.
  - Line 164: progress of `decision.key === "round"` becomes the "new pass over the owners" message.
- `build/⌨️command/🌐️host/🟦️.ts` (43 lines). The host service command wires the pool. Line 28 documents why loads are serialized: "slice loads run one at a time because the generation pin they report is process state". Line 33 passes `predecessor:()=>olderBusy(...)` and `predecessorBoundMilliseconds` from `predecessorWaitMilliseconds`.
- `build/🕸️graph/📥️load/♻️pass-reuse/🟦️.ts` (47 lines). The memo that survives passes and attempts. Line 22 and 26: the memo is created once by the read and handed to every attempt; an owner is answered from it only while its job is unchanged and every row it consumed still holds. Line 39: `memo.evictReferencing(input.moved)` evicts only the owners that reference moved paths; line 40-42 log `[graph-reuse]`; line 44 throws the recycle error when the decision says so.
- `build/🧠️memory/♻️recycle/🟨️.mjs` (lines 9-11). Recycle threshold: `min(heapMegabytes=2048, max(minimumHeapMegabytes=768, hostMegabytes * 10%))`, at most `maximumRecycles=3` times.
- `build/🧠️memory/✂️cut/🟨️.mjs` (line 13-14). Cut policy: one level per doubling over the limit; schema `heavyHandoffs: 3`.

Why the read is serialized:
1. The generation pin is process state, so one host service runs one slice load at a time (`⌨️command/🌐️host/🟦️.ts:28`).
2. Loads of one root share one fact store (`👷️slice-pool/🟨️.mjs:1`).
3. A new service generation must not read while the previous one still reads; the predecessor wait exists to protect the store (test name `🥇️generation-handover`: "one service generation reads the graph at a time"). Its bound is `predecessorWaitMilliseconds = 7200000` (2 h) in `🏡️resident/🧬️schema/🔣️.json:1785`.

Why a changed path restarts a pass:
1. The memo (`pass-reuse/🟦️.ts:39`) evicts only the owners that reference moved paths, so the next round re-reads the moved owners but still runs the file-inventory check (`checking the file inventory of the tree`) and the "observed source facts still hold" check for the whole tree. That is why round events cost the inventory bucket every time.
2. A change seen by the worker itself produces `error.drift`. The pool then restarts the worker after the replica is calm, and waits for the drifted paths to settle. The settle budget is `sliceRestartSettleMilliseconds = 900000` (15 min) and the restart total is `sliceRestartTotalMaximum = 120` (`🏡️resident/🧬️schema/🔣️.json:1844-1846`).

## 3. Top 3 root causes

### RC1. The graph read is one serial pipeline per host, and every stall blocks all callers

Evidence:
- Serial by design: `⌨️command/🌐️host/🟦️.ts:28`, `👷️slice-pool/🟨️.mjs:1`.
- Unbounded wait for the predecessor generation: default `predecessorBoundMilliseconds=Infinity` (`👷️slice-pool/🟨️.mjs:43`), real bound 2 h (`🏡️resident/🧬️schema/🔣️.json:1785`). Probe15 shows 626 status lines for pid 65267.
- Warden holds the read without a priority or a timeout the read can use: 1797 segments (about 30 min) of "no slice worker is started until its memory is calm again" (`👷️slice-pool/🟨️.mjs:192-196`).
- The gate is shared with other runs: "5 active grants, 2 queued" for most of the capacity wait (about 54 min, 33% of the run).

Clean fixes:
- Persist the graph state incrementally per owner and per generation, so a new generation resumes from the store instead of waiting for the predecessor's whole read. The predecessor should hand over the in-flight owners, not block on them.
- Give the graph read a warden priority class and a reserved floor, so a held machine delays new builds rather than the read that every build needs.
- Reuse the sealed graph for `repo run` when the input fingerprint is unchanged. Only changed owners should be read at all; the current path re-reads the inventory for every run.

### RC2. Per-worker memory is sized for the whole plan, and cut/recycle restarts repeat the verification work

Evidence:
- Plan limit 6553 MB requested on a 16 GB host (build8 grant lines); worker grew to 7602 MB; live heap 2745 MB and 3457 MB against the 2048 MB recycle threshold (`🧠️memory/♻️recycle/🟨️.mjs:9-11`, `🧬️schema` `heapMegabytes: 2048`).
- Cuts restart the read: `👷️slice-pool/🟨️.mjs:226-228` sets a smaller level and restarts; each restart re-runs the inventory check (about 36 min, 22% of the run).
- The pool's own header notes a graph child whose garbage, not its data, was most of its resident size (`👷️slice-pool/🟨️.mjs:1`: "7.7 GB resident for a live set of 0.5 GB").

Clean fixes:
- Run one worker per owner batch with a small fixed heap (for example 768 MB, the recycle minimum), and persist each finished owner to disk before the next one starts. A cut or recycle then loses at most one batch.
- Do the inventory check once per read and then only re-hash the moved paths, instead of a full tree check per pass.
- Make the slice budget a function of the owners, not of the whole tree; the plan limit (6553 MB) should not be requested up front when the owners in the batch need far less.

### RC3. Any changed path restarts the pass and waits for settling

Evidence:
- 266 segments "1 path(s) changed under the read, 1 owner(s) forgotten" with rounds 1 to 4 (`👷️slice-pool/🟨️.mjs:164`). The round event reruns the inventory and fact checks for the whole tree.
- Worker-level restarts on drift wait for calm and for the drifted paths to settle, up to 900 s per settle cycle (`👷️slice-pool/🟨️.mjs:232-246`; `🏡️resident/🧬️schema/🔣️.json:1844`).
- The eviction is already per owner (`🕸️graph/📥️load/♻️pass-reuse/🟦️.ts:39`), but the surrounding pass does not use it: it restarts the whole round instead of only the owners that reference the moved paths.

Clean fixes:
- Restart only the owners that reference the drifted paths, as the eviction already allows; do not restart the pass or re-run the tree inventory.
- Use a content hash per moved path to decide whether an owner's facts still hold, instead of waiting for the replica to settle for up to 15 min.
- Debounce drift events for one settle window per read, not one per worker exit.

## Other findings

- The "previous service generation" wait is not visible in build8 but dominates the probes (626 lines, pid 65267). A generation change should not block a read that the new generation can continue from disk.
- `repo run` prints "Reading the project graph slice" for a graph whose inputs did not change; a sealed-graph check before the read would skip most of this work.
- The log itself is large (2.2 MB for one run, with repeated progress lines). Progress should be emitted on state change, not every tick, to keep grep and tail usable.

## Limits of this audit

- Wall-time shares are approximate because each progress segment is one tick, not one second.
- No run was started and no probe was rerun; the figures are from the existing logs as of their last write (build8 at 06:09, probe16 at 06:09).
- Warden thresholds were read from source only and were not validated against the host.
