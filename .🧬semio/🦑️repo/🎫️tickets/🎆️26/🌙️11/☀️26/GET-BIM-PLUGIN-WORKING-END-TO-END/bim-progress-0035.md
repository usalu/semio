# BIM Progress at 00:35 UTC on December 14

## Fixed on This Checkout

- `🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🟦️.ts` re-exports `sceneOverlayLaneWire`. The framework barrel already re-exported it from here, and the group snapshot has the same line.
- `snapshot-resync.py` restored 22 source files that were older locally than the group snapshot `1797196532398-000002-g1-m01`. Among them is the boundary schema with `GitPolicy`. It kept 164 files that are newer locally. `snapshot-drift.py` measures the drift (out of 188,754 paths: 174 differed, 12 were missing and 16 should have been deleted).
- A Sonnet agent removed the duplicate `sessionRef` parse error in `🏛️ShellHost/🏗️dock-assembly/🟦️.ts`. It reports no remaining missing exports in the browser, Vite config or dev-command graphs. See [the import check](bim-import-graph-check.md).
- `.cache/b/l/boot-recovery` (Nov 25) and the legacy plain-directory Rust receiver `.cache/b/r` were moved aside as `*-stranded-*`. The bootstrap then recreated both as fixed disk images.
- `.claude/launch.json` `bim-react` now uses the same environment block as the working layout entry. `serve-bim-playground.sh` adds `SEMIO_FLEET_FETCH=off` (no fleet peer ever uploads the native helper) and `SEMIO_HOST_CAPACITY_PRIORITY=interactive`.

## Playground Progress

Each launch now gets past source admission, the native fixed images, the build-scheduler helper (built locally), catalogue projection and session validation. The remaining blocker is memory:

- `pack_typst_font_assets` needs about 4 GB. The gate offers about 1.4 GB of spare memory after its 3.3 GB floor and the 1.2 GB charge for compressed and swapped memory. The playground's native-build path then fails on `admission-tempfail` instead of retrying the way `repo cargo` does.
- One attempt was SIGKILLed during session validation without a Warden record. The host then showed 3.1 GB available and 31.7 GB of swap in use.

## Root Cause of the Memory Shortage

`fseventsd` (root, about 6 days of uptime) has a footprint of about 41 GB on this 16 GB Mac. That leaves about 7 GB compressed and the swap almost full. Releasing it requires restarting the daemon as root or rebooting the machine. There is no passwordless sudo, and the mesh gate allows only housekeeping verbs, so remote compute is unavailable.

## In Flight

The installed `repo` was stale (`stale-binary-contract` on the tool registry). Its self-reinstall is waiting for a quiet source tree and for 2 GB of admission.

## Update at 01:05 UTC

