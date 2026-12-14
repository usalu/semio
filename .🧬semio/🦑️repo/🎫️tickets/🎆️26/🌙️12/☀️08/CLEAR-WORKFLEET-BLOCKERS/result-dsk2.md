# DSK2 (13 Dec 2026): workers below the hard disk floor retire their own build images

## Done
- Owner decision: the mesh gate verb `collect` (replica sidecar `🕸️mesh`), not the warden. It is the one path a retired/parked worker still serves (store requests are not answered there), the healer already triggers it (`collect-disk` action), and it already owns the tiered census and the typed `blocked` answer. The warden hard level stays as AUT-10 left it (`workerBuildCaches=false`): one owner, no second image remover.
- New tier 5 `build-images` (was census-only), `meshRetireImagesV1`: runs only when free space < `imageFloorBytes` (16.1 GiB, the warden hard level) and the collect floor (24 GiB) is not yet reached, after tiers 1-4. Oldest written image first (LRU by `fixed.dmg` mtime), stops as soon as the floor is reached.
- Never an image that: was written within `imageQuietMilliseconds` (15 min, a lease/grant holder is building into it), has a process with open files on its mount (`lsof`), or refuses a plain `hdiutil detach` (never forced; busy = held). An unreadable holder list counts as held. Removal = image file, `image.json`, empty mount dir (same set the native retirement removes; the owner recreates it).
- Bounded: whole collect `collectMilliseconds` (300 s); the loop ends between images when out of time (`timed-out`).
- Progress and cancellation: every step (removing, removed, held, quiet, failed) is appended with `en` and `de` text to `<mesh>/collect.jsonl`; `<mesh>/collect.cancel` newer than the run ends it between images (`cancelled`).
- Report: `CollectResult.images[]` (required): `name, bytes, freedBytes, state, notice{en,de}`; step `build-images` tier 5; `blocked` reasons `above-image-floor` / `image-held`; status census shows `build-images` with tier 5. The stuck help text (`mesh.disk-help-build-images`) no longer says a person must decide (en/de).
- Schema first: `🧬️schema/🔣️.json` (policy `imageFloorBytes`, `imageQuietMilliseconds`, `imageDetachMilliseconds`, 7 bilingual messages, `CollectResult.images`, new blocked reasons). Files: `🟨️.mjs`, `🟨️.d.mts`, `🧬️schema/🔣️.json`, `🧪️tests/🟦️.ts` (all under `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh`).

## Verified by
- Red first: 2 new tests failed (`images` undefined). Green: `repo test-file .../🕸️mesh/🧪️tests/🟦️.ts` 24 pass / 0 fail (flight 69 view ready 06:58, edits live).
- Tests: LRU order, held (open process) kept, mounted-idle image detached then removed, quiet image kept, stops at floor, nothing removed above the image floor (blocked `above-image-floor`), per-image bytes and both languages, `collect.jsonl` sequence, cancellation, spent budget, schema validation of `CollectResult`.
- Real `lsof -Fp -- <mount>` probed on this Mac (pid list on a mounted image; exit 1 and empty for nothing open).

## Not done
- Lease registry is not read: sqlite claims cannot be read from the plain-mjs gate; the guard is open files + quiet window + non-forced detach. A lease with no open file and an idle image older than 15 min would be retired (a cache; rebuilt or fetched).
- Not run against a real worker image (this Mac is above the floor; no real `hdiutil detach`/delete executed). Rust/Python twins: collect has none.
- Unrelated inconsistency left alone: schema `gateVersion` 6 vs `meshGateVersionV1` 7.

INSTALL REQUEST (DSK2): the 4 files above. They reach workers by replication of the shared worktree (flight), and take effect when the worker daemon restarts its mesh sidecar (gate copy `mesh.mjs` is refreshed by the daemon's provisioning, same gate version 7); the boot seal is not needed. Then `mesh.sh call g1-m06|m08|m15 collect` retires images until 24 GiB is free.
