# Dependency store wipe, second occurrence: root cause and fix — 2026-12-16

## Actor (proven for 22:08)
The mesh sidecar of the fleet entry, `mesh.mjs serve` (pid 83849, started 14:30, from `~/Library/Application Support/semio/fleet/mesh/mesh.mjs`), retired the dependency image through `meshRetireImagesV1` (`🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🧷️sidecars/🕸️mesh/🟨️.mjs`). It is not the product's cache gc, not `resetRepositoryCacheNamespaceV1` and not `retireStaleNativeStorageV1`, which is why the users guard of the first fix never ran.

Evidence:
- `~/Library/Application Support/semio/fleet/mesh/collect.jsonl`, written by that function itself:
  - `22:08:28` collect round starts, free 20.48 GiB, below the reclaim trigger of 28 GiB (floor 24 GiB plus 4 GiB margin).
  - `22:08:39.993` `d removing` ("Retiring build image d (14.11 GiB, last written 0 h ago); free space 20.48 GiB below the reclaim trigger 28 GiB"), `22:08:39.997` `d removed`, 15 150 284 800 bytes freed.
  - the same round then kept `l` ("process 5068, 11973, 25500, 65814, ... holds it"), `t`, `p`, `r` (written minutes ago).
- Unified log: `hdiutil info` (pid 41458) then `hdiutil detach` (pid 41459) at 22:08:29, one disk unmounted after 10 s, `disk eject` at 22:08:39.85, exactly one image. The state matches the code: `rmSync(fixed.dmg)`, `rmSync(image.json)`, `rmdirSync(m)` leave the empty directory `.cache/b/d` with mtime 22:08.
- The same collector removed other images today: `o` 19:03:16 and 20:04:53, `p` 19:03:16, `g` 21:06:31 (the empty `.cache/b/g` has mtime 21:06), and earlier `d` 2026-12-13 09:16 and 2026-12-15 13:44 (the "eviction actor unproven" of 12-13). The hourly cadence (:03 to :08) is the collector's.
- The sync that restored the store (`repo dependencies sync`, pid 65774/65814) waited behind holder pid 25500 for `native-fixed-image:.cache/b/o` for 13 940 s and only started at about 00:26; it did not detach `d` at 22:08.

## Why nothing stopped it
`meshRetireImagesV1` kept an image only when (1) its `fixed.dmg` mtime was younger than 15 min, (2) `lsof` showed a process with an open file on the mount, or (3) a plain detach was refused. A dependency store in use has none of these: nothing writes it, and the consumers are symlinks (`<checkout>/node_modules`, every package `node_modules`, the `node_modules` of every `~/.lv/o/<hash>/{s,c}/*` snapshot root), which hold no file open. Its "last written" time is simply the time of the last install. The notice text even claims "it is a cache and is rebuilt or fetched again", which is false for a store whose links dangle until `repo dependencies ensure` ran.

## 16:03
`collect.jsonl` has no row at 16:03 (the file runs from 2026-12-13 without gaps), so the 16:03 wipe is not proven to be the same path. It has the same cadence (`:03`) and the same shape (image directory emptied, mount ejected), and the entry gate was rewritten at 16:04, but the log that would tie it is absent. The first fix (users check in the reset funnel) was correct for the product paths and remains; it just does not cover this sidecar. Whatever else removes `.cache/b/<x>` is now only a hypothesis; the log at `~/Library/Application Support/semio/fleet/mesh/collect.jsonl` is the first place to look after any further wipe.

## Fix
- New `meshImageUsersV1(base,environment)`: everything that still resolves into an image, whether it is mounted or not: the `node_modules` link of the checkout and of every retained snapshot root (`<home>/.lv/o/*`, `<home>/.l/*`, `<checkout parent>/.l/*`, folders `s` and `c`) that points below the image, and, while mounted, the generations `m/j/<20 hex>`, `m/pointer/*.pointer.json`, `m/consumer/*.consumer.json` of its dependency store (every package link of the tree resolves through a generation).
- `meshRetireImagesV1` asks `ports.users(base)` before anything else happens to an image (before nested detaches, before the volume detach, before the `rmSync`). With users it keeps the image, reports the new state `in-use` with the bilingual notice `mesh.image-in-use` (count and first user), and never detaches it. A store is retired only by the product's own whole retirement, which declines the same way and, where legitimate (relink), swaps the link atomically before the retirement.
- Schema: notice `mesh.image-in-use`, state `in-use` in `CollectResult.images`. Types: `users?` port and `meshImageUsersV1` in `🟨️.d.mts`.
- Test (`🧪️tests/🟦️.ts`, "collect never retires or detaches a dependency store ..."): three images kept for root link, snapshot link and a generation (none detached, none removed, notices in both languages, schema valid), an unused image still retired and detached, all three retirable again once the links and the generation are gone; python3 `os.path.realpath` oracle for the link resolution. Run with the bun of the runtimes cache (copy of the file named `*.test.ts`, removed afterwards): 9 collect tests pass.

## Still open
- The running `mesh.mjs serve` (pid 83849, since 14:30) holds the old code in memory. Until it is restarted (the supervisor `mesh.sh serve` re-reads the source copy after a heal), any hour in which free space drops below 28 GiB retires the dependency image again. Free space is 42 GiB now (above the trigger), but a large install or build brings it below. Restart the mesh service (for example `repo fleet`/replica handover) before the next heavy run; I did not touch the process.
- Sealed copies of the old sidecar exist under `fleet/entry/gate/` and `fleet/entry/code/*/files/...`; they are replaced by the entry seal, not edited by hand.
- `retireStaleNativeStorageV1` still force-detaches without a users check (only below its own journal root and the `<parent>-<hash>` siblings, so it cannot reach `.cache/b/d`); unchanged.
