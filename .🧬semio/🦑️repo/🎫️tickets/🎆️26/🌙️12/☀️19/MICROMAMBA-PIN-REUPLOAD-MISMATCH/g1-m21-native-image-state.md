# g1-m21: native stage blocked by "Existing mounted Native image required" (ccda40d7)

Written 2026-12-19 after a reboot of g1-m21. Local state only; nothing here was replicated by design.

## State
- Joined as g1-m21, replica converged. Hostname now `semio-g1-m21`. worker-status installed (`KeepAlive` true). RustDesk id readable.
- `repo fleet why-not-ready g1-m21`: stage "native 1/6".
- `repo tools setup all` fails: `Existing mounted Native image required (reference ccda40d7)`; fault detail in `.cache/f/faults/ccda40d7.log` (its stack line number does not exist in the source file).
- `repo doctor` unavailable: the installed native launcher predates it; needs the native bootstrap this blocks.

## What happened to image `l`
1. After the reboot the five images under `.cache/b/*/fixed.dmg` were detached. `repo tools setup all` re-attaches them but refused `l`: its mount directory held 5 stray SQLite files (written while detached).
2. I moved `.cache/b/l/m` aside and ran `mkdir m`. That changed the directory inode; each `image.json` records `mountDirectory.ino` (l: 2048170). This may have caused the error.
3. I restored the original directory (inode 2048170, empty) after detaching `l`. The stray files are in the session scratchpad (`stray-l-data/data`), not deleted.
4. The error persisted after the restore, so the inode change was not the only cause. Before my move the error was different ("Refusing to write below .../l/m: the image is not mounted there").

## Open
- Root cause of ccda40d7 not found. It is raised right after boot-recovery in the cleanup command's existing-image open ("mounted", then "maintenance" fallback).
- Needs the fleet maintainer, or a build of the launcher that includes `repo doctor`.

## Update: concrete mismatch after the reboot
- Filesystem device number of `.cache/b` is now 16777229; every `.cache/b/*/image.json` still records `dev`/`mountDirectory.dev` 16777234 (files unchanged since 2026-12-18 08:33).
- The recorded `bootSession` (F43227E7-...) belongs to the previous boot. The inspector skips the boot heal (`readNativeBootSessionV1`/`healNativeProcessBootV1`) in `existingOnly:"mounted"` mode, and the cleanup command that raises ccda40d7 has no "maintenance" fallback (unlike `openExistingParentV1` in `partition/🟦️.ts`).
- Ancestry inode chains, backing file inode/size/nlink and mount-directory inode all still match, so the receipts are intact: the receipts only describe the previous boot.
- Suspected: a reboot recovery step that re-binds `image.json` to the new boot/device is not reached on this path. Not verified; no receipt was edited.

## Correction (2026-12-20): the failing image is a different one
- `repo fleet why-not-ready g1-m21` now reports: `refused native-build.storage.existing-native-image-inactive {"directory":"/Users/ueli/.l/3f08/x/p"}`.
- That is a 16 GiB native-build image (`fixed.dmg`, `image.json`, `custody.json`, empty `m/`), created 2026-12-19 03:57-03:58 during provisioning. It is not attached after the reboot (`hdiutil info` lists only the five `.cache/b` images). Its receipt records boot session D417479D-... and dev 16777229.
- The five `.cache/b` images are all mounted and are probably not the cause. The earlier theory (stale boot session/device in their receipts) is therefore withdrawn; no receipt was edited, and I am no longer asking to edit them.
- Open: the tool refuses to open this image in "existing mounted" mode, and `repo doctor` is unavailable. Attaching it by hand with hdiutil would bypass the tool's custody checks, so it was not done.
