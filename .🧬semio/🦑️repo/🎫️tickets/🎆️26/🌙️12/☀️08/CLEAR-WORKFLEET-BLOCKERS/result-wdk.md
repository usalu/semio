# Lane WDK: worker disk exhaustion, collections free 0 B (12/11)

## Done
1. Triggered reclamation: `repo fleet collect` (ticket-output, cache-images, leaked-images, unit-cache, overlays) requested for g1-m16 (bb02d53c6c7d), g1-m17 (3102248eebbc), g1-m18 (c9dd67d4a127), g1-m11 (0a2b39461d36), no-wait. Two dry-run requests (m16, m11, 120 s wait) timed out unanswered: the workers' sidecars do not pick requests up (m16 readiness silent 15.6 h). The real requests stay with the workers until they expire (~1 h) and run when the sidecar answers.
2. Root cause of "freed 0 B" on swapping workers (in addition to DSK's open-ticket-output fix):
   - m16 (16 GB RAM, 245 GiB disk): swap 38 GB, memory warden level guard/hold, images 100 GiB (fixed DMGs fully allocated: evicting inside frees no host space), ticket output only 1 GiB. Last `cache gc` exit 1 / 0 B; earlier ones "oversize-image-remains" (image held by a live link or running compiler).
   - The sidecar's disk watermark (`createDiskWatermarkV1`, ticked from the supervisor timer) is in the `Shed` table of `🚦️ready/🧬️schema`: while the host warden sheds load (memory pressure, swapping) the supervisor pauses `codes, census, sweep, watermark`. A host that swaps writes its swap files to the same volume, so the watermark was paused exactly while the disk filled: a feedback loop (m16 swap 38 GB, m18 32 GB). Nothing reclaimed on its own below the soft watermark on those hosts.
   - Fix: schema `Shed.urgent: ["watermark"]`; `readyPeriodicTasksV1(shedding, diskShort)` keeps urgent tasks running while shedding when the volume is below the cache-image reserve (`cacheImageReserveBytesV1`, same floor the collect pressure relief uses); `createReadyShedV1` takes `diskShort`; wired in `runReadyV1` from the `.cache` volume facts. Test + Python oracle extended (`shortTasks`).

## Verified by
`repo test-file` `🚦️ready/🛟️shed/🧪️tests/🟦️.ts`: 4 pass (new test: short volume keeps watermark while shedding, other paused tasks stay paused, short without shedding changes nothing; compared with the independent Python reading).

## Not done
- Not type-checked/run in the wider ready suite (only the shed test ran). Wiring line in `🚦️ready/🟦️.ts` (import `cacheImageReserveBytesV1`, `diskShort`) is unrun.
- Not verified on a real worker: no install yet, no worker answered the collect requests. Swap itself (38 GB on m16) stays; reclaim only helps if the watermark's writers find ticket output/derivable caches. The fixed images (d 31.5, r 32, p 16 GiB, ...) are retired only when quiescent; on an always busy worker this still defers (see "oversize-image-remains"); a volume-scaled image budget for 16 GB/245 GiB workers would be the next structural step.
- m17/m18/m11 were not inspected beyond the collect request.
