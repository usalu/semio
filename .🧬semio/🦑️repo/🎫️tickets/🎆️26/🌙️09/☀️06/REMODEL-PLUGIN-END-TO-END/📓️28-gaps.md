# 🧭 Gaps: release R, live L, staged tracks, web shell P (28 Dec 2026)

Read-only audit by agent `gaps`. Nothing in R, L, P, `~/.rb/work` or the ticket source was changed.
Roots: R = `~/.rb/rc-bdc1`, L = `/Users/ueli/Documents/semio`, P = `~/.rb/pg`, base = `~/.rb/work/base`.
Method and raw data: `🗑️generated/28/gaps/` (`track_compare.py`, `all.json`, `overlay_literals.py`, `roles.py`, `roles.json`, `found-P.txt`, `found-L.txt`).
Limits: no test was run. The machine load was about 30 and some greps timed out. "Neither" means the staged file's added lines (relative to base) are not in R or L. It does not prove the work is unfinished, because some staged copies predate later landings (see section 2).

## 1. Declared surface of the remodel plugin

Source: `R/🗿️artifacts/📸️remodeling/🏅️standards/🔖️1/🪆️subsets/✳️any/` (path abbreviated `S/` below).

Content diff: R and L differ in 8 files only (`diff -rq`, `rl-diff.txt`). The declared surface is the same in both.

| Kind | Declared in R | In L |
|---|---|---|
| Commands (retained routes) | `S/✏️editor/🚧️retained-commands/🦀️.rs:16-78`: 63 names. Includes `importModel`, `importModelFile`, `exportModel` (76-78). Unit test expects 64 routes at `S/✏️editor/🧪️tests/🔬️unit/🦀️.rs:463` | identical list |
| Modes | `S/✏️editor/🎭️modes/`: `📷️capture`, `🔍️analyze`, `🧊️model`, `🧬️schema`, `📦️packages` | same |
| Windows | `📷️capture/🪟️windows/🖼️frames`, `🔍️analyze/🪟️windows/📊️report`, `🧊️model/🪟️windows/🧊️model`; viewer `👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️model` | same |
| Tools | `🧊️model/🛠️tools/✂️mesh-edit`, `🧊️model/🛠️tools/🏗️reconstruction` | same |
| Panels | `✏️editor/📌️panels/`: ⏯️run, ⚙️parameters, ✂️mesh, ✅️quality, 🎯️calibration, 🏃️tracks, 📐️align, 📤️export, 📦️packages, 🗂️media | same |
| Parameter groups | setters `setIngestParams`, `setFeatureParams`, `setMatchParams`, `setSfmParams`, `setDenseParams`, `setMeshParams`, `setMotionParams`, `setGeoParams` (retained list) | same |
| Presets | `✏️editor/🧰️kit/🎚️params/🎛️presets/🔣️.json`: `fast` (line 4), `balanced` (34), `detailed` (64). Fast: stride 10, 80 frames, 1200 px, 2000 features, dense low/50k, voxel 8 mm, 100k triangles, texture 1024. Balanced: 5, 200, 1600 px, 4000, medium/100k, 5 mm, 200k, 2048. Detailed: 3, 300, 2400 px, 8000, high/400k, 3 mm, 600k, 2048 | same |
| Export formats | `✏️editor/🧰️kit/📦️mesh-files/🦀️.rs:894-902` `MESH_FILE_KINDS` (7): OBJ zip with texture, STL binary, PLY mesh, PLY coloured cloud, 3MF, GLB with texture, LAS coloured cloud | same |
| Import formats | `🚪️io/📥️import/🧩️deserializers/🗿️artifacts/`: las, dwg, png, json, txt, stl, dxf, obj, gltf, ply | same |

Differences R vs L (the only 8 files):
- `S/✏️editor/🧵️reconstruction-session/🛰️provisional-view/🦀️.rs`: R lines 49-50 use `step_by` for points and cameras. L lines 13-34 add `uniformly_sample`, used at L lines 72-73. L also has `🔢️sampling.json` and a unit test at `🧪️tests/🔬️unit/🦀️.rs` (L lines 1394-1424). Only in L.
- `S/🚪️io/💾️binary/🧬️mutations/🦀️.rs`: L lines 12-15 add a `📤️original` module (`BorrowedCreateAssetWire`) and two test fixtures. Only in L.
- `🏭️bridge/Cargo.lock` and `🗿️artifacts/📸️remodeling/Cargo.lock`: lock entries differ in both directions. R has `semio-s-artifact-remodel-remodeling-cmd-view` and `-camera` (lock lines about 9890, 9957) that L lacks. L has `semio-framework-pack`, `-shared-utf8`, `-async` lines that R lacks.

