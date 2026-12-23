# Missing renderer modules (2026-12-22, read on g1-m11, state of 18:57)

Read only. `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`, `E` = `R/🧱️elements`. Times are local.
Sources: store journals `/Volumes/semio-store/v1/origins/*/segments` and blobs, live tree, `.cache/f`, replica log, `🚧️blockers`.

## Cause

The modules were never published: they are held on the machines that wrote them. Before a replica publishes a **new** path it asks
`git log --name-only HEAD` (whole history) with a 10 s limit (`🌿️git/📚️committed/🦀️.rs` as committed; `📮️publish/🦀️.rs:563`). On failure the
path is retried silently; edits of known files publish at once, so importers travel without their modules.

- After HEAD moved to `a654c062` (16:01) the log failed while tree `2ddb153d…` was absent. Holds also happen with the tree: here the full
  log took 15.6 s cold and 4.8 s warm; g1-m14's `paged_result` (declared 05:54) is still held.
- Receiving is not the problem: 1504 paths newly created by other machines since 00:00 (checked about 18:25) were all present here.
- Known to the fleet: blockers g1-server-1242/1243/1294, g1-m20-434/435 ("item 10 (b)").

## 1–3. The nine modules

Importer = first put today that added the import. Its origin is taken to be the author (inferred).

| Module (expected path) | Needed names | Importers | Since, origin | State |
|---|---|---|---|---|
| `E/🗣️Interpreter/🖱️tree-menu/🟦️.tsx` | `useTreeRowContextMenu` | `🧱️node-tree` | 17:43 g1-m10 | held; no put by anyone |
| `E/🗣️Interpreter/🎨️swatches/🟦️.tsx` | `RecentSwatches`, `Swatch`, `recordRecentColor` | `✍️input-views` | 17:27 g1-m10 | held |
| `E/🏛️ShellHost/⌨️gesture-keys/🟦️.ts` | `createEntryStepsV1`, `cycleWindowV1`, `drawingSurfaceWindowV1`, `entryWindowV1`, `gestureWindowV1`, `resolveGestureKeyV1`, `focusDrawingSurfaceV1`, `registerGestureProbeV1` | `document-transfer-ref`, `Canvas2dHost`, `Canvas2dHost/scene`, `World3dHost`, `active-utility` | 15:30 g1-m15 | held by author; a copy was landed on g1-m20 at 16:30 (DEV-WFC note) |
| `E/🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🗂️picks/🟦️.ts` | `ArgumentOptionsContext`, `argumentOptionsSource`, `preselectedOptions`, `searchedOptions`; types `ArgumentOption`, `ArgumentOptionsSource` | `ShellHost`, `staged-args`, `argument-options.tsx` | 15:42 g1-m15 (also g1-m18 16:52) | held by author; copy on g1-m20 as above |
| `🧰️framework/🔨️modules/🛂️manifest/⌨️shortcuts/🟦️.ts` | `keybindingControlIdV1` | `document-transfer-ref` | 18:09 g1-m10 | **arrived** 18:40, published by g1-server; export at line 24; copy `found/shortcuts.ts` |
| `E/🛠️ShellHelpers/📍️surface-point/🟦️.ts` | `surfacePointV1` | `document-transfer-ref` | 18:09 g1-m10 | held |
| `E/🏛️ShellHost/🛬️natural-file-drop/🧩️placement/🟦️.ts` | `planDroppedFilesV1` | `document-transfer-ref` | 18:09 g1-m10 | held |
| `E/📢️announce/🟦️.ts` | `announceV1`, `historyAnnouncementV1` | `input-funnel`, `utility-and-tool-activation` | 18:09 g1-m10 | held |
| `E/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🔤️chord-key/🟦️.ts` | `chordKeyV1`, `altTypedBracketV1` | `keyboard-chords`, `R/🎯️targets/🧊️wgpu/🎮️input-wire`, test `🛠️tool-shortcuts` | 17:42 g1-m10 | held |

None is in live (checked 19:09), `f7277870b18d`, `a654c062`, any ticket stage, `~/.l`, run or closure stores, `lost/` or `quarantine/`.

