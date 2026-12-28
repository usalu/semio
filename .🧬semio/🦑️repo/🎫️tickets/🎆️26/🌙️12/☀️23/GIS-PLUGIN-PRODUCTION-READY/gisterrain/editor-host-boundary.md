# Terrain editor host-test boundary

The contour command now owns its incremental generator and algorithm tests in `🎮️commands/📉️contours/📦️packages/🦀️rust`. The editor retains the typed retained-work adapter and delegates generation, progress and completion to that command. The new package selector is `semio-s-artifact-gis-gisterrain-contour-commands`.

The mounted contour, grading and grid tests, overlay and exaggeration contracts, and public editor declaration tests now run in the editor’s `command-contracts` Cargo integration target. Private geometry and raster tests remain with their implementations. Existing language-neutral fixtures and third-party oracle coverage remain in place.

`repo limits` measured the editor library test closure at 3,984 lines and 238,558 bytes across 25 files, within the 4,000-line and 262,144-byte host ceilings. The margin is 16 lines. The contour crate and checked workspace locks reported no over-limit rows. New source paths are below 256 characters. Production and host test compilation are pending the shared build governor.

Static audit: the command crate declares the derive macro’s `semio-framework-dsl-record` and `semio-framework-value` dependencies, both contour fixture paths resolve from its manifest, and the moved integration cases use the public editor command, snapshot and mounted context interfaces. The 14 original test cases remain: four private contour algorithm cases in the contour library and ten public or mounted cases in `command-contracts`. New absolute paths are at most 164 Unicode characters and 231 UTF-8 bytes. The terrain and Hub lock rows were updated. Compilation and execution remain pending the shared governor.
