# Disk Warden Shard Facade

During the retained Hub build, disk reports stopped after the 06:48 UTC sample because the public TypeScript shard entry re-exported the removed `giveBackNativeImageShardsV1` and its removed type. Bun rejects the module at import time even when the importing consumer never uses that member. The live maintenance owner already uses the authoritative `reclaimNativeImageShardsV1` implementation.

Removed the stale facade re-exports. Updated the obsolete shard test to exercise the current reclaim owner, including a failed per-image kick, retained lease cleanup and cancellation. A focused import test loads both the public facade and the exact `disk-watermark/🔌️real/🟦️.ts` module used by the warden, without starting either. The focused run passed 2 tests. A broader run passed 33 tests and failed two real-image integration cases because their `disk-image-utility create` subprocess returned undefined; those failures do not establish an image lifecycle result. Existing independent shard corpus oracles passed in that run.

The warden constructs its watermark once at startup. The shard entry now participates in its source digest, so a change to the entry triggers the existing successor protocol. Six managed tests passed with 41 assertions, including custody during handoff. Python and SQLite independently resolved the schema's shard entry and reproduced the exact new digest `1623df3f54cf6a0d`.

At 07:02 UTC the automatic successor published that digest and a fresh disk report from the same PID. Disk state was ok, with 28.5 GiB free on the host and 5.15 GiB free in the active Hub lane. Memory pressure was normal with 7,558 MiB available and zero swap-out. The retained Hub continued under its original owner. No manual restart or lease change was needed.

## Shard utility resolution

The two real-image failures also exposed a separate production regression: shard lifecycle passed the schema's `disk-image-utility` identifier directly to the process runner. The lifecycle now resolves the authored create and resize identifiers with `nativeImageProgramV1`, the existing interface that maps them to `/usr/bin/hdiutil`, including both sparse creation stretch and later in-place resizing. The fixture first reproduced the incorrect literal program and then passed with the resolved commands. The focused managed run passed 4 tests, including the two previously failing owned small scratch-image lifecycle tests, with 74 assertions. Before the run the host had 28.50 GiB free, above its approximately 22.83 GiB floor. No active build or warden was stopped.

The shard edit triggered another automatic handoff. At 07:13 UTC the successor was reporting both memory and disk under digest `db1f338f13bb43e4`. The disk report remained ok and showed 5.09 GiB free in the active Hub lane.