## 2. Staged tracks in `~/.rb/work` against R and L

Method: for each file under `<track>/new`, the lines not in `work/base` were compared with R and L by exact trimmed line (lines of 25+ characters). Status "both" means at least 90% of them appear in both trees.

Summary by track (counts from `all.json`, 896 files):

| Track | Status in R / L | What it is | Notes and test state |
|---|---|---|---|
| engine (`engine`, `quality`, `priors`, `turns`, `digest-chunk`) | 209 + 117 + 8 + 12 "neither" (mostly new files) | cameras and placement, dense sources, region rule, lattice, capture priors, sparse stages, turn slices | `📓️engine-priors-2026-12-24.md`: types "not yet implemented or compiled". Plan 25 Dec 01:34: camera accuracy laws red (completeness 0.83 and 0.878 against 0.9; p90 0.21 against 0.1). Round 4 (02:40) has no result in the notes. Quality: "never compiled" (plan). Turns and digest-chunk: next round, no result. |
| runtime `new-camera` (pointer camera) | "both" for the marker test `engagement_pointer_commands_carry_the_live_camera` (R=1, L=1, P=1) | live camera in World3d pointer payload | Plan 24 Dec: TS half landed, Rust half by remodel-tools 17:32. Treat as landed. |
| runtime `new-reload` / shell | 5 R-only, 1 partial, many both | reload notice, interrupted runs, browser documents, saved-state document size | Shell R-only files: `🏪️store/👷️worker/📁️folder/✍️write/🟦️.ts`, `🏛️ShellHost/🗃️browser-documents/🟦️.tsx`, `🗄️shell-uri-documents/🔸️open-document/🟦️.ts`, `🛠️ShellHelpers/💾️saved-state/📏️document-size/🟦️.ts`. L lacks these. Note `📓️shell-2026-12-24.md` lists the reload notice as landed. |
| tools, tools2–6, toolsd, toolss (editor tools, panels, presets, mesh edit, export) | tools: 4 both, 5 neither. tools2: 22 neither (modes 5, mesh-export 3, panels/export 1). Others 2–5 neither | guidance, presets, mesh editing and export panel, display modes, alignment, region | Their `retained-commands` and `unit` files still say 61 routes. R and L say 64. These staged copies are therefore older than live, so most "neither" lines are stale. Plan 17:10 and 17:43: batch one and two landed, lib tests 90/90 and 112/112, editor integration 137/143 and 2 known failures. |
| reopen, reopen-speed, reopen-hydrate, reopen-retire, reopen-history, ready-tool | mostly both (reopen-speed 27 both, reopen-hydrate 5, reopen-retire 6, ready-tool 5). Exceptions below | reopen after reload (fixes the 30 s RetireHistory stall), hydration, ready tool | Laws green 25 Dec 01:37 (GLB 3 polls, 24 photos 14 polls, 22 s unoptimised). Not proven in browser (plan). |
| trace-retire, run-trace | trace-retire 10 both, 1 R-only. run-trace 16 both, 1 R-only | quick Dismiss, run trace visibility | trace-retire green 25 Dec 02:33 (release 132 turns, Dismiss 6 turns, new run 190). Stays in rm (plan). R-only: `🧰️framework/.../⚛️reactor/🏃️runtime/🧰️ops/🧾️typed-operations/🦀️.rs`. L lacks it. |
| digest-chunk | 1 R-only (`🔏️borrowed-digest/🦀️.rs`), 1 partial test | borrowed digest for chunks | Staged, no test result in notes. |

Exceptions where L and R disagree in the reopen track:
- `reopen-speed`: R-only `🏪️store/⚙️engine/📥️lifted/🏪️store/🌱️runtime-seed-construction-and-owned-close/🦀️.rs` and `📑️delegating-operations-and-publication/🦀️.rs`. L-only `🔌️plugin/🧵️instance/📄️docs/🦠️envelope/📥️staging/🪜️maintenance-ladder/🦀️.rs`.
- `reopen`: L-only `🔌️plugin/🗃️document/🗄️document-archive-load/📥️paged-parent.rs`. R lacks it.

Count of files not in R and not in L (new or changed, "neither"): engine 209, quality 117, tools2 22, others 1–12 each.

What the user would gain from the unlanded items (ordered later in section 4).

## 3. Web shell: P (`~/.rb/pg`) against L, for the release overlays

### 3a. Release overlays (`🐍️release-build-1226.sh`)

Method: string literals of each overlay were extracted (`overlay_literals.py`) and their role (old or new side of a replacement) was taken from the AST (`roles.py`). Each new side was searched in P and L (`found-P.txt`, `found-L.txt`). Result per overlay (`roles.json`):

