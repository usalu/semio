# 🧷️ Follow-ups of the three-way merge (both sides' code now meets)

1. `🖱️ui/🧱️elements/🪟️Window/🧪️tests/🧩️component/🟦️.tsx` (~559): `useShellKeydown` takes no dependency array any more.
2. `ShellHost/🔎️command-bar/🔸️command/🟦️.tsx`: `useShellKeydown(scope.rootRef, handleCommandKeydown)` and `useShellKeydown(scope.rootRef, handleDocumentKeydown, "reserved")`, no arrays.
3. `🖱️ui/🎨️styling/contrast.test.ts`: `elementInk` helper must understand the `color-mix` definition of `--element-ink`.
4. `ShellHost/📣️dropped-host-effects/🧪️tests/🟦️.ts`: signature is `(effects, persons, locale, notice, leftByChoice = false)`.
5. `ShellHost/⚡️host-effects/📤️export-effects/🧪️tests/🟦️.test.ts`: needs `uiLocaleRef`, `showTransientNoticeRef`.
6. `💻️os/🧪️tests/🧪️edit-while-opening/🟦️.ts` (21, 78): `new FolderArchivePersistenceV1(write, true)` -> `new FolderArchivePersistenceV1(write)` then `persistence.suspend()`.
7. `ShellHelpers/🧪️tests/🧪️staged-arg-controls`: labels are now "Artifact" and "Transfer" (DE as in the command registry).
8. `Canvas2dHost`: `🌳️outline` must export `SelectionOutlineV1`, `selectionOutlineV1` and still `canvasOutlineV1`; `🧭️navigation` must export `canvasEmptyStateV1`.
9. `📡️replication/⚙️codec/🎟️history-limits/🦀️.rs`: `DOCUMENT` must use `maximum_fields: Self::MAXIMUM_FIELDS` (this Mac's raise to 65,536), check which decoders use it.
10. Surface paint: the peers' `🧬️model` crate won; this Mac's `🗂️document` and `🖊️stroke` crates are orphaned if nothing uses them: remove crates, dependencies in the paint root `Cargo.toml`, workspace members and `📋️build-owners.json` rows, but only after proving that every item they hold exists in `🧬️model` (or elsewhere) and that no crate depends on them.
11. `World3dHost/📐️working-plane/🧱️surface/🟦️.ts` (`instancePlacer`, `raycastSurfaceHit`) must honour `instance.matrix`.
12. `🔌️plugin/🎞️media/🧾️artifact/🦀️.rs`: add `structured_media_artifact` (prepared in `clash-1/merged/`), the lifted file stays deleted.
13. `🧑‍💻dev/🏗️builder/🌐️vite`: peers split the config; the title must be `` `semio · ${plugin}` `` instead of `"semio · os"` at its new place.
14. `🌡️host-capacity` orchestrator tests: expect the peers' `withOrchestratorCapacityV1`.

## Files copied from other machines by the glTF session (27 Dec, 12:57 to 13:01)

- 87 files from g1-m11 (64), g1-m07 (11), g1-m18 (9) and g1-m22 (3), placed only where nothing existed. 86 were published from g1-m10 and are the fleet head; one is git-ignored generated code and stays local.
- They stay: removing them would publish deletions to every machine.
- At 13:10, 85 were identical to the author's copy. Two were older than the copy at g1-m11, which has sync off and is still editing: xlsx `worksheet-name/🦀️.rs` and xml `utf16-write.rs`. A blocker asks g1-m11 to secure its work before switching sync on.
- The authors' versions of 13:10 are kept in `~/semio-g1-m10-integration-2026-12-27/keep/authors-1310/`.
- Reported by the glTF session, not checked here: `semio-s-artifact-stdio-ifc-4x3` is over its size limit (280,689 of 262,144 bytes) and refuses builds that contain it.

## Compile and test results of merged crates (27 Dec, on other fleet machines)

- `semio-framework-replica-engine`: compiles. `a_put_without_a_base_never_waits_…` failed: the test let the replica read the delete record before removing it, so the case "only git knows" was never set up. Already so in this Mac's version before the merge. Setup order corrected in the test; engine, assertions and fixture unchanged. Rerun 13:35: 260 passed, 0 failed; this includes `a_restore_ordered_before_a_restart_…`.
- `semio-framework-surface-paint`: compiles. `paint_mask_stroke_captures_…` fails (mask row without width); being traced.
- The report of a remote test run shows only the first failure, so a crate counts as passed only after a run without any.
- `semio-framework-replica-daemon`: 73 passed, 0 failed (g1-m02, snapshot 89a9faa580f7).
- `semio-os-spr`: 32 passed, 0 failed (unit tests; the protocol laws are a separate file and were not run).
- `semio-framework-surface-paint`: 107 passed, 1 failed (g1-m02). The helper `upload_target_picture` now falls back to the layer's size, then 512, as `parse_mask` does. What still fails in `paint_mask_stroke_captures_…` came with g1-m18's version: a blank mask has no image key, so a released stroke is never shown until the picture holds it. Left to g1-m18 (blocker filed).
- `semio-plugin-document-media`: 5 passed, 0 failed (public contract test). This compiles the crate and `semio-plugin-media-artifact`; the unit tests inside the library were not run.
- `semio-framework-replication-codec`: compiles. `owned_operation_byte_pages_borrowed_reader_…` failed on an old test defect (g1-m04, 20 Dec, not the merge): the close helpers never inspected the Work verdict that the fixture bank requires between turns. Added `run_settled` in `🚪️io/💾️binary/📦️bytes/🧪️tests/🦀️.rs`, which inspects it and asserts that it is no refusal; used at all three places. Rerun: that failure is gone from first place, the next one is `owned_operation_byte_pages_preserve_8194_…` (byte owner not closed within the fixture's 8322 steps), also from g1-m04's version of 20 Dec. Not changed here, blocker filed; the crate's tests are therefore not green.

## Notices from the hub that touch files of this Mac (read 27 Dec 17:15)

Both are drawing work, whose session has these files open; not edited here. A message to that session was held (different permission mode) and did not arrive.

- `ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx` line 288 passes `true` as second value to the key chain; `⛓️key-chain/🟦️.ts` takes only one. A type error, and the flag has no effect. The hub also corrected a surplus bracket in the 16:33 version of the `.tsx`; the 17:08 version was not compared with that correction.
- `🖼️canvas/📷️camera/🔄️rotation/🧪️tests/🔬️unit/🟦️.ts` and `🗺️navigator/🧪️tests/🔬️unit/🟦️.ts` import `rotatedWorldToScreen` and others that the present `🔄️rotation/🟦️.ts` (g1-m18, 23 Dec) does not export. To be rewritten for the present functions in agreement with g1-m21.
- Reported at 11:23, not confirmed here: type errors in `🏗️build/🚧️limits/🟦️.ts` (3) and `🔁️replica/🧳️change-sets/🚦️gate/🟦️.ts` (2). Both files are unchanged since 04:17.
- The hub asks every session not to start these tests until it reports them repaired, they can empty the build cache: `🚢️fleet-status`, `📦️budget/🧪️tests/host-independent-fit.test.ts`, `🛰️remote-operation/🧪️tests/🔒️lock/lock.test.ts`, `🦀️cargo/🔒️lock/🧪️tests/🔐️custody/🟦️.test.ts`.

## Missing modules supplied at 18:10 (asked for by the glTF session)

- `🔌️plugin/♻️cancellation/🎟️original-tool-lease/🦀️.rs` from g1-m21, whose `♻️cancellation/🦀️.rs` of 16:49 names it. Without it the plugin core does not compile. Not compiled here.
- `🔌️plugin/⚛️reactor/🏃️runtime/🎞️command/📥️custody/🛂️manifest/🧪️tests/📦️archive/🦀️.rs` from g1-m18 (tests).
- Still missing here, named from tests, not placed: `👷️jobs/📥️staging/🧱️components/🧪️tests/displaced-writer.json` (g1-m01), `🧪️tests/🧫️fixtures/🧫️failed-load-slot/🔣️.json` (g1-m18), `👷️job/📨️emission/🏛️host/🧪️tests/oversize.json` (two versions: g1-m01; g1-m03, g1-m20, g1-m21). On no reachable machine: `🔄️turn/🧪️tests/🧿️companion/⏱️quiet-slice-turn/🧪️tests/🦀️.rs` and `…/🎟️receipt/🧪️tests/🦀️.rs`.

## Split of `stdio-mesh` by the glTF session (checked 18:26 to 18:28)

- Twelve new crates below `🌎️hub/🧩️compositions/🗄️stdio/🗃️apps` (glTF editor and viewer, OBJ, STL, PLY, LAS, each with its registration), the generated mesh extension, `🧩️gltf-prototype`, the composition and `🌎️hub/Cargo.toml` left this Mac together at 18:24 to 18:25; published content equals the disk.
- `🌎️hub/Cargo.lock` followed at 18:27:08. Its entries match the manifests of all 394 workspace crates by name; not run through `cargo --locked` here. Between 18:25 and 18:27 locked hub builds elsewhere could refuse.
- Whether the split compiles is reported by the glTF session.

## `TABLE_ROW_HEADER_WIDTH_PX` (27 Dec 18:41)

- g1-m11's `🖱️ui/🧬️contract/🦀️.rs` of 17:14 re-exports it, the live `📊️table-cell-pick/🦀️.rs` did not define it: `semio-ui-contract` did not compile. The glTF session added g1-m11's two lines; published 18:41:43.
- g1-m11 holds an unpublished split of that file (`table-band.rs`, `table-band-test.rs`). It must not be merged by lines, or the constant and possibly `TableBandAxis` exist twice. Blocker filed for g1-m11.

## Half-arrived changes completed at 19:01 (asked for by the glTF session)

Cause each time: changed files leave a machine, new files are held by the 21 Dec daemon. 40 files are live from here, 39 of them unchanged from their author and never published before; nothing compiled here.

- g1-m18: `📡️replication/🎮️mutation/♻️step-held`; raster `🖊️stroke`, `🖊️stroke/🧵️work` and `🪜️commands-3` crates, `📥️import-cube`, `📌️panels/💄️style`, test crates `🥣️mounted-fixtures`, `🥣️load`, `🥣️documents`, `🥣️photo`, `🥣️reopen`. The raster workspace `Cargo.toml` is g1-m18's plus the live entry `semio-s-artifact-stdio-semio`.
- g1-m11: `♾️infinite/🌍️world/🎛️host/🧬️component-preview/📐️normal-patches`. g1-m20 has an older version with another interface that the live callers do not fit; it must not replace this one.
- g1-m07: `🏔️gisterrain` elevation raster, GeoTIFF, PNG height map, SRTM, XYZ; `🗺️gismap` table panel.
- `workspace-gaps.ts` in this folder finds such gaps in about 15 s for the whole hub workspace; `rust-closure.py` fetches a crate or module with everything it names; `merge-locks.py` merges two `Cargo.lock` over their base.
- `🌎️hub/Cargo.lock`: g1-m15 replaced the 18:27 version at 18:35 with one made from the older base; the twelve new crates are missing again. The glTF session is asked to write Cargo's result. The raster `Cargo.lock` lacks the new crates.
- The request to hold back incoming changes for ten minutes was declined: it would mean pausing sync.
- The raster `Cargo.lock` was not written here: offline resolution needs the packages `image` and `gltf`, which this Mac has not cached, and no machine has a complete lock (checked 19:07). Left to g1-m18, blocker filed. Until then raster builds with `--locked` refuse.
- Mistake made here and corrected: from 18:54 to 19:10 the live raster `Cargo.toml` had the line `package = "semio-ui-contract"` under `semio-ui-point-plot` instead of `semio-ui-contract`, so the raster and hub workspaces did not resolve. Found by the glTF session. All dependency entries compared with both originals since; `workspace-gaps.ts` now also checks crate names.
- 19:37, from g1-m18: `🧵️job/🧮️totals` (`RetainedCloneTotal`, with test and fixture) and its three lines in `🧵️job/🦀️.rs`; without them `semio-framework-actor` did not compile. The glTF session moved `semio-framework-trace` to `[dependencies]` in the typed-operations manifest; g1-m18 still has the old text on its disk, blocker filed.
- 20:12: the glTF session shortened comments in seven files of `semio-plugin-instance-jobs` and `semio-plugin-runtime-ops`, both over their source limit; checked here, only comments differ. g1-m18 has unpublished code in `👷️jobs/📥️staging/🧱️components/🦀️.rs` and must merge it onto the live file. `instance-jobs` needs a split. `semio-framework-pixels` is over its limit too (271,352 of 262,144 bytes, measured by the glTF session) and stops raster builds. Both filed as blockers.
- 20:42, by the glTF session, checked here: four import-staging names of g1-m11 added to `🧰️framework/📦️packages/🦀️rust/🦀️.rs` (two of them to the kernel's test import). Live never had them; g1-m11's versions of both files are unpublished and lack g1-m18's `command_maximum_*` names, so g1-m11 must start from live. `🏗️try-build-definition` adapted to the enum `AppFind`; g1-m11 is asked to confirm the rule.

## Disk space, 27 Dec, 22:15

The backup `~/semio-g1-m10-integration-2026-12-27` no longer holds `tree-pack/` and `tree-pack2/`. `tree-pack2/` was byte-identical to `pack-a35b45fe…` in `.git/objects/pack`; every one of the 1,334,144 objects of `tree-pack/` is in that same pack. To take the pack out of `.git`, copy it somewhere first. `tree-1/` stays: it is the only full way back, and its files are copy-on-write clones, so `du` shows far more than deleting it would free.

## Memory for glTF's last unit, 27 Dec, 22:30

- `semio_hub_stdio_mesh_component` (wasm final) needs 6144 MB plus the floor. The growth wait ends after 120 s and the build starts over (twice, read in glTF's `describe-cut.log`). Ending is deliberate, so that Cargo frees its unit locks, but the message promises 15 min and the unit loses its place in the queue. Blocker g1-m10-1006. The third attempt got its full grant at about 22:23 (glTF's report).
- The sync daemon was not restarted. Its resident size went 1.9, 2.9, 1.6, 0.94 GB between 22:19 and 22:29 by itself: a swing, no steady growth seen.
- No reachable build worker had enough memory at 22:20. g1-m05 (64 GB) is offline.
- g1-m01, m02, m06, m17 and m20 publish nothing (`unsealed`) although the store holds the seal of their binary. Cause unknown; blocker g1-m10-1007. g1-m10 publishes normally.

## Work of other machines dropped by my merges, 28 Dec, 03:10

The survival check of 27 Dec only looked for lost lines of this Mac. The reverse check (`blind-puts.py`, `lost-theirs.py`: `<origin> <since-ms>`) compares each of our puts with the version of another machine it replaced.

- 32 puts replaced a version they did not name as base; 17 of them had newly written lines missing today. 443 puts knew the other version; 63 of those had lines missing today (47 with a readable ancestor, 16 without).
- Three real losses, put back on the live versions (the first two published at 02:50):
  - `📺️renderer/…/🏛️ShellHost/🗄️shell-uri-documents/🔸️open-document/🟦️.ts`: the data folder is passed to `shellBrowserDocumentsV1` again (g1-m07, 27 Dec 06:34; dropped 06:37).
  - `🔌️plugin/🪟️window/🦀️.rs`: `scene_surface_owned` moves its lanes with `into_lanes` instead of cloning the scene (g1-m18, 27 Dec 05:09; dropped 07:12). Not compiled yet; test: `🔌️plugin/🧪️tests/🪟️surface-carriers`.
  - `🖱️ui/🔨️modules/🪟️window-pane-exclusivity/utility-start.test.ts`: g1-m15's shared cases and the independent Ajv check run again beside our own cases (g1-m15, 27 Dec 07:03; dropped 09:03).
- The others were judged by reading the lines, not by running code: both sides joined in one line, the same exports in another implementation (component-preview, staged-replacement, dev birth browser, live-catalog, commit-order), or rebuilt later by their authors (staged-args, tool activation, tree-windows, document transfer).
- `🖱️ui/🧱️elements/🪟️Window`: `priorityPane` was removed by g1-m21 at 14:53, not by us. g1-m16's test "keeps the Actions fold reachable…" (27 Dec 04:26, version 92ed49a8) was dropped by our 04:31 put and is not back: it belongs to the removed mechanism. Its fixture `search-actions-panes.json` has no user now. g1-m16 or g1-m21 should decide.
- Root `Cargo.toml`: the member lines of PointPlot, auto-pick and zoom (g1-m18, 18:14) were removed at 18:26 by g1-m10 and g1-server alike, from the same base. The file has gone back and forth since. Looks generated; not touched.
- g1-m15's blind puts of 27 Dec 23:01: only `🧾️fields` lost something; glTF restored it at 23:16 (blocker g1-m10-1009).