**`gesture-keys` content recovered.** Store blob `f255e1d62f1e03378fc66aa274d9417cf83ff070b3b86432509f2fc3916b623b` (written 18:55, no event
names it: a holding machine uploads held content without publishing it). Copy `🗑️generated/missing-modules/found/gesture-keys.ts`:
hash equals the blob name, it has no imports, and it exports all eight needed names. It is a snapshot of an unpublished file, so the
author may have a newer one. The search covered blobs written since 14:00 and found no other of these modules.

**`InputProps.completion` is not missing.** The schema projection has it (g1-m15, 16:43); the TS in `🛂️manifest/🤖️generated` is git-ignored,
local, and dated 12-21. Regenerate it here.

**Eight is not the whole list.** A walk of relative imports from the React roots also misses (same mechanism, not traced per file):
`🍔️MenuBar/{🟦️.tsx,👁️visibility}`, `ShellHost/⚡️host-effects/🪟️open-window-effect`, `PluginRuntime/📚️natural-source/🌐️hosted`,
`ShellHost/📬️artifact-opening/⚖️merge-notice`, `🏪️store/👷️worker/📮️hub-outbox/📄️page`, `Canvas2dHost/{🎨️paint/✨️effects,📏️guides,🌓️forced-colors,🔤️text-edit}`,
`HubConnection/🚪️sign-out-guard`, `Interpreter/🚚️surface-scene-lanes/🧊️content`, `World3dHost/🔍️view-fit/🎥️flight.tsx`,
`🔲️pixels/🧩️compositing/✨️effect`, and names `hitLayersAt`, `canvasGestureFlagsV1` (edits or files not arrived).

## Did a held machine start publishing? (18:38–18:40)

- `🗺️canvas-manifest` and `🎬️scene/🔤️text-overlay` came from **g1-m20** (18:38, one set of 21), `⌨️shortcuts` from **g1-server** (18:40, set of 13).
- Not new daemon code: both still run the old binaries. g1-m20 restarted its daemon at 18:04 and its git question evidently answers in time now.
  g1-server relays by hand (fleet procedure of blocker g1-server-1243). `canvas_manifest` was declared by g1-m10, so what arrived is a second
  machine's copy, not the author publishing (inferred).
- So the TS modules **cannot be counted on**: they arrive only if someone copies them to a machine whose question succeeds. g1-m10 has
  published no new file since 14:00 while publishing several hundred edits; g1-m15 none since 17:00.

## Rollout of the fix

- A worker runs a compiled Rust daemon (`fleet/entry/native/repo`). Replicated source changes nothing until a native binary is built by
  g1-server, published to `v1/native/`, promoted (30 min healthy, or a flight) and picked up (check every 5 min, staged, restart).
  The JS self-restart route does not apply to native daemons.
- Attested code `e13d499a` = the promoted publication of **12-21 06:32** on g1-m01–03, 06–08, 10–18, 20–22 (this Mac included). g1-server
  `8c3af72f` (12-20), g1-m04 `76b62181`, g1-m05 `e603f793`. No machine runs the fix. Last publication: 12-22 08:13, withdrawn.
- The fix (g1-m20, edited 17:01–17:07) was reported as not Rust-tested and not installed (g1-m20-435). Per g1-server-1294 it is merged into a
  change that lands from g1-server on **23 Dec 07:00**, adding: a path no journal, register or head ever named publishes without asking git.
  Nothing reaches authors before that install is published and promoted.
- Risks seen, current status not verified: an open blocker that `repo-mcp:install` fails with "Original source cut required"; worker logs with
  release preflight failures on unresolved modules, which held files themselves produce.

## Missing tree `2ddb153dc5b33f864dafdd2e9fd6dcc4050db443`

It is here now: `pack-c208b987…` arrived 16:51:32; `git cat-file -t` says tree and `git status` exits 0 on g1-m11. Nothing to do on this Mac.
On a machine where `git cat-file -t 2ddb153d…` still fails, that pack has to be applied by its replica. Other machines and GitHub were not queried.
Its arrival does not release held files on slow or loaded machines (see Cause).

