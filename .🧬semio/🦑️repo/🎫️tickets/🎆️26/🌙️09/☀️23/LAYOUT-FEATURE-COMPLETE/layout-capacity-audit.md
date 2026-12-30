# Layout native-build capacity audit

Read-only snapshot while `20261227T023624525Z-85257-dqq1nl` is running.

## Protected work

- Current run: `repo run-record show 20261227T023624525Z-85257-dqq1nl --json` reports `state=running`, command `stage-layout-catalog.ts publish-layout-release-component`.
- Preserve the verified `104db658885a` / 23:58 Pages baseline and current `0f41a26f0644` source/build lineage. Do not touch the active unit-cache root `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u`.
- `repo capacity status` reports only 3,552 MB available and tight memory pressure; the native run's ~4.3 GiB free is below/near the 4 GiB admission watermark. No reclaim was performed.

## Repository-owned safe reclaim candidates

`repo cache status --json` is the authoritative read-only inventory. It reports these reclaimable amounts, subject to the cache owner deciding and rechecking after the active run settles:

- dependencies partition: `3,609,268,224` bytes (~3.36 GiB) reclaimable; cache path `.cache/b/d`.
- products partition: `701,009,920` bytes (~668 MiB) reclaimable; cache path `.cache/b/p`.
- graph partition: `75,792,384` bytes (~72 MiB) reclaimable; cache path `.cache/b/g`.
- tools partition: `28,520,448` bytes (~27 MiB) reclaimable; cache path `.cache/b/t`.
- diagnostics: `11,542,528` bytes (~11 MiB) reclaimable; cache path `.cache/b/o`.
- leases: `3,756,032` bytes (~3.6 MiB) reclaimable; cache path `.cache/b/l`.

The report's machine section shows ~4.79 GiB total evictable, with no blocked bytes. These are cache-manager candidates, not manual-delete targets. The current `.l/.../m/u` unit cache is explicitly excluded because it belongs to the active native build.

## Settled/superseded Layout evidence

Useful settled run IDs already recorded in `pages-release.md` include `20261226T231741590Z-47523-jg1w7i` (successful 2,017-module/2,457-transform release; prior Vite attempts measured 4,162/4,629/3,591 MiB and were stopped), `20261226T232457217Z-81184-7hl47j` (successful 2,457-module build under 2,560 MiB Node heap), and `20261226T234922977Z-99804-jjmnjj` (217-file Pages installation, 70,629,171 bytes). The superseded fleet attempt `wtajoyN` was explicitly retired in `20261226T225314431Z-32522-n60do8`, restoring 4,357 MiB; preserve the final 104db658885a baseline rather than reclaiming its evidence.

## Exact read-only commands

```text
repo capacity status
repo cache status --json
repo run-record show 20261227T023624525Z-85257-dqq1nl --json
```

No files, caches, leases, or run artifacts were removed.