- `repo` was reinstalled by adopting green generation `8915b3c52396` from another host. The fonts crate (`pack_typst_font_assets`) built through `repo cargo` after a 17-minute capacity wait.
- Tempfail retry: it never fired, because detection parsed `error.message` after refusals became `RepoErrorV1`. Detection now reads the structured refusal data. One shared policy lives in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🔁️tempfail/🟦️.ts`. Tests: 3, 7, 16 and 4 pass. See [the retry report](native-build-tempfail-retry.md).
- The playground's SIGKILLs come from the memory warden (`~/Library/Caches/semio/host-capacity/warden/warden.log`): "cancelled script ... dev playground bim ... 1083 MB, 315 MB above its grant of 768 MB" while swap was at its danger ceiling. Grant sizing is being fixed in [playground grant sizing](playground-grant-sizing.md).
- The warden reports fseventsd as the largest holder outside its control. Its built-in remedy is `sudo -n killall fseventsd`, which needs a visudo rule that only the machine owner can add.

## Update 2026-12-14 ~01:25 UTC
- Root cause of constant warden kills: warden disk loop relaunches `repo cache gc` (idle compaction / hard reclaim) every few seconds; each gc pulls the ~2.6 GB `bootstrap/dependencies/native` bun, which the warden itself then cancels under swap danger. 200+ cycles, 0 B freed. Agent fixing (report: `warden-gc-relaunch-loop.md`), incl. the false "16.49 GiB below 13.5 GiB watermark" message.
- Freed ~1.1 GB: removed stranded `.cache/b/r-stranded-*`, `l-boot-recovery-stranded-*`, stale `.cache/b/r.carry-partial` (Dec 12).
- Host: swap 34.4/35.3 GB, swap-out ~89 MB/s, capacity verdict `wait` (reason swap, headroom -3050 MB). fseventsd runaway still needs `sudo killall fseventsd` (no passwordless sudo).
- Oracles available offline: `.cache/b/d/m/python/environments/*/lib/*/site-packages` has ifcopenshell 0.8.4.post1, lxml, pypdf, shapely (use runner `--ifc-reader installed`).
- Tempfail retry agent finished: `native-build-tempfail-retry.md`. Open design conflict: `structured.test.ts` (typed-evidence) owned by someone else.

## Update ~01:55 UTC
- gc no longer pulls native-deps bootstrap for bounded reclaims (`gc-native-bootstrap.md`). Warden backoff live (`warden-gc-relaunch-loop.md`; typecheck killed by memory, pending).
- Missing `readCommittedPersistentDataDirectoryV1` was added concurrently by another agent; regression test added in `💾️state/📂️data/🧪️tests/🟦️.ts` (5 pass).
- Playground attempt 4: warden-cancelled at catalog-projection, 2123 MB vs grant 1798 MB. Agent now moves prep stages into short-lived child processes (`playground-stage-isolation.md`).

## 2026-12-14 attempt 8 and stale-revert fixes
- Fixed load failure: `🛤️lanes/🟦️.ts` now re-exports `sceneOverlayLaneWire` from `🚚️lane-contract` (world3d-scene-lanes test: 3 pass).
- Attempt 8: warden cancelled the root at 810 MB against its 768 MB grant before any stage ran (swap at its danger ceiling). Handed back to the stage-isolation agent.
- `🏛️sealed/📤️promotion/🟦️.ts` had been reverted to an older revision: its mtime was Dec 13 10:39, which predates the HEAD commit of Dec 14 01:38, and 13 exports were missing (`claimBackgroundPromotionV1`, `moduleNewestChangeV1`, …). The missing exports broke promotion of the live tree and source snapshots for every repo command. I restored the HEAD content; the stale copy is in `🗑️generated/stale-promotion/`.
- Disk-watermark futile reclaim loop (15.4 GiB free reported as "below 13.5 GiB", gc spawned every minute): delegated, report `disk-reclaim-futile-loop.md`.

## 2026-12-14 01:30 Status
- This machine (g1-m15) is retired from the shared-worktree replica: `retired.json` was set by g1-m14 at 08:42:42Z, and `autoLift` is not set. Its edits to existing paths do not propagate, and peers overwrite them. The displaced copies are in `.cache/f/lost/`. Lifting the retirement needs the coordinator or a person running `retire g1-m15 --undo`. The cause of the retire/lift cycle and its proposed fix are in `replica-stale-overwrite.md`.
- g1-server reverted the erasable-syntax sweep file by file from about 09:24Z. The sweep has to be re-run with `erasable-param-props.mjs` and `erasable-scan.mjs` after the retirement is lifted.
- Fixes made tonight:
  - `sceneOverlayLaneWire` is re-exported again;
  - the promotion module is restored;
  - the disk-reclaim loop backs off;
  - lost local work is recovered;
  - the replica pace key is added;
  - the prototype-component cut is restored;
  - the playground root grant is set;
  - the tempfail retry is progress-based for native, component-pass and wasm builds;
  - the instance-app compile is fixed;
  - the g1-m12 diverged lineages are merged (`m12-merge.md`);
  - `optionalModuleSpecifiersV1` is implemented, with an oracle test;
  - the persistent-envelope check is corrected, and the State `needBytes` is added (`persistent-envelope-fix.md`).
- Playground progress:
  - Attempts 16 and 19 passed every build stage and staged the BIM component.
  - Attempt 20 runs with the State image recreated at its declared size.

## 2026-12-14 01:40: Playground Serving (Attempt 20)
- The State image was recreated at its declared size, which got past the envelope check. Vite came up at `http://127.0.0.1:57788`; that is the dev server's per-agent port, not 6302. The served receipt is `wasm32-wasip2`, 193430497 bytes, sha256 `ce0a7d16…62d7`.
- Browser check of the Family House:
  - **Editor:** Plan, 3D (whole house: roof, storeys, stair, ramp), Section and Schedule all render. The schedule rows are Doors 9, Walls 30, Windows 25, Rooms 12, Room finishes 36, Material take-off 164.
  - **Viewer:** World 3D and Plan render.
  - The 3D world streams about 21 MB before its first frame, which takes about 40 to 60 s.
  - The actor `bim#1` is healthy, with 0 traps and 0 restarts.
