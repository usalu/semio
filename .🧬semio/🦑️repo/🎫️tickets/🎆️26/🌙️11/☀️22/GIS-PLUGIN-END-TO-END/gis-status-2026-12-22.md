# GIS end-to-end status, 2026-12-21/22

## Working
- The live `semio` MCP lists 76 GIS capabilities (Map editor and viewer, Terrain editor, inference, I/O, compose).
- `artifact_create` works for `s.gis.gismap` (31,499 bytes) and `s.gis.gisterrain` (3,138 bytes).
- Disposable smoke (`verify-native-gis-mcp-catalog.mjs --smoke`, log `🗑️generated/gis-smoke-1222b.log`): a fresh server with 29 tools found both kinds. Map and Terrain then passed create, open, snapshot (canonical pair digest) and validate.
- `repo ./📜️script.ts dev mcp build os --model gis` rebuilt and staged the GIS WebAssembly component: 254 units compiled, 794 reused, no failures. The stale Map operation traits of 2026-12-21 04:24 are resolved on current source.
- All 11 light GIS test files pass ([sweep](gis-light-test-sweep-2026-12-21.md)).

## Not yet working
- Editor commands through MCP (`action_invoke`) exceed the document-load wall budget:
  - Map `addFeature`: 5416/5426 units in 210 s.
  - Terrain `setExaggeration`: about 2e9 fuel in one poll.
  - Cause: unoptimised host bookkeeping crates ([analysis](gis-document-load-budget.md)). The fix (opt-level 3 rows) is in source, but the host binary is not yet rebuilt.
- Rebuilding the host (`dev mcp build os`) and GIS2D component passes are refused for compiler image space. The funded compiler child is 12 GiB, and fleet checks keep lane `pacf561` (3.8 GiB) locked. See [home image capacity](home-image-capacity.md); the rebirth is in progress in [compiler child rebirth](compiler-child-rebirth.md).
- Browser verdicts for GIS2D, GIS3D and the signed Hub shell are pending on the same storage limit.

## Fixes made this session
- [Bounded MCP instance discard](mcp-instance-discard-bounded.md): a wedged guest close no longer freezes the server. Not yet compiled.
- [Capacity head-of-line](capacity-head-of-line.md): a blocked head past its wait limit no longer stalls the whole queue. TypeScript tests pass; the Rust mirror is not compiled.
- [Descriptor-emitter lock order](descriptor-emitter-lock-order.md): the emitter singleton is taken before any storage mapping, so two GIS builds can run side by side.
- [Native build storage reclaim ladder](native-build-storage-reclaim.md): reconcile, retire stale runs, reclaim, grow, then refuse with the reasons. Tests pass.
- [Compiler child sizing](home-image-capacity.md): a new child is quoted up to the base size plus 6 GiB.
- [Host poll structural audit](host-poll-structural-cost.md): no quadratic path found; two small edits.
- Smoke harness:
  - [Edit phase](native-gis-edit-smoke.mjs) commits Map addFeature after inference and Terrain setExaggeration, then proves the body changed and still validates.
  - Updated to the `contentStamp` contract; `action_invoke` gets the long timeout.
  - 23 harness tests pass.
- Blockers reported: `g1-m07-558` (capacity head-of-line), `g1-m07-586` (graph service hang).
- Resource recovery:
  - Activity Monitor held 6.4 GB; it was quit.
  - The idle graph service was stopped.
  - The oversized and the one-job cargo test runs were stopped.
  - Three ended component runs were deleted.

## Handoff, 2026-12-22 ~02:15 CET (halted for a Claude Code restart)
- The host build `repo ./📜️script.ts dev mcp build os` is still running in the background (log `🗑️generated/os-mcp-hostbuild-1222b.log`). It started once lane `pacf561` was reclaimed and the image had 8.1 GiB free.
- Next steps:
  1. When the host build finishes, rerun the smoke:
     `bun <ticket>/verify-native-gis-mcp-catalog.mjs <ticket>/🗑️generated "✏️s/🧑‍💻dev/🧩️catalog/🤖️generated" --smoke --catalog-target=@semio-tech/s-dev-composition:generate`
     It now includes the Map and Terrain edit phase.
  2. Compile and run the Rust tests for the bounded discard (`-p semio-os-mcp-workspace --lib native_poll::tests`) and the capacity head-yield mirror.
  3. In an idle window, rebirth the compiler child to about 15 GiB:
     `SEMIO_LANGUAGE=en repo ./📜️script.ts repo tools setup all worker`
     ([details](compiler-child-rebirth.md)). Then retry `repo ./📜️script.ts dev playground gis2d react prototype` and the browser acceptance for GIS2D, GIS3D and the Hub.
- The ticket stays open.
