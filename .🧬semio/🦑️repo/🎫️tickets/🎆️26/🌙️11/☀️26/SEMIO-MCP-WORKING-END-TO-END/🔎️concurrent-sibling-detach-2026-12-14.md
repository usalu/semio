# Concurrent run detached a sibling image another run still used (2026-12-14)

## Cause
- The failing command `hdiutil detach /dev/disk14` (`couldn't unmount disk15 - Resource busy`) comes from `recoverNativeImageStrandedV1` (`storage/🍎️image/🏚️stranded`), called by `inspectPersistentReceiver` (`🧹️cleanup/🎛️command`). It treats an image that the kernel lists attached but without a mount at the canonical root (or at a foreign mount) as stranded and detaches the device.
- A concurrent run mid-attach of the same funded sibling image (`.cache/b/n-<hash>/fixed.dmg`) looks exactly like that state. The detach of the other run's live image is correctly refused as busy, but the refusal was turned at once into a build failure (`image-unmounted` / `image-stranded`).

## Fix
- `recoverNativeImageStrandedV1`: a busy refusal (`nativeImageDetachBusyV1`, hdiutil 16 / umount 32 / texts) is now a deferred release: wait the declared detach back-off (`NATIVE_IMAGE_DETACH_POLICY_V1`, 24 attempts), re-read the kernel inventory (and retry the remount) each time, end with `undefined` as soon as the holder finished its attach at the canonical mount. Only a device busy through all attempts, or any non-busy failure, refuses (same bilingual texts). Never forced.
- Port gained required `sleep`; the cleanup command passes the cancellable `nativeImageDetachSleepV1` bound to the lease control (cancellation ends the wait).

## Tests (`🏚️stranded/🧪️tests/🟦️.ts`, 9 pass)
- busy then the holder mounts at root: no failure, 2 detaches, waits 500/1000 ms; busy then free: detached on 4th attempt; busy throughout: one refusal after 24 attempts; other failure: refused after 1 attempt. Existing tests adapted with a no-op sleep.

## Not touched
- Running pid 84715 and `/dev/disk14` were left alone; no builds run.