## Held Rust modules

Declarations without files; introducing origin from today's journal.

| Module | State | Origin |
|---|---|---|
| `🔌️plugin/🪟️window` `canvas_manifest` | arrived 18:38 from g1-m20 | declared by g1-m10 18:09 |
| `🔲️pixels/🧱️tiles` `write` (`🪡️write`) | missing | g1-m18 16:59 |
| `🌉️mcp/📡️wire` `paged_result` (`🖥️ui/📄️paged-result`) | missing | g1-m14 05:54 |
| `🎞️Scenes/…/🖌️canvas2d` `context_target` | missing | g1-m10 17:54 |
| `🔌️plugin/🧪️tests` `🫴️file-action-laws` | missing | g1-m15 17:16 |
| `🌉️mcp/🎥️view` `live` | **not a held file**: `🐚️live/🦀️.rs` is present; `pub mod live;` has no `#[path]` (also in `a654c062`) | g1-m14 04:13 |

Many more `#[path]` mounts are unresolved (mostly draw, g1-m10; also g1-m20, g1-m15, g1-m16, g1-m17, g1-m18). Some may be work in progress.

## 4. Smallest older consistent renderer (not applied)

27 files (26 sources, 1 test reachable through the Interpreter); **25 if the recovered `gesture-keys.ts` is placed at its path** in the
private tree (then `active-utility` and `Canvas2dHost/scene` keep their live version). Copies and full hashes: `🗑️generated/missing-modules/` with `manifest.json`;
they come from store blobs (content that was live before the import or the dependent change).

Checked statically: from the React roots every relative import resolves and every named value import exists (828 files reachable before the
change). Not checked: types, bare package specifiers, runtime behaviour, a real bundle. "Smallest" means newest acceptable version per file by a
greedy search, not a proven minimum. The tree keeps moving: rerun before use.

**Never write these into the live tree**: they would replicate and revert the authors' work everywhere. Use them only in a private build tree.
They drop work (for example 135 lines of `document-transfer-ref`, 66 of `staged-args`, 62 of `🎨️paint`).