- Scenario and format acceptance (house, office, demo-edited; IFC, GLB, gbXML, SVG, BCF, PDF) is running. Results go to `bim-acceptance-0130.md`.

## 2026-12-14 02:15: Full Acceptance Run (`--formats all --keep-going`)
- `repo` startup had broken because a peer overwrote `🎟️admission/🔁️tempfail/🟦️.ts` with a truncated copy. I restored the merged copy from `.cache/f/lost/1797240633526-000000-g1-server`.
- Publication before and after the run: verdict `current`. The receipt `ce0a7d16…`, its provenance and the manifest all match.
- house-viewer passed: viewer-only geometry for the Family House.
- house passed: the editor, the IFC export and the viewer.
- house formats passed:
  - IFC, GLB and gbXML (schema and geometry audit);
  - SVG with 12 views;
  - PDF sheets and BCF.
- office passed: the editor, the IFC export and the viewer.
- demo-edited failed:
  - Steps that passed before the failure: the render, the pack and catalog import with readback, the edited archive imported into a fresh session, the camera invocation, and the `Demo-Audit-42.ifc` download.
  - Then the plugin panicked with `ordered-map root must be explicitly retired before drop: OrderedMap<Option<String>> len=7`, at `🌱️value/🗂️ordered/🦀️.rs:105`.
  - The fix is delegated; see `ordered-map-drop-panic.md`.
- The evidence is in `🗑️generated/acceptance-1797241554459-88f28805/`.

## 2026-12-14 02:45: Demo-Edited Panic Fix and Rebuild
- **The panic:** `SurfaceContexts.view_cache` was not retired on close. A peer has already fixed it in `🔌️plugin/⚛️reactor/🪟️surfaces/native.rs`, with a test in `🧪️tests/🪟️surface-context-lifecycle/`. See `ordered-map-drop-panic.md`.
- **The served component was stale.** `🧾️sources.json` records `native.rs` as `495a…`, but the live file is `f488…`. The launcher's `SEMIO_DEV_STALE_COMPONENT_POLICY=serve` let the stale component count as prepared, so nothing rebuilt it. The launcher default is now `refuse`.
- **Tempfail module:** g1-server overwrote it again at 02:01. I three-way merged it: their non-conflicting changes, plus our progress-tracking facts and the retry exports. The two tempfail suites pass 12 of 12.
- **Attempt 22:** the rebuild failed on `semio-plugin-instance-dispatch` with E0026: `Emit` has no `ephemeral_writes`, a half-landed peer change. The fix is delegated; see `emit-ephemeral-writes.md`.

## Status 2026-12-14 09:20 PST
- Page loads after the `windowUiHeadsV1` / `publishWindowBodiesV1` completion (`window-ui-heads.md`).
- The edited Demo timed out twice: the shell crashed with `treeWindowSchedulerRef.current.stamp is not a function`. That was another half-landed peer change: `contributions-refresh` calls `stamp()` and `markCovered()`, which no scheduler version ever had.
  - Added both to `🛠️ShellHelpers/🌳️tree-windows/🟦️.tsx`: a revision stamp, and dropping a queued partial refresh once a full refresh has covered it (with a test; 22 of 22 pass).
  - **edited-Demo acceptance passes** on component `a3430619…` (verdict `current`); evidence in `acceptance-1797268372844-a0255606`.
- Rust cache image was stuck below the disk watermark (reclaim never started). Freed it to 6.1 GiB by deleting superseded component runs and pruning build units; the prune also removed live units, so the next native build recompiles.
- Status and velocity report: `status-and-velocity-1514.md`.

## Status 2026-12-14 10:05 PST: full acceptance green
- **Full acceptance passed** on component `a3430619…` (verdict `current`): house-viewer, house, office, demo-edited, all formats. Evidence in `acceptance-1797270616660-dfdd811a`.
- Two more half-landed peer changes fixed on the way:
  - `contributions-refresh` dereferenced a nullable refresh request in `markCovered(...)`: changed to `request?.windows` / `request?.panels`.
  - `repo` failed to start: the successor host imports `hostGuestContractRowsV1` and `hostGuestContractRowsIdentityV1`. Restored the Dec 10 module from `.cache/f/lost/newer-code-20261210192220828`, a strict superset (identity digest unchanged, because `orderedCargoProvenanceRowsV1` orders rows). Tests pass 6 of 6.