| Overlay | New side in P only (applied to P, absent from L) | New side in both (landed) |
|---|---|---|
| `🐍️release-web-overlay-1226.py` | 10 | 5 |
| `🐍️release-menu-focus.py` | 8 | 4 |
| `🐍️release-overlay-1226.py` | 1 | 2 |
| `🐍️release-kept-readback-binding-1226.py` | 0 | 2 |
| `🐍️release-optimizer-custody.py` | 0 | 1 |
| others | 0 | 0 |

P-only items in `release-web-overlay-1226.py` (line numbers of the overlay):
- 46-61: `browserFolderHasExclusiveWriterV1` (browser commit relay). Writer is exclusive only when the folder has no writer. Imports from `📁️folder/🌐️browser` and `🚦️document-status` (`followsCommittedBrowserArchiveV1`, lines 54, 59, 60). L lacks these.
- 107-128: `World3dHoverSyncContext` in the layout (`Layout/🟦️.tsx`, `🪟️window-view-store`). Hover sync for the World3d view. L lacks it.
- 182: media export operation inspection (`SubmitMediaExport`, `PollMediaExport`). L lacks it.

P-only items in `release-menu-focus.py` (lines 25-47): return-focus target for menus that stay open (`returnFocusRef`, `focusReturnRef`). L lacks it.

`release-kept-readback-binding-1226.py` lines 58, 65: `documentArchivePorts` and `readBack.archive` are both landed (in P and L).

Build-only overlays (`release-optimizer-custody.py`, `release-emitter-pin.py`, `release-native-folder-1226.py`) are mostly build plumbing. Their literals are in both.

Hash guards (checked with sha256 of the target files):
- `release-web-overlay-1226.py` folder exchange (`🔌️PluginRuntime/📥️folder-archive/🟦️.ts`): P matches the reviewed hash `cc5a4f6d…`. L is `059bd305…` (drifted). The overlay will refuse on L as it stands.

### 3b. Pinned overlays in the ticket

| Overlay | P | L | Evidence |
|---|---|---|---|
| `pinned-world-camera-overlay.ts` (World3dHost host `🟦️.tsx` and `⌨️keyboard/🟦️.ts`) | applied: host `dbbdd4ed…`, keyboard `eb659176…` (the "applied" hashes in the overlay) | keyboard `6dda3256…` (the pre-state the overlay accepts as "live"). Host `aebd882a…` matches neither the original `57bd8ced…` nor applied: drifted | overlay line 12-13. Note `📓️pinned-world-camera-overlay.md`: applied 07:51 UTC. `pinned-world-camera-mount.test.tsx` passed (one test) and WebKit keyboard journey passed 09:25 UTC (`📓️pinned-world-camera-mount.md`). L does not have the camera keys. |
| `pinned-terminal-overlay-candidate.ts` (typed-result, turn-settle, document-load-effects) | applied: `typed-result` = `resultHashes[0]` `d201d481…`. `turn-settle` and `document-load-effects` at their result hash | `typed-result` `9c7370e2…`, neither initial nor result: drifted. Not applied | candidate lines 14-16. Note `📓️pinned-import-terminal-candidate.md` still says "unapplied patch": stale for P. |
| `pinned-import-barrier.ts` (`waitForImportTerminal`) | referenced from P's `🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts` | not referenced anywhere in L's framework | `pinned-import-barrier.ts` is 2.5 KB and has its own test `🧪️pinned-import-barrier.test.ts`. |
| `📜️pinned-import-progress-overlay.mjs` (TaskManager, ShellHost files) | not applied: P still at the original hashes (`e5216de6…`, `c4854…`, `e0de07c0…`, `3b9e4a44…`) | drifted (`f06e62e1…`, etc.) | Its `expected` list (line 59) holds the applied hashes. Test `🧪️pinned-import-progress-overlay.test.ts`. |
| `📜️pinned-opening-progress-overlay.mjs` (document-event-messages, hub-port-and-document-backbone, browser-documents) | not applied: P at the original hashes | drifted | Expected list line 33. Test `🧪️pinned-opening-progress-overlay.test.ts`. |
| `pinned-terminal-transaction.mjs` and `-test.mjs` | no hash guards | not checked | Helper for the terminal overlay. |

Non-overlay checks on P:
- `toolRunShowsTrace` (run-trace TypeScript) occurs in R (3 files) and L (2 files) but in P 0 times (`found` in `P/🧰️framework` and `P/✏️s`). P lacks the run-trace visibility code.

## 4. Unlanded items worth shipping, by user value

