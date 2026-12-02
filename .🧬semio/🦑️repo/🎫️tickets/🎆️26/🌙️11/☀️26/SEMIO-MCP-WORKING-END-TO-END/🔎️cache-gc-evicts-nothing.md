# Why `repo cache gc` evicts nothing at 15.63 GiB over quota

## Findings

1. "Removed 0 entries" is only the ledger phase. `collectCacheV1` in `cache-gc/🏃️runner` removes loose areas (tree and control) and delegates image partitions (graph, dependencies, tools, nx, cargo) to their owners. The "N to evict" lines come from `planMachineBudgetV1`. For an image partition `evictableBytes` is null, so the plan counts everything as evictable and reports "0 B kept by holders or owners". That report is advisory. Nothing executes the 7.50 GiB (dependencies) and 6.17 GiB (graph) evictions.
2. Owners report their own bounds, not the machine quota. Graph said 443 MiB against a 1 GiB limit, so there was nothing to reclaim. `cargo`, `nx-tooling` and `tests` likewise. The rest of the 7.41 GiB graph image is live generations (`build-graph-state`, held by processes 75999 and 49167).
3. The dependencies image (10.43 GiB) holds six live per-scope generations (`d/m/j/*`, about 1.5 GiB each). Every one is the current pointer of a scope, so the unpinned-generation collector correctly keeps all of them. They are near copies of each other: 4.04 of the 5.23 GiB held in files of at least 1 MiB repeat across generations by size and path. Policy declared dedupe places for bazel-outputs, bazel-workspaces, vite and tools only, never for dependencies, so nothing cloned them.
4. Images are fixed sparse `fixed.dmg` files. Evicting inside returns host space only through the image reclaim (`reclaimImageIfQuiescentV1`, detach and attach through the UNMAP-capable stack, run by `reclaimImages` after the ledger phase). That needs the exclusive image lease and, under host pressure, a drain of running commands (`pressureDrain`). Host allocation was already about equal to the bytes in use (du of the dmgs: d 13G, g 7.4G, r 8.4G, t 2.8G; `ls` "total" counts 512-byte blocks), so only in-image eviction can return space.
5. After the ledger summary the command went silent for more than 1000 s. It sat in `collectDependencies` and `reclaimImages`, behind shared holders of the images (`p` by the two MCP launchers 44835 and 43888, `t` and graph by 49167 and 75999) and the pressure drain. Nothing was force-detached.
6. Caveat: loose caches were not tightened ("access times on its volume do not advance"), a deliberate safety rule.

## Root cause

Under host pressure the machine plan names over-quota image partitions, but the only real lever for the largest, the dependencies image, was never declared: no dedupe place existed for it, and `gc` never ran dedupe at all (only the separate `repo cache dedupe`).

## Fix

- `🎚️machine/🔣️policy.json`: new dedupe place `dependency-generations` (partition dependencies, directory `j`).
- `cache-gc/⌨️command/🟦️.ts`: new pure `cacheDedupePressedV1(machine,policy)`. A whole `gc` (no `--area`, lease directory present) now runs the dedupe places after the ledger phase when a store with a declared dedupe place is over its quota. Dry runs only plan. A failed dedupe makes the exit code 1. The freed blocks then reach the host through the existing `reclaimImages` pass.
- Test in `cache-gc/🧪️tests/🟦️.ts`: policy declares the place, the decision is true only for an over-quota store with a place, and false for no plan and for no matching place.

## Not changed

The over-optimistic "0 B kept by holders or owners" for image partitions, and the owner-bounded graph reclaim. Both need an owner-side eviction contract and are a separate ticket.
