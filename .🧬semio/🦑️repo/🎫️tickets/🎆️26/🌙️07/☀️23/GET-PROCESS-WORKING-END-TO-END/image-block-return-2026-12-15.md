# Cache images never return freed blocks (2026-12-15)

## How images are made (unchanged)
- Birth: `hdiutil create -size 64m -format UDRW -nospotlight -fs "Case-sensitive APFS" -srcfolder seed`, then `hdiutil resize` to the declared size (`image/silence`, `image/sparse`). Plain UDRW, no trim/compact step anywhere except the kick and the exclusive reclaim cycle.
- Attach: `diskutil image attach --nobrowse --mountOptions owners --mountPoint`; the fallback is the legacy `hdiutil attach`.

## Measurements (Darwin 27.2, scratch images, write 1-2 GiB, delete, sync, host `du`)
| combination | returned? |
|---|---|
| UDRW, `hdiutil attach` (legacy) | never: not live, not on detach, not by sibling-volume kick |
| UDRW, `diskutil image attach` | only when a volume of the container unmounts (detach/eject, or the sibling-volume kick); not while idle for 45 s; `mount -u`, `fsck_apfs -l` do nothing |
| SPARSE / SPARSEBUNDLE | only `hdiutil compact` while detached (EAGAIN while attached); legacy attach never trims |
| ASIF (`diskutil image attach`) | never (live, nor on eject) |
| size | kick works at 30, 31 and 36 GiB (above 2^35): the 2^35 belief is stale on this macOS |

Conclusion: no format change. UDRW + `diskutil image attach` + the existing sibling-volume kick is the right stack.

## Root cause
The device of a `hdiutil attach` image has no `SolidState` (`diskutil info -plist <mount>`), so it drops every unmap. Live now: `.cache/b/r/m` (disk5) has no SolidState while d/p/g/t/l/o have `true`. The coordinator's `recreate-rust-image.sh` attaches with `hdiutil attach` (and creates with `-layout GPTSPUD`, which breaks `diskutil image attach --mountPoint`), so each recreate re-creates the leak. The kick then wasted a 256 MiB canary and backed off for 1 h.

## Fix
- `image/kick` schema+code: `nativeImageUnmapCapableV1`, `NativeImageLegacyAttachErrorV1` (bilingual, raised in `ensure` before any volume or canary), `nativeImageGiveBackPlanV1` (pure: kick / reattach / not-due / backed-off / held / unmeasured), `nativeImageMountUnmapCapableV1`; protocol `giveBack.triggers` = gc, retirement, birth-short.
- `image/shard`: `giveBackNativeImageShardsV1` (plan, per-image lease, sums returned bytes); row status `legacy-attach`.
- `maintenance` refusal `kick-legacy-attach` (reset schema enum, text, test): the exclusive cycle (`repo cache gc`, detach + `diskutil image attach`) repairs it once idle.
- Lane pool `pool/image`: `giveBack` port (real: home + live shards); called on lane birth short of host space (before idle lanes are retired and before waiting), after a lane image retirement, and after `unit-cache gc`.
- Task 3 (`want`): `laneSizesV1` sized lanes from the all-time peak, which counts Cargo incremental sessions (peaks 21-30 GB vs settled 5-16 GB, incremental default off). It now uses the settled size (peak minus incremental) while incremental is off; `reportLaneFullV1` records the full-image need as peak and settled, so a proven need still sizes the next birth.

## Tests (all pass via `repo test-file`)
- kick tests 15 (corpus: unmap + plan with Python oracle, legacy script), plus opt-in `SEMIO_IMAGE_INTEGRATION=1` macOS test (36 GiB scratch UDRW: hdiutil-attached is refused and leaks, diskutil-attached kick returns): 16 pass.
- shard tests 34, lane image tests 29 (three triggers, settled sizing), kick-refusal 3.
- `repo typecheck`: my files clean; one unrelated error: `unit-cache/script.ts` imports a missing `processAliveV1` (not mine).

## For the coordinator
In `recreate-rust-image.sh` attach with `diskutil image attach --nobrowse --mountOptions owners --mountPoint $M $I/fixed.dmg` (not `hdiutil attach`), create without `-layout GPTSPUD` (create 64m, then `hdiutil resize` in steps). Right now r is legacy-attached: re-attach through diskutil once it is idle.
