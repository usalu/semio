# Storage audit

At 14:35 UTC on 2026-12-26 the host filesystem had 9.03 GiB free; the mounted /Volumes/semio-store had 34.22 GiB free. The latter is a potential separate build volume, but no supported repository routing or available admission has been established. It contains fleet handoffs, rescue directories and active-looking temporary fetches; preserve its contents.

`repo cache status` reports the dependencies image uses 3.74 GiB internally while its host allocation is 16.33 GiB, with 12.59 GiB described as host-level reclaimable when idle. Products has 461.20 MiB similarly reclaimable. These are potential allocations, not guaranteed freed bytes: image ownership and idle checks apply. The read-only `repo cache gc --idle --dry-run --reclaim=16GiB --within=20` reported 28.8 MiB stale compiler hashes, protected an active compiler lane and declined the maintenance phase for insufficient capacity. No safe 8 GiB collection was established.

The fleet workers report listed g1-m02 and g1-m11 ready with 24.95 and 29.67 GiB free respectively, but their fleet-host stages are held for unsettled macOS grants; g1-m21 was similarly held. g1-m07 withheld cargo and run. The report was incomplete, so no immediately dispatchable worker was established.

A read-only filesystem walk reported 51.66 GiB summed allocated blocks and 1,094,609 entries under /private/tmp/claude-501/flowapp, and 26.42 GiB and 978,287 entries under formsapp. Each had a latest observed mtime of 14:33:39 UTC today. Their .exit and .attempts files document a failed attempt on December 19 but do not establish present inactivity. The walk can cross mounted directories, count hard links repeatedly and count APFS shared blocks, so those figures are not measurements of reclaimable disk. Preserve both copies and their nested caches pending owner and mount/clone custody checks. forms-site-proof and s had 86.9 and 198.1 MiB respectively by the same accounting.

No file or cache was deleted.

## Follow-up at 14:47 UTC

Host allocated blocks for the dependency, products and tools image files were 16.33, 3.60 and 0.93 GiB respectively; the dependency image was modified at 14:44 UTC. The owner-managed idle collection had failed, so these images are not safe manual deletion candidates. Deep cache status reported source snapshots at least 55.21 GiB by its own accounting and fleet-state about 5.7 GiB retained by fleet. Clone sharing means snapshot size does not establish host reclaim. The supported `repo cache gc --dry-run --area=source-snapshots --reclaim=8GiB --language=en` selected zero entries and zero bytes. No safe 3–8 GiB reclaim was established.

## Follow-up at 16:05 UTC

`/Volumes/semio-store` reported 44,710,686,720 available bytes on filesystem type 2, separate from the host filesystem type 26 with 6,196,228,096 bytes available. Earlier mount evidence identifies it as fleet NFS; it is not established local compiler capacity. Machine-state routing recognizes `SEMIO_MACHINE_STATE_DIRECTORY`, but no supported migration or compiler admission onto this volume was established. Dependency image reports 13.14 GiB theoretically host-reclaimable, but prior targeted idle dry run declined maintenance capacity and does not prove eligibility. No build, cleanup or mount change was made.

## Per-run routing review

`SEMIO_MACHINE_STATE_DIRECTORY` routes machine state broadly; it is not a products-only per-run store. Darwin Rust partition placement is constrained to `$HOME/.sr/<state-hash>/m/r` by `⚡️caching/💾️storage/🔒️enforcement/📦️budget/📂️paths/🧬️placement.json`. `SEMIO_LAND_CACHE` selects the checkout-snapshot short base rather than an admitted products store. Lane birth applies measured host free bytes, watermark, reserve and learned need (`🦀️cargo/🗃️unit-cache/🧵️lane/🏊️pool/📍️placement/🟦️.ts`); `--minimum-lane-free` is a minimum, not an admission bypass. No supported per-run products/operation relocation plus NFS-specific admission was established, so no command is proposed. No build was started.
