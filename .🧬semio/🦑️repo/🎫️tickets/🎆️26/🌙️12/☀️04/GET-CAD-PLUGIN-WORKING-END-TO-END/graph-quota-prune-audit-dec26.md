# Graph quota and prune route audit (2026-12-26)

## Finding

No supported repo CLI command resizes or force-prunes the graph image. `repo --help` lists graph invalidation and cache operations, while `repo cache --help` exposes only status, gc, verify, dedupe, cas, and clear. The `cache gc` contract preserves held, recent, and pressure-pinned entries. The coordinator's dry run for `repo cache gc --area=graph --reclaim=1GiB` found no eligible ordinary target; all six graph selections were pinned, planned, or recent and the optional-cache reclaimable total was 63 MiB.

The graph partition is fixed at 6 GiB in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/🔣️policy.json` (`capacityBytes: 6442450944`, `maximumLogicalBytes: 6441402368`). The read-side owner in `.../budget/📥️opening/🏪️store/🔒️custody/budget.rs` reads the existing `image.json.maximumPhysicalBytes` receipt and constructs `RepositoryBudget::for_existing_partitions`; a `--budget` argument is not a write to that receipt or a partition resize.

`repo cache gc` is the supported owner pruning mechanism, but its protection rules correctly leave the current graph entries intact. `repo cache verify --deep` only verifies indexed hashes; it does not reclaim or resize. `repo reset` invalidates graph/tool state and is not a safe substitute for clearing protected generations during an active release. Avoid editing `image.json` or deleting graph files directly.

## Safe next step

The blocker remains until normal graph retention makes an entry eligible for `repo cache gc --area=graph`, or the graph partition owner gets an explicit governed reset/recreation path after all graph leases and the active release are quiescent. The authored policy currently says 6 GiB, so an increased quota would also need an intentional policy change and a new image receipt through its owner lifecycle. No supported operator-facing resize command was found.

No cache mutation, partition reset, or build was run for this audit.
