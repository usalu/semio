# 🎥️ Live camera in the World3d engagement pointer payload

## State: staged, nothing landed
`worldPointerDown/Move/Up` gain `camera: { position, target, up, projection: "perspective"|"orthographic" }`, read from the live camera. Auto-fit moves the camera without `setCamera`.

- Staged files and live base hashes: `~/.rb/work/runtime/new-camera/` (`BASES.sha256`; `absent` = new file). No source file in live was edited.
- TypeScript, schema, fixtures and Rust land together, after the Rust half compiled and its law passed.
- `camera` is **required** by the schema, so neither half may land alone.
- Shared contract: `🧫️fixtures/🎥️engagement-camera.json`, read by the TS law (`👆️engagement-pointer`, ajv and three.js as third-party checks) and the Rust law (`engagement_pointer_commands_carry_the_live_camera`, `🌍️world/🧲️cursors/🧪️tests/🔬️unit`).

## How
- React: `CameraRefBridge` remembers the orbit controls of the live camera (their `target`); `world3dPointerCamera` reads the pose. The move coalescer compares the camera too.
- wgpu: `WorldInteractionPlan::engagement_camera` captures the pose at plan time (the camera the point was picked with); publish writes it.
- Projection is the frustum family (`axonometric` and `oblique` read `orthographic`). The payload carries no field of view or zoom.

## Strict consumers
Only the engagement schema (`additionalProperties: false`) refused the field. The guests' decoders (bim, cad, process3d) already receive extra keys such as `surfaceId` and ignore them.

## Tests
- TS, run with `~/.rb/work/runtime/new-camera-harness/config.ts` (lays the staged files over live without writing; needs `SEMIO_VITEST_POLICY` and `SEMIO_TEST_LEVEL=long`): engagement pointer and schema laws green. All World3d suites: 115 tests live, 117 with the staged files; the same 14 files fail to load in both, because of imports of files that are missing in live (`📎️file-answer`, `🧩️block-list-interaction`, `🧪️input-kinds`, unrelated work in progress). The component suite that mounts `CameraRefBridge` is among them: rerun it before landing.
- Rust: **not compiled, not run** (no cargo). Crates: `semio-os-infinite-world-cursors`, then `semio-os-infinite-world-interaction` and `-model`.
- TypeScript typecheck: not run.

## Status: PAUSED by the coordinator
Staging in `~/.rb/work/runtime/new-camera` is complete and consistent; no source file in live holds any of it (base hashes matched live when checked).
TS laws passed with the overlay; Rust is uncompiled. On resume: compare `BASES.sha256`, compile and test Rust, rerun the component suite, land all halves together.
