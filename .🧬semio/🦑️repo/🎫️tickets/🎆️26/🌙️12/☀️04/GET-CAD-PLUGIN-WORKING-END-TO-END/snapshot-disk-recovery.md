# Snapshot Disk Recovery

The authored disk watermark floor declares the overlay by id alone; its backing and mount belong to the checkout overlay policy. The source-snapshot collector treated every row as an inline template and called `replace` on the overlay's absent `mount`. It now uses the existing validated floor policy and `diskFloorSparseImagesV1`, the same owner used by the watermark controller.

A neutral fixture and isolated collector test check the resolved roster with Ajv and SQLite, reproduce the old direct mapper's throw, and exercise the real collector on an empty temporary snapshot base. Run `20261216T105205411Z-51606-s7h8vg` passed one test and nine assertions. The pre-existing same-volume pruning test failed before the fix (`20261216T105059589Z-50649-r9xjqu`) and after it (`20261216T105113611Z-50831-f68bso`), expecting one byte of relief but observing none; after the fix the collector step reported no exception. The pruning expectation remains unresolved. No real cache collection was run.

Changed live source `🏗️build/🌡️host-capacity/🧹️disk-recovery/🔌️real/🟦️.ts`, existing tests `🧪️tests/🟦️.ts`, and fixture `🧪️tests/🪞️hosted-images.json`.

## Explicit home and isolated pruning

The zero-relief fixture used a temporary `context.home`, but `snapshotBaseV1` silently resolved the real process home; on this macOS host it placed the test lane on the real overlay volume, whereas the hosted-image resolver searched below the temporary home. The backing classification therefore returned none. This is also a real mismatch for any caller supplying an explicit home distinct from the process home. `snapshotBaseV1` now accepts an optional home and the disk recovery owner supplies its existing `context.home`. The isolated fixture supplies the same home and includes three newer lanes, so the hosted-volume retention rule has a meaningful oldest candidate. The existing actual collector test was red (`20261216T105334961Z-53086-mbpom7`) and both focused snapshot tests passed with 34 assertions (`20261216T105411212Z-53720-yi8gx7`), including preservation of the held and base lanes. The added live owner is `🏗️build/📸️snapshot/🪨️lane-store/🟦️.ts`.

The declared local command is `repo cache gc --area=source-snapshots --dry-run`, but it is not an exact preview of the pressure collector's eligible lanes: that collector returns immediately for dry-run, and inode pruning is also disabled during dry-run. No exact eligible-lane preview was established; no live collection was run.
