# Round 8, fault 2: g1-m21 `existing-native-image-inactive`

## Cause
Stage `native`, step `build:source-admission` on m21 failed with `refused native-build.storage.existing-native-image-inactive {"directory":"/Users/ueli/.l/3f08/x/p"}` ("exists and is verified but is not mounted ... this operation only observes mounted images"). The existing-only openers (`openExistingNativePlatformImageV1`, `nativeStorageOperationsV1("mounted-image").openExisting`, `openPersistentNativeExistingImageV1`) observe attached images only. A detached parent image (after reboot or detach) was therefore refused on every run, while the "ordinary opener" the text points to was never called. The later "Original process admission closed" line is only its consequence.

## Fix (already in the tree, files written 20:19-20:21 today; verified here, not re-authored)
- `💾️storage/🧹️cleanup/🎛️command/🪫️unmounted/🟦️.ts` (+ schema): `decideNativeExistingOpenV1` (mounted -> use, inactive+remounting -> remount, absent -> refuse), typed refusal `refuseNativeExistingImageNotMountedV1`, `nativeExistingImageNotMountedStateV1` (reads the message key), and `openNativeExistingRemountingV1`: strict open; on a verified inactive backing it runs the maintenance open (which remounts under the existing custody rules), closes it, and the strict open then observes it attached. An absent image or any other refusal propagates unchanged.
- Wired in `🌐️platform/🟦️.ts` (both existing-image paths, `remountOptionsV1` drops the existing-only lease fence for the remount) and `🧹️cleanup/🎛️command/🟦️.ts` (`openPersistentNativeExistingImageRemountingV1`).
- Texts en/de: `storage.existing-native-image-inactive` / `-absent` in `📖️texts/🔣️.json`.

## Tests
`💾️storage/🧹️cleanup/🎛️command/🪫️unmounted/🧪️tests/🟦️.ts` with language-agnostic vectors `🔣️.json`, checked against an independent SQL oracle (bun:sqlite) and the schema (Ajv): 3 pass, 0 fail (pinned bun 1.4.2, explicit path).

## Not done
- No worker run: m21 runs older code and adopts the fix with the next promotion.
- Blocker g1-m21-6 ("log holds no cause line") not resolved: its summary does not match this fault text one to one (it is a different, older sighting class), and nothing was proven on the worker. Resolve after m21 passes native.