| Copy | File | Version | In integration-7 |
|---|---|---|---|
| 01.ts | `🧰️framework/🔨️modules/🔲️pixels/🧩️compositing/🟦️.ts` | store 18:07 `fbf6d5db520870ea` |  |
| 02.ts | `R/🧱️elements/🌐️World3dHost/👆️pointer-and-drop/🔶️active-utility/🟦️.ts` | store 15:16 `c9c9918a3d714df5` |  |
| 03.tsx | `R/🧱️elements/🌐️World3dHost/🟦️.tsx` | store 15:40 `865838c01164bee4` |  |
| 04.ts | `R/🧱️elements/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts` | store 17:04 `845f7995a5e3c534` |  |
| 05.ts | `R/🧱️elements/🏛️ShellHost/⚡️host-effects/🟦️.ts` | store 04:52 `9cd66207b4385b10` |  |
| 06.tsx | `R/🧱️elements/🏛️ShellHost/🎨️theme-driver-settings/🎨️theme-and-driver-state/🟦️.tsx` | store 18:24 `b1f78d2e98709127` |  |
| 07.tsx | `R/🧱️elements/🏛️ShellHost/📋️panel-hosting/🟠️mode-windows/🟦️.tsx` | store 15:29 `3bc0772f18a52f90` |  |
| 08.tsx | `R/🧱️elements/🏛️ShellHost/📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx` | store 15:30 `e8de401942b56456` | **yes** |
| 09.ts | `R/🧱️elements/🏛️ShellHost/📬️artifact-opening/🟠️open-entries/🟦️.ts` | store 17:00 `95698ef86be08f20` |  |
| 10.ts | `R/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🟦️.ts` | store 17:43 `1647529ceb064497` | **yes** |
| 11.ts | `R/🧱️elements/🏛️ShellHost/🖱️shell-actions/🧭️input-funnel/🧰️utility-and-tool-activation/🟦️.ts` | store 18:24 `097fccd209216676` |  |
| 12.tsx | `R/🧱️elements/🏛️ShellHost/🟦️.tsx` | store 15:24 `77d4917be8845321` |  |
| 13.ts | `R/🧱️elements/🏛️ShellHost/🧵️backbone-worker/📬️document-event-messages/🟦️.ts` | store 16:59 `5fec7583f2219242` |  |
| 14.ts | `R/🧱️elements/📐️Canvas2dHost/🎨️paint/🟦️.ts` | store 18:09 `41f873877a23b10f` |  |
| 15.tsx | `R/🧱️elements/📐️Canvas2dHost/🔶️scene/🟦️.tsx` | store 15:26 `d3095c421e716b89` |  |
| 16.ts | `R/🧱️elements/📐️Canvas2dHost/🗂️layers-session/🟦️.ts` | store 15:38 `c5703901650612fe` |  |
| 17.tsx | `R/🧱️elements/📐️Canvas2dHost/🟦️.tsx` | store 15:40 `618cd1dd4a01e828` |  |
| 18.tsx | `R/🧱️elements/🔗️HubConnection/🏛️workspace/🟦️.tsx` | store 17:10 `c0ab1b29c368b7f8` |  |
| 19.tsx | `R/🧱️elements/🔗️HubConnection/🔑️sign-in-agent-and-delegation/🟦️.tsx` | store 16:59 `9b7d2eee53afa062` |  |
| 20.tsx | `R/🧱️elements/🗣️Interpreter/✍️input-views/🟦️.tsx` | store 17:27 `b5dc5c448a3dd63c` | **yes** |
| 21.tsx | `R/🧱️elements/🗣️Interpreter/🖼️surface-views/🟦️.tsx` | store 15:04 `dcc3ecc5294f9c03` |  |
| 22.ts | `R/🧱️elements/🗣️Interpreter/🚚️surface-scene-lanes/⚛️receive/🟦️.ts` | store 15:11 `e71ea4401fb8979b` |  |
| 23.tsx | `R/🧱️elements/🗣️Interpreter/🧪️tests/🚚️surface-scene-lanes/🟦️.tsx` | store 15:04 `e5ac182c1e813264` |  |
| 24.tsx | `R/🧱️elements/🗣️Interpreter/🧱️node-tree/🟦️.tsx` | store 17:43 `1adf6009e6544618` | **yes** |
| 25.tsx | `R/🧱️elements/🛠️ShellHelpers/🎛️command-registry/🟦️.tsx` | store 18:25 `1a8d45ab5894c272` |  |
| 26.ts | `R/🧱️elements/🛠️ShellHelpers/🪟️window-panes/⌨️keyboard-chords/🟦️.ts` | store 17:16 `f26adca895e7023b` | **yes** |
| 27.tsx | `R/🧱️elements/🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🟦️.tsx` | store 15:43 `7f56020774452391` | **yes** |

### Against `Z/integration-7` (59 TS files)

- Six files are in both. Three-way merge (stage base): conflicts in `🧱️node-tree` (1), `✍️input-views` (1), `document-transfer-ref` (1),
  `⌨️keyboard-chords` (2); `input-funnel` and `staged-args` merge cleanly. The stage copies of all six still import missing modules, so for a
  build the stage change has to be re-applied on the older version by hand.
- With the stage otherwise on top: `📌️ChromePanels/⌨️settings-keybindings` imports `APP_YIELDING_SHELL_CONTROL_IDS`, which live's
  `ShellHost/⌨️window-scope` exports and the stage copy does not. Fix the stage before applying it, independent of this problem.
- The two `cell-grid` tests only need the stage's JSON fixture, which this check did not load.

## Recommendation

1. Tonight, preferred: have the sets copied from their authors (g1-m10: seven TS modules; g1-m15 or g1-m20: `gesture-keys`, `picks`) by the
   fleet coordinator's hand-sync procedure, including the other missing paths above. That needs access to those machines, which this task had not.
2. Otherwise build from a private tree with the 27 older files.
3. Do not recreate the modules and do not revert anything in live.
4. After 07:00 check that the new native is published **and promoted**, and that `repo replica status` shows no held new files on g1-m10 and g1-m15.
