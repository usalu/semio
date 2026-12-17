# Lane MEM, 16 Dec: memory level danger on g1-m10, g1-m12, g1-m17

## Evidence (repo fleet status, origin detail, 15:20; FWC swap-leak README for the holders)

| host | swap | compressed | our managed subjects | warden verdict | cause |
|---|---|---|---|---|---|
| g1-m10 | 15564 MB of 16384 | 11024 MB | 5438 MB (8) | danger, hold; last cancel: bun test 2284 MB held, grant 1024 MB | live paging (54 MB/s out); 11 to 26 % ours; the cancelled test held 1260 MB above its booking |
| g1-m12 | 15967 MB | 9614 MB | 7682 MB (16) | danger, hold; last cancel: stage 4091 MB | live paging (83 MB/s out), 24 % ours |
| g1-m17 | 27964 MB | 4729 MB | 963 MB (4) | calm (normal pressure), but its stage was cancelled 3 times at `swap-ceiling` | stale swap, 0.5 MB/s out, 3 to 8 % ours |

The store keeps no per-grant rows of the workers (only the warden subjects and the last alarm), so "which grant held how much" is known only for the cancelled subject: m10's test was booked 1024 MB and held 2284 MB. The gate admitted by booking, the warden cancels by footprint: the booking was 1260 MB too low, the reservation under-measured, not the pressure charge. The gate does not see compressed or swapped memory of unmanaged processes either (ChatGPT up to 7.5 GB, `repo-mcp:install` 4.1 GB, `boot.sh run` 1.7 to 3.2 GB, git fsmonitor 2.2 GB).

## Cause of the m17 kills (found in the law, not a measurement)
`memorySwapHardV1`: swap in use at or above `memorySwapHardBasisPoints` (10000 = the size of the memory) with pressure at least warn is "hard" and ends work whoever owns the swap (law of 2026-12-10). On a 16 GB host with 27.9 GB of stale swap that holds forever, and `hard` also switches off the `unmanaged` exemption, so the stage (3371 MB, not pausable) was ended at `swap-ceiling` although 3.4 GB were available and nothing swapped.

## Done (TypeScript and Python oracle; no Rust twin of this law exists)
1. (a) Hard line only while the swap is live or ours: `memorySwapHardV1` in `host-capacity/🛡️warden/🌊️pressure/🟦️.ts` holds only when the swap-out rate reaches `memoryChurnMegabytesPerSecond`, swap or compressed memory grows by `memoryGrowthMegabytesPerMinute`, or `compressedOwnedMegabytes` is at least the new policy `memorySwapHardOwnedShareBasisPoints` (1000) of compressed plus swap, or the share is unknown. Policy, type, en/de description in `🧬️schema/🔣️.json` and `🟦️.ts`. Oracle `🧪️tests/🪓️memory-safety/🐍️.py` changed the same way. Tests: `🧪️tests/🧊️stale-unowned-swap/🟦️.test.ts` 2 pass (7 cases: m17 record ends nothing; 10 percent line exact and one MB below; growth or swap-out at the line keeps it; unknown share keeps it); existing `🧪️tests/🪓️memory-safety/🟦️.test.ts` 7 pass (736 expects), unchanged.
2. (b) Swap-leak rule, pure decision: `🛡️warden/🫧️swap-leak/🟦️.ts` with schema, policy and en/de texts in `🫧️swap-leak/🧬️schema/🔣️.json`; never stops a stage, names the top 5 holders, restarts own idle holders (age at least 1 h, CPU under 1 %), foreign holders are findings, `swap-leak-reboot` after 30 min above 12 GB with no own holder. Tests: `🧪️tests/🫧️swap-leak/🟦️.test.ts` 2 pass (12 cases from the three FWC records, Python oracle `🐍️.py`).
3. Test runs: repo test-file, run 20261216T145019948Z-31035-lqj9j6 and 20261216T145252400Z-33562-yl9nid.

## Owed
- Rust twin of the swap-leak decision (a draft only after FLIGHT LANDED, with `repo cargo check` first).
- The sampler: per-process compressed memory (`top -l 1 -o cmprs -stats pid,command,cmprs` on macOS, `/proc/<pid>/smaps_rollup` Swap on Linux) into `memory.json` `swapHolders`, the mesh heal verb `heal restart <class>` and the finding line in `repo fleet status`.
- (c) Why `sh .../boot.sh run` holds 1.7 to 3.2 GB: UNPROVEN. The warden's `others` row is keyed by command line and sums the whole subtree below the shell (`boot.sh` runs the bun replica daemon as a child, not by exec), so the figure is the daemon's footprint plus its sidecars; the in-process growth (journal/CAS reads kept in memory by 🥾️entry/🟨️.mjs) is not measured. Next step: record per-process resident size in the `others` rows and sample the daemon heap on one host; until then the restart of an idle `boot.sh run` tree is the only relief (the rule above).
- The under-booking on m10 (test booked 1024 MB, held 2284 MB): the peak memory for that test class must raise its reservation (memory-peaks); not touched here.
- Flight-89 capacity items 1 and 2 (never-fits, backing model) are present in the live tree again (TS, decision Rust, queue Rust; modified 04:00 and 07:49 on 16 Dec) although no LANDED line exists; their `repo test-file` and cargo check are still owed. Warden-small-ungranted rule and plan items 3-4 wait for LANDED.
- Note: my first edit of the oracle `🐍️.py` was overwritten once by the replica within minutes; re-applied and verified, the snapshot run used the correct file.