1. Reopen after reload (brief's known failure: 8 MB, 36-photo reconstruction does not come back after reload). Laws green 25 Dec. Missing in L: `reopen-speed` R-only store lifted files, `reopen` paged-parent (L-only, R lacks it), and `trace-retire` R-only `typed-operations`. Ship as one three-way landing (base, live, R) and rebuild. Not yet proven in browser.
2. Quick Dismiss and run trace (`trace-retire`, `run-trace`): green in rm, release 132 turns, Dismiss 6 turns. Needs the `typed-operations` file landed into L.
3. Web shell P-only UI fixes: browser commit relay and folder writer rule, World3d hover sync, media-export inspection, menu return focus. Applied in P only. Test state: not in notes for L. Must be landed into L, or P will drift.
4. World3d camera keys (`pinned-world-camera-overlay`): tested in P (mount test, WebKit journey 09:25). L still lacks it. L keyboard and host drifted, so re-review is needed before applying.
5. Terminal overlay and import barrier (import completion): P applied. L drifted. Test: `🧪️pinned-ack-fanout.test.ts` covers the fanout alone; the real settle loop is not run (note).
6. Import and opening progress overlays: not applied in P, drifted in L. Their tests exist. Shipping these gives visible progress for large imports.
7. Engine cameras and placement (`engine`): 96+ changed and 113 new files, red accuracy laws (25 Dec 01:34). Shipping needs the round-4 result, which is absent. Gain: more scenes with cameras placed (the quality note lists three scenes with "no camera could be placed").
8. Provisional view uniform sampling (L-only): samples points and cameras evenly across the whole extent instead of a step prefix (R:49-50). Small gain. Unit test present in L, no run note: untested.
9. Capture priors types (`priors`): interface only, not compiled (note). Untested.
10. Quality, turns, digest-chunk (`quality`, `turns`, `digest-chunk`): staged, not compiled, no results. Untested.
11. Tools batch two (export progress and Cancel, alignment, region, face selection) is reported landed (plan 17:43). Remaining "neither" lines in `tools2` are probably stale copies. Verify before shipping.

## 5. Risks

- R and L diverge in 8 files and in both lockfiles. R is the component source, so live-only fixes (provisional sampling, `paged-parent`, `importModel` lock entries) are not in the component. A rebuild from R would silently drop them.
- Hash-guarded overlays refuse on drifted files. L's `folder-archive`, World3d host, terminal `typed-result`, `TaskManager` and ShellHost files are not at the reviewed hashes. Applying the overlays to L fails until re-reviewed.
- P contains overlay patches that L does not. A later rebuild from L (without the overlays) loses them.
- Staged copies older than live (tools family still expects 61 routes; R and L expect 64, `S/✏️editor/🧪️tests/🔬️unit/🦀️.rs:463`). Their "neither" lines are not unfinished work.
- The terminal candidate note is stale (says unapplied, P has it applied).
- Machine load was about 30 during the audit. Greps with long timeouts gave partial results (`btj2ojq1c` output: `funded`, `borrowed-digest` and others were not finished).
- Nothing was compiled or run. All statements are from file reads, hashes and notes.

## 6. Corrections after the marker search finished (`btj2ojq1c`)

Marker counts (files containing each name; R, L, P):
- `PosePrior` 2, 2, 2: the capture-prior type names are in R and L. Section 2 ("interface only") is out of date for the names. The staged behaviour is still not in R or L (`ViewReach` 0, 0, 0).
- `followsCommittedBrowserArchiveV1` 3, 0, 3 and `browserFolderHasExclusiveWriterV1` 4, 0, 3: the browser commit relay is in R and P, not in L. Section 3a called it P-only. Correct statement: R and P have it, L does not. Since R is the component source, the component already carries it.
- `World3dHoverSyncContext` 5, 3, 4: L does have the name in 3 files. The specific overlay lines (web-overlay lines 107-128) are absent from L. Section 3a's "L lacks it" is too strong.
- `waitForImportTerminal` 0, 0, 1: confirmed P-only.
- `toolRunShowsTrace` 3, 2, 0: confirmed, P lacks it.
- `operation_progress_total` 7, 7, 7 and `memoryCeiling` 12, 8, 8: export progress and run ends are in all three trees.
- `borrowed-digest` 1, 1, 1: the digest helper is in all three trees, so the digest-chunk item is partly landed. Its staged R-only file is only the one line difference.
- `HISTORY_HEAD_MAXIMUM_LATER_EDITS` 7, 7, 4: P has fewer uses than R and L.

Note on job `bcaha3ccv`: it ran the same marker list under `timeout 40`, which killed grep on the large trees. Its zeros (for example `PosePrior`, `memoryCeiling`, `followsCommittedBrowserArchiveV1`) are not evidence of absence. Only `btj2ojq1c` (no timeout) counts; section 6 uses it.
