# Plan: bring the cache images under the 32 GiB unmap limit (not executed)

## Why

macOS returns freed blocks of a mounted APFS image to the host only for containers of at most 2^35 bytes (34.36 GB). `cache gc` measured it: 34.36 GB works, 35.43 GB never does. Two images are above it, so everything deleted inside them stays allocated on the host forever:

| Image | Logical size | Host allocation now | Used inside | Host space that comes back if it is born again |
| --- | --- | --- | --- | --- |
| `.cache/b/r/fixed.dmg` (rust) | 59.05 GB | about 31 GB | about 13 to 16 GB | about 15 to 18 GB after the new image has refilled (the whole file is removed) |
| `.cache/b/d/fixed.dmg` (dependencies) | 38.65 GB | about 20 GB | about 16.5 GB | about 3 GB, 20 GB while it is empty |

The policy already forbids them (`maximumImageBytes` = 34359738368, `🔣️policy.json` gives `dependencies` 32 GiB and `rust` an `imageShards` layout: `u/l/*`, `u/sealed`, `u/w`, `cargo`, `components`). They were born on 14 November, before the cap. No code change is needed: `repo cache gc` has `retireOversizeImagesV1` (retire the image whole, the next opener births it again within the limit, rust through shards). It refuses today for two reasons the gc itself printed:

1. rust: "not retired, relaid out, detached or refreshed while a compiler runs below it".
2. dependencies: "Oversize image dependencies kept: a live link of the checkout points into it".

## Preconditions (all must hold)

- No cargo, nx, test or build command runs (`repo leases status`, `repo capacity status` show no grant; no `bun ... cargo` or `rustc` process). The prototype cohort build and the editor and repo-cli tests must be finished or parked: retiring rust drops all warm lanes, so the next builds are cold (a component batch learned at 5 to 6 GiB and 30 to 60 minutes).
- Host free space is at least what the new images need to start: `hostFreeReservePercent` of the shard rule (66 % for rust) of the declared envelope. The retirement itself frees space first, so this holds once the old file is removed; the new images start sparse.
- `~/semio-setup` is untouched (user's setup archive); nothing below deletes anything outside `.cache/b`.

## Steps

1. Announce the window and wait for the queue to drain: `repo capacity status`, `repo leases status`, `repo scheduler status`.
2. Dry run: `repo cache gc --dry-run` must print "Would retire the oversize image rust ..." and, if links exist, which one keeps dependencies.
3. dependencies: the workspace links (`node_modules` and similar) point into the image. Remove them with the repo's own command (`repo dependencies sync` recreates them after the rebirth), then run step 4. If the dry run still names a live link, find it with `lsof +D .cache/b/d/m` and `find . -lname '*/.cache/b/d/*'` and stop the owner first.
4. Retire: `repo cache gc` (foreground, nothing running). It dismantles the shards of rust (`dismantleRepositoryPartitionShardsIfQuiescentV1`), removes `r/fixed.dmg` and `d/fixed.dmg`, and the next opener births them again at policy size. `repo cache gc` prints "Retired the oversize image ..." for each.
5. Rebirth and verify: `repo dependencies sync` (re-downloads about 16 GB; needs the network), then one small `repo cargo` command to birth rust with its shards; `repo cache status` must list rust and dependencies with image sizes of at most 32 GiB, and `repo cache gc --idle` must no longer print the "did not give back" message for them.
6. Measure: `df` on `/System/Volumes/Data` before and after; expect +15 to +30 GB on the host while the new images are young.

## Risks and rollbacks

- The rust image holds unit-cache lanes and the cargo store: rebuilding them costs hours of compile time on this 16 GiB machine. Do it when no critical build is pending, or after the fleet cache has uploaded (`fleet-upload` runs as `unit-cache fleet-upload`), so cold units can be restored instead of rebuilt.
- Interrupted retirement leaves either the old image or no image; both are valid states for the next opener (the repo's relayout keeps `.relayout-*` asides and resumes).
- Nothing in this plan edits policy; if the 32 GiB cap is raised again the same problem returns.
