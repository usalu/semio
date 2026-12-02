ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H379/stage (READY: repo land check passed all gates, run 2). Land FIRST, before every other stage: every lander afterwards builds its overlay as a clone on the data volume. Takes one landing alone (8 files).

# H379: land overlays on the device of the checkout (clones), never on the CAS volume

## Cause
H336 rev 4 pinned `SEMIO_LAND_VOLUME` (door, `pinLandVolumeV1`) so `landOverlayBaseV1` returned `~/.cache/semio/cas/l/<4hex>`: a different device (cas.dmg, disk48) than the checkout (data volume). `cp -cR`/`COPYFILE_FICLONE` cannot clone across devices, so each overlay was a full 10-11.5 GB copy on an 83 GiB volume: concurrent lands hit ENOSPC.

## Change (stage, 8 files, 1 delete)
- `land/🟦️.ts`: `landDeviceOfV1` (st_dev of the nearest existing ancestor), `landSameDeviceParentV1(root,candidates,deviceOf)` (first candidate on the checkout's device, else undefined; a cross-device candidate is refused), `landOverlayBaseV1` chooses the first of `~/.l`, `<checkout parent>/.l` on the checkout's device, else `~/.l` (plain copy, as before on Windows); policy variable `SEMIO_LAND_CACHE` still wins. No volume knowledge, no CAS import.
- Removed: `SEMIO_LAND_VOLUME`/`landEnvironment`/`landDirectory` (cas volume schema), `🗄️cas/🧊️volume/📌️pin` (deleted, with `observeCasVolumeMountV1`), the door line that pinned it, the two tests of it.
- Tests (land): new test "overlays sit on the device of the checkout...": injected devices (same-device parent chosen, cross-device refused, unknown device falls back, SEMIO_LAND_VOLUME now ignored, policy variable wins) plus the real fs (overlay base's parent equals checkout's device). Replaces the old CAS-volume test (which asserted the opposite and fails on the stage by design).
- Recovery: `land-overlays-cas` writer kept (disk-recovery, `repo cache gc`) only to reclaim what an old run left on the CAS volume; its and `land-overlays` bound texts (en/de) corrected. No migration script.
- Live-red fix folded in: `📸️snapshot/🔣️.json` `fullVerifyMinutes: 30` -> `fullVerifySeconds: 1800`. The peer edit of 12:39 (schema + `⏩️advance/🟦️.ts`) reads `incremental.fullVerifySeconds`, which the policy did not have: typecheck TS2339 for any stage that imports land (and at runtime `NaN` = never a full verify). A 3-way rebase makes it a no-op if a peer lands the same line first.

## Proof (all ran on the coordinator, load 40-57, overlay at /Users/ueli/.l-h379 via the policy variable because the live tool still pins the CAS volume)
- Overlay built as clones: data volume free space fell by 0.35 GiB for a 10.1 GB logical overlay (df before/after), st_dev of overlay = checkout (16777231), CAS = 16777325. Build 1.5-2 min at load 38.
- `repo land check` run 1 (7 files): stale bases ok, debug-lines, dangling-imports, limits passed; land tests 68/68 (incl. the new one), cas volume 8, disk-recovery 24, others green; typecheck FAILED only on the live-red above (snapshot advance TS2339, folded in now); suite-law FAILED by capacity-grant waits (>120 s at load 50, infrastructure, no test red); tests: door test "front door says what it works on at the declared cadence" failed in the overlay under load (timing, 120 ms window) and passes on live (rerun green) - unrelated to this stage (script.ts only lost its pin line).
- Run 2 (8 files, with the policy fix): see the end of this file.
- fseventsd: could not read the event store (root-only). Proxy: the clone creates the same number of directory entries as a copy (about 240k inodes, see `df -i`), but no data blocks, and the data volume has no event-log silencing; cas.dmg keeps its `no_log` for the content store. Measured: not fseventsd counts but data written (0.35 GiB vs 10.1 GB) and build time.

## Cleanup done
- Overlays on the CAS volume: only H285's (owner pid 39206 alive, building) and nothing else left; I removed nothing of others. Reclaim of stale ones is the existing `land-overlays-cas` writer after the stage lands.
- My own overlay /Users/ueli/.l-h379 is removed when the run ends.

## Open
- Until this lands the live tool still places overlays on the CAS volume: other landers can use `SEMIO_LAND_CACHE=$HOME/.l` (clone on the data volume) as a one-run workaround, e.g. `SEMIO_LAND_CACHE=$HOME/.l-<lane> repo land ...`.
- CAS volume itself is 97 % full (79 of 83 GiB): not overlays only; `repo cache gc` / cas cap is the owner.

## Run 2 (8 files incl. policy fix), log /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H379/logs/check2.txt
`repo land check` (coordinator, load 52-57, overlay clone via SEMIO_LAND_CACHE): All gates passed for 8 file(s) in area(s) cas, door, host-capacity, land, snapshot; nothing was applied. typecheck passed (298 s), suite-law passed (414 s), tests passed (239 s: land 68/68, door 9/9, cas volume, disk-recovery 24), limits, dangling-imports, debug-lines passed. The door timing failure of run 1 was a load flake (green here and on live).