- One capacity refusal was a transient memory spike (69% free minutes later), so the run now retries automatically.
- Native Rust tests are running next (`semio_plugin` view-cache retirement, `semio-s-artifact-bim-model`).

## Status 2026-12-14 13:00 PST: native
- `semio_plugin_plugin_program::surface_context::tests::original_close_retires_the_parked_command_view_cache_before_the_registry_drops` **passes**. This is the native proof of the OrderedMap / view-cache drop-panic fix. (The test lives in crate `semio_plugin_plugin_program`, not `semio_plugin`.)
- Fixed native compile breaks along the way (see `native-compile-breaks.md`):
  - `LawHygiene` facade export;
  - `decode_pack_from_source` restored again;
  - `note_hydration_work`;
  - the reserved-routes permit;
  - PDF presence `bytes`;
  - the custody overlay port that blocked every `repo cargo`.
- `cargo test -p semio-s-artifact-bim-model` is blocked by another agent's active, in-flight work: the pair-job verified-pair/genesis admission in `semio-os-store-codec-registry` (`OriginalPairIdentity` and others not defined yet). It is not BIM code. A background loop retries every 10 min for up to 3 h.

## Final status (2026-12-15)

- **Browser end to end: passed.** The component (wasm `a3430619…`) passed the full acceptance run: house-viewer, house, office and demo-edited, with every export format.
- **Native drop-panic regression: passed.** The test is `semio_plugin_plugin_program::surface_context::tests::original_close_retires_the_parked_command_view_cache_before_the_registry_drops`.
- **`cargo test -p semio-s-artifact-bim-model`: not green.** The retry loop made 11 attempts, 10 minutes apart, and ended with exit 75. Every attempt failed in a different crate that peers were editing: testing-instance-laws `TypedOperationResultLane::CommitWitness`, bim-model-tests `bytes`, ifc2x3-catalog-types-00, bim-model-family-tests, bim-model-storey-levels, and the codec-registry `pair`. No failure came from the BIM code this ticket changed.
- **Cache image ENOSPC on the last attempt.** The 16 GiB image at `.cache/b/r/m` was at 100%. About 1.4 GiB of orphaned `z/*.rcgu.o` codegen temps were deleted from the debug lane `u/l/p4f54e`. Shortly afterwards something else reclaimed the whole lane.
- **Root fix still open:** the watermark reclaim in the unit cache does not start reliably. Details are in `status-and-velocity-1514.md`.

## Reopen 2026-12-15: crate tests vs. cache space

- `cargo test -p semio-s-artifact-bim-model` builds about 250 `testkit` dev-dependencies (mostly `mut-any-1…190`). After 1,412 crates compiled with no compile error, the lane ran out of its 16 GiB image (ENOSPC). The repo then reported that the lane holds 27.6 GiB, and gc evicted the lane.
- Failed rustc runs leave `rcgu.o` temps in the lane's `z/` directory, which reached 2.7 GiB. Nothing cleans it up.
- The playground's new release lane waited more than 75 minutes on the host-free gate (`laneBirthCapacityV1` with a recorded minimum capacity). `repo cache gc` could not compact the dependencies image (lease timeout while the waiting playground held it; "macOS only unmaps containers up to 32 GiB").
- Host space freed:
  - app caches and temp files older than one day;
  - remote-execution blobs not read in two days;
  - 4 stale `d/m/j` dependency installs.
  Host free space went from 25 to 32 GiB.
- Retry: `CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0` to fit the test closure into the image.
- Run 2 (debug info and incremental off) failed the same way: lane p7b4e2 ran out of the 16 GiB home image while compiling `window-schedule` (the repo reported that the lane holds 29.0 GiB). macOS images are capped at about 32 GiB, so this test closure cannot fit in one lane.
- **Root cause:** `semio-s-artifact-bim-model`'s `[dev-dependencies]` re-listed all ~250 BIM crates with `features = ["testkit"]`. Its own tests (`🧪️tests/🔬️unit`, `io/🧪️tests/🪶️sqlite`) only import `schema`, `snapshot`, `io` and `mut-any-190`.
- **Fix:** the dev-dependencies were trimmed to those 4 BIM crates plus the existing framework test crates, 260 lines down to 14. The `[features] testkit` aggregate is unchanged, so anyone who opts into it still gets every crate's testkit.
