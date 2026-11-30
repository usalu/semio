ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H301/stage-failtail (gate check pending (train); typecheck by the train's gate; independent of other stages; edits nx failure-tail, nx backend, ready schema failureNoise)

# Result H301 (18:50, 11/29): worker readiness after B3/B4. Continues H265/H289.

## Delivered
stage-failtail (4 files):
1. nx/failure-tail: `nxUnreportedTailLinesV1` (last 60 output lines, bilingual header) is now written when an Nx run fails WITHOUT a "Failed tasks" footer (until now such a run wrote nothing about why).
2. nx/failure-tail: `watchExitCodeOriginV1` + backend `nx()`: "Build invocation failed (1)" now says "the Nx run itself ended clean, the status was set by: <caller stack>" (en/de). This is the dry probe for m02 (below).
3. ready schema `failureNoise` gets `^\[phase\] `: the ~45 `[phase]` rows after a failure filled the whole ready tail and the store log; the real lines now stay.
Proof (g1-m10, proof overlay): 2 new tests pass (tail lines incl. footer case; exit watch for plain and accessor property). The 3 other tests of that file failed in the overlay (python oracle path / source-reading tests need the real checkout layout; not run on live, baseline unverified). Typecheck not run. Windows never ran.

## m02: real failure (read from its store log, not yet proven by probe)
- Workspace failed exit 1 after 5542 s (16:47-18:19). The stage log's last Nx footer says "Successfully ran target build for project norm-din4108-rs" (cargo 470 s, 421 restored local, 543 fleet, 357 compiled), then "Build invocation failed (1)". In backend `nx()` that message appears only when the Nx run returned WITHOUT error (runOwnedNxInvocationV1 throws on a non-zero Nx status) yet `process.exitCode` was non-zero afterwards: a status set by some other code in the process, not by a failed task. So there is no failing task output to record, and the old tail (20 lines) was all `[phase]` rows. stage-failtail names the setter on the next failure. Earlier m02 runs also exit 1 after 1-2.6 h (12:12, 14:53): same pattern likely.
- NOW (18:46) m02 is in backoff in stage dependencies (attempt 10, code tooling-compiler): the typescript compiler of 🚀️bootstrap/📦️parsers/node_modules is missing (symlink target gone; m02 disk 20 GiB free, the collector freed 7 GB of images at 16:56). The supervisor dropped the dependencies stage and reinstalls on the next attempt; watch.

## m04: why 2048 MB is refused with 2415 MB spare
Not a floor or ledger-reservation effect (spare 2.4-2.8 GB already counts floor 1981, reserved-not-resident 2.0-2.5 GB and the managed budget). Two things:
- Queue rule (decideHostCapacityV1, head-of-line): a younger request waits unless it fits BESIDE the head's need (need + headNeed <= spare); head "command uJzh6o" (older, waiting) means 2048 MB + head need > 2.4 GB, so every request waits, whatever the printed spare says.
- The head itself cannot run: m04 (Steam Deck, 15.8 GB) has swap 8.5 GB used and 451 MB free, swap-out 120 MB/s with 9.5-10 GB "available"; its warden is at level danger, hold true, trigger swap-free (memory.json 18:36; fleet finding worker-memory-tight alert). swap-free below one swap file counts as danger whatever the available memory (swapDepthHostWardenV1, pinned by a test at 9000 MB available). The stale swap never drains, so the hold never ends: the tools stage waits for ever. Not changed (the law is pinned; a Linux fixed swap file is a different case but needs its own measurement). Person action on m04: free its swap (swapoff/swapon or reboot). Product follow-up: the wait line should name the warden hold (trigger swap-free) instead of "spare"; not staged.
- stage-ledger (H289) is not the cause (no graph plan on m04).

## Graph read (m01 m05 m06 m08), baseline, graph chain NOT landed yet (landings: H271 A only, H282, buildvcs)
| worker | 18:46 | graph read |
|---|---|---|
| m01 | running workspace att 6 | read restarted: attempt 2 at 587 s "seeding owner facts from the memo, 0 distinct source observations"; first attempt 230 s |
| m05 win | record 31 min old (silent) | 1862 s then "sealing and publishing 177 of 600", slice worker reported nothing for 105 s, held by host capacity |
| m06 | running att 19, record 5 min old, fleet: offline/guard | 2002 s round 1, 30 of 3600 owners; warden last reported danger (fleet finding worker-offline-memory) |
| m08 | running att 3 | "Waiting for the repo graph service", restarted twice since 18:05 |
Dominant time: the whole-tree owner read (round 1 owners, 0.5-0.01 owners/s) plus restarts of the read; capacity waits on Macs with 4-5 GB available. After/before cannot be reported until the H271/H277/H283/H286/H292 chain lands.

## Per-worker table (18:46)
| worker | state | cause | next |
|---|---|---|---|
| m01 | workspace running, graph read attempt 2 | graph read | graph chain |
| m02 | backoff, dependencies (tooling-compiler) | node_modules of parsers gone; before that exit 1 after clean Nx (status set elsewhere) | self-reinstall; stage-failtail names the setter |
| m04 | tools running, capacity wait | warden danger hold, swap-free | person: free swap |
| m05 | workspace, silent 31 min | graph seal under host capacity wait | graph chain; machine check |
| m06 | workspace att 19, offline in fleet | graph read + memory danger | graph chain |
| m08 | workspace, repo graph service wait | restarts of the graph service | graph chain, stage-ledger |
| m09 | no ready.json | never online | person |
| g1-server | not a worker | stage-server-row landed in B3; fleet status still lists it in attention (no-headroom) | recheck |
Ready now: m07 m10 m11 m12 m13 m14 m15 m16 (8 of 13 workers present).
