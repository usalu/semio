# DSK: coherent disk policy of the mesh gate (14 Dec 2026)

## Done
All in `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/` (schema `🧬️schema/🔣️.json`, `🟨️.mjs`, `🟨️.d.mts`, tests `🧪️tests/🟦️.ts`).

1. One floor. `disk.imageFloorBytes` (16.1 GiB, below the 24 GiB gate floor) is deleted. The policy declares `reclaimTriggerMarginBytes` (4 GiB) and `reclaimTargetMarginBytes` (8 GiB); `meshReclaimV1(floor)` derives `trigger = floor + 4 GiB` and `target = floor + 8 GiB` from `disk.floorBytes` (or the floor a caller passes), so the reclaim threshold can never again sit below the gate floor. `collect` retires images (least recently written first; never held, open, nested-open, detach-refused or recently written ones) whenever free < trigger, until free >= target. The cheap tiers 1-4 also run until target. `reached` still means free >= floor. The unreachable blocked reason `above-image-floor` is removed from the schema (with trigger > floor it could never occur while not reached).
2. Stale worktree-cache is collectable (tier 6, `worktree-cache`), driven by the existing cache ledger (`⚡️caching/💾️storage/🧾️ledger/🔣️policy.json`, the policy `repo cache gc` sweeps by; its path is `disk.cacheLedger`), not a new eviction list. Only `native` areas of kind `tree` with a `collect` rule and `quiet` or `pid` custody are touched (scratch, command, semio, test-sandbox, boot-recovery). An entry goes only if nothing inside it was written within max(unusedAge, quiet), its pid owner is dead (entries without a pid in the name are kept, live pids kept), and for `mounts` guards it is no mounted volume. `lease` and `sqlite` custody, partitions/control (`b`, `f`), `unusedAgeMs: null`, and paths with `..` are never touched. Runs only below the trigger and only when the ledger is readable.
3. Census fix (honest numbers): the `worktree-cache` census excluded neither the image files nor `f`, so its 55.5 GiB on m12 double counted the 43.4 GiB of build images (and replica-state 2.6 GiB). `meshTreeSizeV1` skip now also covers files; worktree-cache skips images and `f`. The real remainder on m12 is probably around 10 GiB, not 55; the ledger trees are small by budget (<= 512 MiB each), so the images (43 GiB) are what frees m12.
4. Progress and cancel: each step appends a `step` line (bytes, files, free) to `<mesh>/collect.jsonl`, each removed ledger entry a `ledger-removed` line; `<mesh>/collect.cancel` (or `ports.cancelled`) ends the run between tiers, images and entries; result carries `cancelled: true`.

## Verified by
- `repo test-file` on the mesh tests: 31 pass, 0 fail (4 new: derivation law with no `imageFloorBytes`; image retirement between floor and trigger, stop at target, held and quiet images kept, no action at trigger; ledger trees: dead-pid/old removed, live pid, no-pid name, young, recent write inside, lease, sqlite, `b/`, `f/`, null-age, `../` kept; cancellation). Census test updated.
- `repo typecheck --no-importers` of the tests and `.d.mts`: 0 errors; 4 pre-existing declaration drifts (meshDaemonFactsV1, meshDiskPlanV1, meshDiskStuckV1, meshTreeSizeV1 not declared), not mine.
- Not run on a real m12 (no gate verb used; flight rules, and the sidecar change is not installed).

## Not done
- Not installed: workers run the old sidecar until the mesh sidecar (`🟨️.mjs`) is provisioned/adopted. After that, `collect` on m12 should retire its images down to 32 GiB free and make it liftable (>= 24 GiB).
- `lease`/`sqlite` custody trees are never collected here (cannot prove unheld without the repo binary); the unit-cache `repo cache gc` stays the owner of partition contents.
- Rust twin not involved (no floor in `🦀️.rs`).
