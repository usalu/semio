# CAS (13 Dec 2026): the store volume grows on demand within the host floor

## Root cause
- The image `~/.cache/semio/cas.dmg` was created once at its declared 104.3 GiB (112 GB, `Protocol.capacityBytes`) and never resized. The filesystem inside really has 104 GiB (`diskutil`: container free 110 GB), so `df` Size 104Gi is true.
- macOS reports the free bytes of a mounted image as the host's free bytes less the part of the declared capacity the host does not back yet (the clamp the product documents in `🍎️image/🪫️relief`). Measured: with 54 GiB free on the host and only 31 GB of the image allocated, `statfs` said 0 free and 0 free inodes, `mkdir` failed with ENOSPC; a 3 minute later reading with 65 GiB host free said 13 GiB. Host free minus the unbacked declaration was 0.8 to 1.8 GiB at the time of flight 78, hence "1.05 GiB free, needs 1.5".
- Not a policy cap (ceiling 256 GiB), not a stale budget (the cap in force collapsed to its 1 GiB minimum only because the measured free was 0), not a sparse image that does not auto-grow (it is already larger than the host can back), not the warden.
- Why nothing grew it: the CAS volume had no lifecycle after creation. Build images have `🪜️growth` (grow and shrink detached, ledger, plan); the store volume (`🗄️cas/🧊️volume`) only had `ensureCasVolumeV1` (create and attach). The capacity door's recovery registry (`🧹️disk-recovery`) knew only `cas-lru`, which deletes cache objects and frees inner blocks the clamp does not offer. The earlier host-bound patch (`casHostBoundV1`) only stopped the cap from falling below the store; it did not give back usable room.

## Done (product)
- New `🗄️cas/🧊️volume/📐️sizing` (schema first: `🧬️schema/🔣️.json` Protocol, Action, Reason, 9 bilingual texts):
  - `casVolumeSizedBytesV1`, `casVolumeSizingV1`: pure. Target = held bytes + asked free room (max of the door need, 8 GiB, 25 percent of held), aligned to 1 GiB, at least 8 GiB, at most the declared 128 GiB and never above what the host can give above its floor (20 GiB kept, plus a 64 MiB initial extent). Clamped (inside free beyond `statfs` by more than 0.5 GiB) means shrink, unclamped and offering less than the larger of need and 8 GiB means grow, otherwise nothing; refusals say `host-short` or `at-cap`.
  - `sizeCasVolumeV1`: reads the volume (`diskutil` for held bytes because a clamp zeroes statfs), takes a pid lock next to the image, detaches without force (busy is `held`, nothing changes), `hdiutil resize` in place (content stays), attaches again and re-applies the event-log silence whatever happens (also after failure or cancellation). Progress lines in both languages, cancellation, `--dry-run`.
- `repo cache cas volume` now also sizes the volume (`--dry-run` reports only).
- The door: new registry writer `cas-volume` (priority 65, after the floor rows, before `cas-lru`, relief host, command `repo cache cas volume`) wired in `🔌️real`; the recovery loop calls it with the need of the command, so the volume grows at the capacity door before any cache object is deleted.
- Creation: a new image is born at the sized capacity (8 GiB at least, never more than the host can back) instead of the fixed 104 GiB, and grows on demand.

## Healed live
- 23:43: via `repo tools exec bun -- run T/cas-heal.ts` (the product function, detached without force, nothing held it, flight 78 had landed 23:23): 104.31 GiB shrunk to 10 GiB in place, mounted again. Now `df` 10240 MB size, 8.9 GiB available; `repo cache cas status`: cap in force 8.5 GiB, reserve 1.2 GiB, 12.8 percent used; `cas.dmg` allocation fell from 31 GB to 1.3 GB (host blocks returned). The store content stayed (2726 objects).
- The installed `repo` still runs the old code (the new `repo cache cas volume` prints no sizing line until the install), so growth beyond 10 GiB happens by the door only after the install; the 8.7 GiB free is far above the 1.5 GiB door need.

## Verified by
- `repo test-file .../🗄️cas/🧊️volume/📐️sizing/🧪️tests/🟦️.ts`: 17 pass, 0 fail. Contents: 904 fact vectors equal an independent Python oracle (`🐍️.py`, `vectors.json`); the g1-server numbers shrink to 9 GiB; grow, host-short, at-cap, enough; fake-port effects (shrink sequence detach, resize, attach; busy volume untouched and no force flag; attach after failed resize; cancellation; live and dead lock; dry run, unmounted, other platform; host short); registry row; a REAL `hdiutil`/`diskutil` run: image born at 64 MiB, grown in place to 8 GiB by `sizeCasVolumeV1`, object kept, event-log marker present (third-party validation).
- Existing: `🧊️volume/🧪️tests/🟦️.ts` 10/0, cas tests, disk-recovery `📥️need` 7/0; disk-recovery main 30/2 and image-slack failures are not from this change (the registry-command test I extended to allow `repo cache cas volume` now passes; the remaining 2 are `cargo-unit-hashes` row order and image-slack priority 95, present before).

## Not done
- No cargo, no typecheck of the whole product (new files only ran under bun).
- No automatic periodic shrink: a clamp reappearing without a door visit is healed by `repo cache cas volume` or the next door recovery.
- The remaining raw statfs/clamp logic of the build images is untouched (they have their own lifecycle).

INSTALL REQUEST (CAS): 🗄️cas/🧊️volume/🟦️.ts, 🗄️cas/🧊️volume/📐️sizing/* (🟦️.ts, 🧬️schema/🔣️.json, tests), 🗄️cas/⌨️command/🟦️.ts, 🌡️host-capacity/🧹️disk-recovery/{🟦️.ts,🧬️schema/🔣️.json,🔌️real/🟦️.ts,🧪️tests/🟦️.ts} (all under 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build).
