# 🧭 Landing audit: CAD-next and native-viewport patches against the live tree (2026-12-24)

Read-only audit. No source file was edited and no git command was run. Checks are by reading and by the script below; nothing was compiled or run.

- Script: `T/production/patch-landing.py` (stdlib only). It decodes git's quoted octal paths, reads `---`/`+++` headers when there is no `diff --git` line, and counts hunks by their post-image (context plus added lines), which must be contiguous in the live file.
- Run: `python3 -I T/production/patch-landing.py <patch>...`. Raw output of the run used here: `/private/tmp/claude-501/s/558858879920/scratchpad/landing.txt`.
- Hunk states: **LANDED** the post-image is contiguous in the live file. **LINES-PRESENT-CONTEXT-CHANGED** every added line exists in the file but not as this block. **BASE-INTACT** the pre-image is there and the change is not (pending). **CHANGED-OR-MOVED** neither is there (live diverged, or the code moved). **FILE-ABSENT** the file does not exist at the patch's path.
- Each file also gets `added present/total` (line-set match) and `removed still present/total`. Removed-line survival matters for the carve-outs, which only move text.
- Caveats: the line-set match is inflated by common lines such as `}`. The cad-next patches are cumulative (02 applies after 01, 03 after 02), so a BASE-INTACT count on a file shared by two of them is measured against the pre-change base and means little there. The feature-level evidence (absent files, absent keys) is the stronger signal.
- Live tree: `/Users/ueli/Documents/semio`. Excluded from the overlay comparison: `node_modules`, `target`, `generated`, `dist`.

## 1. Verdicts per patch

Counts are from the script: `added present/total`, `removed still present/total`, and hunks by state.

| Patch | Verdict | Evidence |
|---|---|---|
| `cad-next/01-solid-edge-fillet-chamfer.patch` | **not landed** | 0 of 16 new files exist. Added lines 1,237/5,507, removed still present 477/556. Hunks: 0 landed, 157 base intact, 31 changed or moved, 16 file absent, 2 lines present. No live hit for `solid-edge`, `picked-edges`, `blend-analysis` or `edge-blend`, so the feature is absent, not replaced. The live blend folder has been reorganised since 23 Dec (`⏱️blend-job`, `🔪️face-surgery`, `🔺️blend-corners`, `🩹️blend-patches`, `🧭️corner-radii`, `🫧️corner-canal`). |
| `cad-next/02-press-drag-release.patch` | **not landed** | 0 of 4 new files exist. Added 300/1,416, removed still present 268/270. No `"release": "click"` in the live interaction spec (0 hits). Live has `worldPointerUp` in the framework cursors (7 hits), but no `world-pointer-up` command in the CAD tree (0 hits). Depends on 01 in shared files. |
| `cad-next/03-live-result-preview.patch` | **not landed** | 0 of 10 new files exist. Added 363/2,775, removed still present 278/334. Hunks: 2 landed, 128 base intact, 66 changed or moved, 12 file absent, 4 lines present. No `previewResult`, `preview-result` or `🔮️result` (0 hits). The BREP part overlaps the live `🛠️operations/🔀️boolean/⏳️resumable-boolean-job`, which already has phases and progress. This needs a decision (see section 4). Its `T/simulate-interaction.py` hunks are also not in. |
| `cad-next/03-hub-lock-file.patch` | **landed** | The one added line (`semio-framework-job`) is in `🌎️hub/Cargo.lock`. Context moved. |
| `cad-next/04-no-pick-candidates.patch` | **not landed** | `pick_target_preview_items` is still in `🎭️modes/✏️edit/🦀️.rs` (2 hits). Removed lines still present 74/74. The patch's own note makes it wait for native `01-tool-pick`, which has not landed. |
| `cad-next/05-brep-engine-carve-out.patch` | **not landed** | Added 3/224, removed still present 640/730. Its one new file is absent, and 3 hunks are in files absent from live. The live `native-registry` already has `⏱️operation-jobs` (129 lines the overlay lacks, 56 the overlay has), so the move target has diverged; a rebase is needed. |
| `cad-next/05-lock-files.patch` | **landed** | 44/44 added lines present, 0 removed, in 22 `Cargo.lock` files. |
| `cad-next/06-cad-editor-carve-out.patch` | **not landed** | Added 2/32, removed still present 25/25. `📣️fault-notices`, `🔧️config-store-preparation` and `🗄️artifact-store-preparation` are still in the editor, not in `kit`. |
| `cad-next/06-hub-lock-file.patch` | **partly landed** | Both added lines are present (`semio-s-artifact-cad-cad-mutations`, `semio-framework-value-native-decoding-loan` in `-kit`). The removal is not: `semio-framework-value-native-decoding-loan` is still listed at `🌎️hub/Cargo.lock:3883`. |
| `native-viewport/00-interaction-carve-out.patch` | **not landed** | Two new files absent (`🌉️bridge/🗺️terrain-overlay`, `🌉️bridge/🚚️relocate-and-drop`). Removed still present 299/301, added 6/317. The live world was reorganised: `🧵️interaction/🌪️vortex-relocate-and-terrain` is still there and `🧲️cursors` has `🎯️ray-and-component-pick`, `🔲️marquee`, `🕹️gumball-and-brush`. Hunks: 10 base intact, 3 changed or moved, 2 file absent, 5 lines present. |
| `native-viewport/01-tool-pick.patch` | **not landed** | Four new `🎯️tool-pick` Rust files absent. Added 57/1,110, removed still present 30/33. The TypeScript World3dHost already has `🎯️tool-pick/🪝️use-tool-pick` and the CAD tree has `worldToolPick`, so the TS side is live. The Rust/wgpu side is not: the world cursors and interaction have no tool-pick arm. This is not superseded. |
| `native-viewport/02-shell-pointer-carve-out.patch` | **partly landed** | Added 53/469, removed still present 446/474. 3 hunks landed, 29 base intact, 3 changed or moved, 7 lines present. Most changed hunks are `use` lines whose crate names differ now (e.g. `semio_renderer_wgpu_shell_*`), so the code moved rather than vanished. |
| `native-viewport/03-value-row-focus.patch` | **partly landed** | Added 55/186, removed still present 11/12. 11 hunks base intact, 1 changed. Not landed as a unit. |
| `native-viewport/04-action-line-parity.patch` | **partly landed** | Added 118/460, removed still present 15/31: 16 of the removed lines are gone. 24 hunks base intact, 16 changed or moved. |
| `native-viewport/05-shell-actions-carve-out.patch` | **partly landed** | Added 85/496, removed still present 399/467. 5 hunks landed, 21 base intact, 5 changed or moved, 9 lines present. |
| `native-viewport/06-shell-pointer-second-carve-out.patch` | **partly landed** | Added 289/639, removed still present 601/623. 1 hunk landed, 31 base intact, 10 changed or moved, 5 lines present. |

Totals: cad-next, 2 landed (03-hub-lock, 05-lock-files), 1 partly (06-hub-lock), 6 not landed (01, 02, 03, 04, 05, 06). Native-viewport, 0 landed, 5 partly (02 to 06), 2 not landed (00, 01).

Full per-file counts are in the appendix (section 6).

## 2. Changed hunks: moved, superseded or rewritten?

For every CHANGED-OR-MOVED or FILE-ABSENT hunk (216 across all 13 patches) the first long removed or context line was searched in the distinct lines of the live framework, CAD and hub trees. Result: 103 hunks have their expected text still somewhere in the live tree (moved or partly superseded), 113 have no match (rewritten). The probe is a heuristic: it finds text, not meaning. Raw result: `/private/tmp/claude-501/s/558858879920/scratchpad/changed-probe.txt`.

- In the native-viewport patches most changed hunks are `use` lines and focus-action code. The crate names they import have changed, so the code moved. Those hunks should be re-derived against the new names, not dropped.
- In `cad-next/01` the changed hunks are in the blend files that were reorganised. In `03` they are in the interaction, editor and boolean files. These are the ones to reconcile by hand.
- No changed hunk was judged superseded by a different, newer implementation of the same feature, except as noted for 03's boolean job (section 4).

## 3. Overlay vs live

Overlay: `/Users/ueli/.l/3f08/st-agent-581eb8`. Read only; no write, and its `.land-overlay` and `.attempts` files were not touched. Its files are a snapshot from 22 Dec 23:22. Live is newer, so most differences are live-side newer code, not features the overlay has lost. Per tree, from `diff -rq` and a line diff of each differing file:

**CAD plugin (`✏️s/🔌️plugins/📐️cad`), 42 files differ, 10 directories only in live.**
- Live has, the overlay lacks: DWG, DXF and PLY serializers and deserializers (`🚪️io/📤️export/🧵️serializers/🗿️artifacts/`, `🚪️io/📥️import/🧩️deserializers/🗿️artifacts/`), `🚪️io/🕸️hubs`, `🚪️io/🧾️formats`, `🚪️io/🧪️tests/🔮️third-party-readers`, `🚪️io/🧪️tests/🧫️fixtures`.
- Overlay has, live lacks: no directories. Overlay-only lines exist in the same io files (e.g. `🚪️io/🦀️.rs`: 180 lines), which are older text that live replaced, not features.
- Extensions `aec-building`, `aec-building-structure`, `spatial-shape`, `aec-building-energy`: `🧩️component/🔣️.json` has `appChannelVersion` 25 in live and 26 in the overlay. The overlay file is the newer one by mtime.

**Hub compositions (`🌎️hub/🧩️compositions/📐️cad`), 2 files differ.**
- Overlay has, live lacks: a `worldToolPick` action ("Pick Tool Operand", 265 lines) in `🧩️component/🔣️.json`. The overlay file is newer by mtime. Live has no `worldToolPick` in the hub (0 hits). One `destructive` flag also differs (line 262: live false, overlay true).
- Decision needed before landing either side.

**BREP (`🧰️framework/🔨️modules/🧊️3d/📐️brep`), 80 directories only in live, 3 only in overlay.**
- Live has, the overlay lacks, grouped by feature: blends (`🛠️operations/🎨️blend/` with `⏱️blend-job`, `⚪️variable-corner`, `🌀️corner-three-radii`, `📐️exact-pcurves`, `🔗️tangent-chain`, `🕳️hole-clearance`, `🚫️refusal`, `🧭️corner-radii`, `🫧️corner-canal`, `📦️packages`); holes (`⏱️operation-jobs/🕳️holes`, `🕳️hole-contacts`, `🪜️staged`); booleans (`🔀️boolean/⏳️resumable-boolean-job`, `🌐️whole-spheres`, `🧵️stitch`, `🪜️stage`, `🧮️set`, `🍃️sheets`, `🧪️tests/🔬️plane-cuts|screening|stepped|stitching|whole-spheres`); offset (`↔️offset/🔷️convex`, `🚫️refusal`, `🧭️supports`); sweep (`🧭️orientation`, `🔬️placement`); queries (`📍️location`, `📐️general-distance`, `📦️axis-bounds`, `🧩️chunked` validation, `🏄️surfaces` intersections, `🩹️adjustments` and `💧️watertight` tessellation, `📏️measurement-laws`); `⚙️engine/🎯️one-shot-solving`, `🗃️session`, `📦️mesh-io/📥️triangle-read` and `🧲️weld`, `📸️representation/➰️curve/🌀️helix`, `🛠️operations/✏️editors`.
- Overlay has, live lacks: `⚙️engine/⏱️operation-jobs/🧪️tests/🔬️unit`, `⚙️engine/🧪️tests/♻️retention`, `⚙️engine/🧪️tests/🥣️companion`. Live moved or removed these.
- No BREP file is newer in the overlay by mtime.

**OS world (`🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world`), 35 files differ, 5 directories only in live, none only in overlay.**
- Live has, the overlay lacks: `🎛️host/🧪️tests/🧫️fixtures`, `🗃️model/🧪️tests/🧫️fixtures`, `🗃️model/🧱️instance-batch`, `🧩️components/🔐️gumball-lock`, `🧩️components/🫥️occlusion`.
- Overlay has, live lacks: nothing as a directory. Four files are newer in the overlay by mtime: `🧱️scene/📡️asset-io/🦀️.rs`, `🧱️scene/🥽️brush-lod-and-style/🦀️.rs`, `🗃️model/🏷️source-layers/🦀️.rs`, `🎛️host/🧰️testkit/🦀️.rs`. The brush-lod file has 57 lines only in live and 0 only in the overlay, so its mtime is misleading. Check before landing anything from the overlay.

Among the overlay-only lines I looked at, the clear cases of the overlay being ahead are the `worldToolPick` hub action and the `appChannelVersion` 26 bump. The rest are older text that live has replaced, as far as the line counts show. The four `.descriptor.semio` files are binary and were not compared.

## 4. Decisions the landing needs

1. **03 BREP resumable boolean.** The patch adds resumable union and intersection planners in `🔀️boolean/⏱️jobs` (2 hunks pending, 5 of 15 added lines present). Live already has `⏳️resumable-boolean-job` with phases `Imprint`, `ApplyA` and progress. Recommendation: build the live preview on the live job and drop the duplicate planner from the patch. Not verified: whether the live job meets the 2 ms slice requirement.
2. **Overlay hub `worldToolPick` action.** Decide whether the hub composition gains the action (the CAD side already has it) before the overlay is compiled into live.
3. **Overlay `appChannelVersion` 26 vs live 25** for the four aec/spatial/energy extensions. Pick one; live's 25 is the value in the tree.

## 5. Work still to land, in order

Each step needs a rebase against the live layout, not a plain apply. The patches were made on 23 Dec and the live tree has moved; `git apply` is not usable here (the brief reports it failing both ways), and the native-viewport note's `rebase-patches.py` is the existing tool for this.

0. **Finish the lock files.** Remove `semio-framework-value-native-decoding-loan` from the `-editor` package in `🌎️hub/Cargo.lock` (line 3883 region) and in the CAD `Cargo.lock`. The rest of the lock files are landed (03, 05, 06-hub addition).
1. **Native viewport, rebased on live, in this order:**
   1. `00-interaction-carve-out`: create `🌉️bridge/🗺️terrain-overlay` and `🌉️bridge/🚚️relocate-and-drop` against the current `🧵️interaction` and `🧲️cursors` layout.
   2. `01-tool-pick`: add the four Rust `🎯️tool-pick` files and the `worldToolPick` arm to the world cursors and interaction, matching the TS World3dHost lane that is already live.
   3. `02` → `03` → `04` → `05` → `06` shell carve-outs and value-row and action-line work, each re-derived against the current crate names (`semio_renderer_wgpu_shell_*`).
2. **CAD next, in order, each after the previous:**
   1. `01-solid-edge-fillet-chamfer`: rebase onto the live blend module; create the 16 new files; include `T/simulate-interaction.py` and `T/verify-simulator-fixtures.py` hunks.
   2. `02-press-drag-release`: after 01 (shares the simulator and interaction spec).
   3. `03-live-result-preview`: after 02; reconcile the BREP part with `⏳️resumable-boolean-job` (decision 1); keep `03-hub-lock-file` (landed).
   4. `04-no-pick-candidates`: only after native `01-tool-pick` has landed, so both viewports pick; then remove `pick_target_preview_items`.
   5. `05-brep-engine-carve-out`: after 03; rebase onto the live `native-registry` `⏱️operation-jobs`.
   6. `06-cad-editor-carve-out`: after 05; move `📣️fault-notices`, `🔧️config-store-preparation`, `🗄️artifact-store-preparation` into `kit`; finish the hub lock removal in step 0.
3. **Overlay reconciliation** (not a landing): decisions 2 and 3 in section 4, then the overlay can be compiled and compared again. Do not copy overlay files into live without checking the mtime and line differences in section 3.

After each step, re-run `python3 -I T/production/patch-landing.py <patch>` to confirm the state moved. It does not replace a compile or the tests, which were not run here.

## 6. Appendix: per-file state

Generated by `T/production/patch-landing.py`. Only files that are not fully landed are listed. Hunk numbers are 1-based within the file's hunks in the patch.


#### `cad-next/01-solid-edge-fillet-chamfer.patch`

Files 57; new files 16, of which present in live: 0.

| file (repo-relative) | added present/total | removed still present/total | landed hunks | pending hunks (base intact) | changed or absent hunks | lines there, context moved |
|---|---|---|---|---|---|---|
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/simulate-interaction.py` | 10/208 | 20/20 | – | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25 | – | – |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/verify-simulator-fixtures.py` | 1/13 | 1/1 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🦀️.rs` | 13/28 | 0/0 | – | 1, 2, 3 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🧫️fixtures/🎨️edge-blends/🐍️oracle.py (new)` | 0/163 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🧫️fixtures/🎨️edge-blends/🔣️.json (new)` | 0/16 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🧫️fixtures/🔢️figures/🐍️oracle.py` | 0/25 | 0/0 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🧫️fixtures/🔢️figures/🔣️.json` | 0/25 | 1/1 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧬️schema/🔣️.json` | 118/150 | 4/4 | – | 1, 2, 3, 4, 5, 6, 7 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🎰️interaction-state/🎨️edge-blend/🗣️refusals/🟦️.ts (new)` | 0/16 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🎰️interaction-state/🎨️edge-blend/🟦️.ts (new)` | 0/418 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🎰️interaction-state/🎨️edge-blend/🧊️scene-solids/🟦️.ts (new)` | 0/277 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🎰️interaction-state/🟦️.ts` | 0/4 | 6/6 | – | 1, 2, 3 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🎰️interaction-state/🧲️scene-index/🟦️.ts` | 3/25 | 0/0 | – | 1, 2, 3, 4 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🖼️display-model/🟦️.ts` | 2/14 | 3/3 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🟦️.ts` | 1/11 | 4/4 | – | 1, 2, 3, 4, 5, 6 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🧪️tests/🧪️semio-tech-cad-js-edge-blends/🟦️.ts (new)` | 0/227 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🧪️tests/🧪️semio-tech-cad-js-interaction-richness/🟦️.ts` | 0/4 | 2/2 | – | 1, 2, 3 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🖼️display/📐️annotations/🟦️.tsx` | 6/11 | 0/0 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🖼️display/🟦️.tsx` | 0/3 | 1/1 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/〰️curves/🦀️.rs` | 0/4 | 4/4 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🎨️edge-blends/🦀️.rs (new)` | 0/194 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🏁️commits/🦀️.rs` | 3/18 | 5/5 | – | 1, 2, 4, 5 | – | 3 |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🏗️construct/🦀️.rs` | 4/23 | 16/16 | – | 1, 2, 3 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🔎️index/🦀️.rs` | 6/21 | 0/0 | – | 1, 2, 3, 4 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🖼️display/🦀️.rs` | 8/28 | 2/2 | – | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🚫️refusal/🦀️.rs` | 0/13 | 1/1 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🦀️.rs` | 10/47 | 4/4 | – | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🎨️edge-blends/🦀️.rs (new)` | 0/185 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🔬️unit/🦀️.rs` | 0/2 | 0/0 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧾️commits/🦀️.rs` | 0/2 | 2/2 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🗿️artifact/🏃️interaction-runtime/🎚️commit-params/🟦️.ts` | 0/7 | 1/1 | – | 1, 2, 3 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🗿️artifact/🏃️interaction-runtime/🎨️blend/🟦️.ts (new)` | 0/31 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🗿️artifact/🏃️interaction-runtime/📏️selection-records/🟦️.ts` | 0/5 | 3/3 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🗿️artifact/🏃️interaction-runtime/🟦️.ts` | 0/3 | 0/0 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🧱️hosted-openings/🦀️.rs` | 3/20 | 0/0 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🦀️.rs` | 2/7 | 2/2 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/🍥️fillet.json` | 500/732 | 50/50 | – | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/🪓️chamfer.json` | 478/722 | 40/40 | – | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15 | – | – |
| `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/📐️geometry/🎰️interaction-spec/🟦️.ts` | 0/5 | 0/0 | – | 1, 2, 3, 4 | – | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🎨️solid-edges/🦀️.rs (new)` | 0/38 | 0/0 | – | – | 1 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🦀️.rs` | 0/5 | 0/0 | – | – | 1 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧪️tests/🎨️solid-edges/🦀️.rs (new)` | 0/138 | 0/0 | – | – | 1 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧪️tests/🦀️.rs` | 1/3 | 0/0 | – | 1 | – | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/🚨️error/🦀️.rs` | 15/75 | 0/0 | – | 1, 2, 3 | – | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/⏱️blend-job/🦀️.rs` | 5/51 | 18/42 | – | 2 | 1, 3, 4, 5, 6, 7, 8, 9 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/✅️blend-validation-and-geometry/🦀️.rs` | 2/21 | 24/44 | – | – | 1 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/📈️blend-pcurves/🦀️.rs` | 0/4 | 3/4 | – | – | 1, 2 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/🔎️picked-edges/🦀️.rs (new)` | 0/77 | 0/0 | – | – | 1 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/🔪️face-surgery/🦀️.rs` | 5/83 | 45/65 | – | 1, 6, 7 | 2, 3, 4, 5, 8, 9 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/🔺️blend-corners/🦀️.rs` | 18/109 | 93/102 | – | 5 | 1, 2, 3, 4 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/🦀️.rs` | 1/28 | 12/14 | – | 1, 3 | 2, 4, 5 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/🧪️tests/🔬️unit/🦀️.rs` | 10/45 | 18/18 | – | 1, 2 | – | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/🧪️tests/🧫️fixtures/🎨️solid-edges/🐍️oracle.py (new)` | 0/411 | 0/0 | – | – | 1 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/🧪️tests/🧫️fixtures/🎨️solid-edges/🔣️.json (new)` | 0/58 | 0/0 | – | – | 1 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/🧪️tests/🧫️fixtures/🎨️solid-edges/🔮️opencascade.mjs (new)` | 0/101 | 0/0 | – | – | 1 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/🧭️blend-analysis/🦀️.rs (new)` | 0/434 | 0/0 | – | – | 1 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🎨️blend/🩹️blend-patches/🦀️.rs` | 12/119 | 92/95 | – | 6, 7 | 1, 2, 3, 4, 8, 9 | 5 |

#### `cad-next/02-press-drag-release.patch`

Files 45; new files 4, of which present in live: 0.

| file (repo-relative) | added present/total | removed still present/total | landed hunks | pending hunks (base intact) | changed or absent hunks | lines there, context moved |
|---|---|---|---|---|---|---|
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/simulate-interaction.py` | 5/78 | 7/7 | – | 2, 3, 4, 5, 7, 8 | 1, 6, 9 | – |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/verify-simulator-fixtures.py` | 1/39 | 0/0 | – | 2 | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🦀️.rs` | 3/10 | 0/0 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🧫️fixtures/🔢️figures/🐍️oracle.py` | 0/33 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🧫️fixtures/🔢️figures/🔣️.json` | 0/21 | 0/1 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🧫️fixtures/🤏️drags/🔣️.json (new)` | 0/29 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧬️schema/🔣️.json` | 1/3 | 0/0 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⌨️command-from-action/🦀️.rs` | 0/3 | 2/2 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🎰️interaction-state/🟦️.ts` | 1/8 | 3/3 | – | 2 | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🎰️interaction-state/🤏️pointer/🟦️.ts (new)` | 0/32 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🟦️.ts` | 0/2 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🧪️tests/🧪️semio-tech-cad-js-drags/🟦️.ts (new)` | 0/100 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🧪️tests/🧪️semio-tech-cad-js-interaction-richness/🟦️.ts` | 0/4 | 1/1 | – | 1 | 2 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🔎️index/🦀️.rs` | 2/8 | 1/1 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🦀️.rs` | 7/56 | 1/2 | – | 2, 3 | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🔬️unit/🦀️.rs` | 0/2 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🤏️drags/🦀️.rs (new)` | 0/81 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🗿️artifact/🏃️interaction-runtime/🟦️.ts` | 15/41 | 0/0 | – | 2 | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🦀️.rs` | 0/2 | 1/1 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🤝️engagement/🦀️.rs` | 19/67 | 9/9 | – | 1, 3, 4, 5, 6 | – | 2 |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | 0/2 | 1/1 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🎮️engagement-and-import/🦀️.rs` | 5/18 | 0/0 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🖼️rendered-scene-and-manifest/🦀️.rs` | 0/2 | 1/1 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️fixture/🎮️dispatch/🦀️.rs` | 0/6 | 5/5 | – | 1, 2, 3 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧷️prelude/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️app-manifest/🦀️.rs` | 0/3 | 0/0 | – | 1, 2, 3 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-command-tools/🦀️.rs` | 0/5 | 3/3 | – | 1, 2, 3, 4 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs` | 0/1 | 0/0 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🏢️aec.building/🕹️interactions/⬆️placeCeiling.json` | 4/13 | 6/6 | – | 1, 2, 3 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🏢️aec.building/🕹️interactions/🚧️placeRailing.json` | 8/17 | 4/4 | – | 1, 2, 3 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🏢️aec.building/🕹️interactions/🛡️placeWall.json` | 8/21 | 5/5 | – | 1, 2, 3, 4 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🏢️aec.building/🕹️interactions/🧱️placeSlab.json` | 66/215 | 71/71 | – | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🏢️aec.building/🕹️interactions/🪨️placeFoundation.json` | 4/29 | 22/22 | – | 1, 2, 3, 4, 5, 6, 7 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🏢️aec.building/🕹️interactions/🪵️placeBeam.json` | 8/17 | 4/4 | – | 1, 2, 3 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/✈️plane.json` | 50/132 | 32/32 | – | 1, 2, 3, 4, 5, 6, 7, 8, 9 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/⭕️circle.json` | 4/24 | 14/14 | – | 1, 2, 3, 4, 5, 6, 7, 8 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/🌐️sphere.json` | 4/13 | 6/6 | – | 1, 2, 3 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/🌙️arc.json` | 12/32 | 10/10 | – | 1, 2, 3, 4, 5, 6, 7, 8 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/📈️polyline.json` | 0/7 | 6/6 | – | 1, 2, 3 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/📦️box.json` | 43/156 | 24/24 | – | 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/🖊️line.json` | 14/39 | 12/12 | – | 1, 2, 3, 4, 5 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/🥫️cylinder.json` | 4/13 | 6/6 | – | 1, 2, 3 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/🧱️aec.building.concrete/🕹️interactions/🧱️placeConcreteWall.json` | 4/17 | 10/10 | – | 1, 2, 3, 4 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🗄️retained-jobs/🔣️.json` | 8/11 | 0/0 | – | 1, 2, 3 | – | – |
| `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/📐️geometry/🎰️interaction-spec/🟦️.ts` | 0/3 | 0/0 | – | 1, 2 | – | – |

#### `cad-next/03-live-result-preview.patch`

Files 70; new files 10, of which present in live: 0.

| file (repo-relative) | added present/total | removed still present/total | landed hunks | pending hunks (base intact) | changed or absent hunks | lines there, context moved |
|---|---|---|---|---|---|---|
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/simulate-interaction.py` | 5/71 | 9/19 | – | 2, 3, 4, 5, 6, 10, 13, 15, 20, 21, 22, 25 | 1, 7, 8, 9, 11, 12, 14, 16, 17, 18, 19, 23, 24 | – |
| `.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/verify-simulator-fixtures.py` | 2/16 | 0/1 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🦀️.rs` | 4/9 | 1/1 | – | 1, 3 | 2 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🔬️unit/🦀️.rs` | 0/8 | 8/8 | – | 1, 2, 3, 4, 5, 6, 7 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🧫️fixtures/🔢️figures/🐍️oracle.py` | 0/38 | 2/2 | – | 1 | 2 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🧫️fixtures/🔢️figures/🔣️.json` | 0/33 | 1/2 | – | 1 | 2 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🧫️fixtures/🔮️results/🐍️oracle.py (new)` | 0/224 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🧫️fixtures/🔮️results/🔣️.json (new)` | 0/38 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧪️tests/🧫️fixtures/🔮️results/🔮️opencascade.mjs (new)` | 0/123 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧬️schema/🔣️.json` | 143/177 | 2/5 | – | 2, 4, 5, 7 | 1, 3, 6 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🎬️interaction-spec/🧮️evaluate/🦀️.rs` | 0/3 | 0/0 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⌨️command-from-action/🦀️.rs` | 0/1 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🎒️test-dependencies/🟦️.ts` | 0/2 | 2/2 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🖼️display-model/🟦️.ts` | 1/12 | 0/3 | – | – | 1, 2 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🟦️.ts` | 1/12 | 2/5 | – | 4 | 1, 2, 3, 5, 6 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🧪️tests/🧪️semio-tech-cad-js-interaction-richness/🟦️.ts` | 1/9 | 1/1 | – | 2, 3 | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🎬️actions/🧪️tests/🧪️semio-tech-cad-js-live-results/🟦️.ts (new)` | 0/110 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/📺️renderer/🖼️display/🟦️.tsx` | 0/1 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/⌨️typed/🦀️.rs` | 0/2 | 2/2 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/〰️curves/🦀️.rs` | 0/2 | 1/2 | – | 2 | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🎨️edge-blends/🦀️.rs` | 0/22 | 0/15 | – | – | 1, 2 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🏁️commits/🦀️.rs` | 1/6 | 23/36 | 1, 4 | – | 2, 5 | 3 |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🏗️construct/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/📦️packages/🦀️rust/Cargo.toml` | 0/1 | 0/0 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🔀️solids/🦀️.rs` | 0/7 | 122/122 | – | 1, 2, 3 | – | 4 |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🔎️index/🦀️.rs` | 1/6 | 1/1 | – | 2, 3 | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🔮️result/🦀️.rs (new)` | 0/293 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🖼️display/🦀️.rs` | 1/6 | 1/1 | – | 2 | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🚫️refusal/🦀️.rs` | 1/4 | 1/1 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🦀️.rs` | 8/62 | 27/28 | – | 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 13, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26 | 1, 12, 14 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🔬️unit/🦀️.rs` | 0/3 | 1/1 | – | 2 | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🔮️results/🦀️.rs (new)` | 0/237 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧲️richness/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🧾️commits/🦀️.rs` | 0/3 | 1/3 | – | 1 | 2, 3 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧪️tests/🪜️vocabulary/🦀️.rs` | 0/2 | 2/2 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🕹️interaction/🧮️edits/🦀️.rs (new)` | 0/452 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🗿️artifact/🏃️interaction-runtime/🎚️commit-params/🟦️.ts` | 0/13 | 2/2 | – | 2, 4 | 1, 3 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🗿️artifact/🏃️interaction-runtime/🔀️edits/🟦️.ts (new)` | 0/22 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/⚙️engine/🗿️artifact/🏃️interaction-runtime/🟦️.ts` | 2/15 | 2/2 | – | 1, 3, 4, 5, 6, 8, 9 | 2, 7 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🦀️.rs` | 0/3 | 1/2 | – | 2, 3 | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔮️preview-result/🦀️.rs (new)` | 0/71 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🤝️engagement/🦀️.rs` | 4/35 | 15/16 | – | 2, 3, 4, 7 | 1, 5, 6, 8 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🦀️.rs` | 0/2 | 0/0 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | 2/16 | 4/4 | – | 3, 4, 5 | 1, 2 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🖼️rendered-scene-and-manifest/🦀️.rs` | 0/1 | 0/0 | – | – | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🧰️fixture/🎮️dispatch/🦀️.rs` | 0/2 | 0/0 | – | – | 1, 2 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧭️app-manifest/🦀️.rs` | 0/3 | 0/0 | – | 3 | 1, 2 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🦀️.rs` | 7/21 | 2/2 | – | 1, 2, 3, 4 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-command-tools/🦀️.rs` | 0/5 | 1/1 | – | 1, 2, 3, 4 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🪟️editor-and-interaction-scope/🦀️.rs` | 1/5 | 4/4 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/👁️viewer/🎭️modes/👁️view/🪟️windows/📐️shape/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/✂️split.json` | 18/53 | 2/2 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/✏️trim.json` | 22/65 | 2/2 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/✖️booleanIntersection.json` | 16/47 | 2/2 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/➕️booleanUnion.json` | 17/50 | 19/19 | – | 2, 3 | – | 1 |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/➖️booleanDifference.json` | 17/53 | 2/2 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/🍥️fillet.json` | 38/91 | 1/1 | – | 2 | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/📚️examples/🖼️assets/🏗️modelDefinitions/📐️spatial.shape/🕹️interactions/🪓️chamfer.json` | 32/91 | 1/1 | – | 2 | 1 | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🗺️geometry-import/🌍️world-scene/🦀️.rs` | 0/4 | 2/2 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests/🧫️fixtures/🗄️retained-jobs/🔣️.json` | 6/9 | 0/0 | – | 1, 2 | – | – |
| `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/📐️geometry/🎰️interaction-spec/🟦️.ts` | 0/2 | 0/0 | – | – | 1, 2 | – |
| `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/📐️geometry/🗺️paths/🟦️.ts` | 0/2 | 2/2 | – | 1 | – | – |
| `✏️s/🔨️modules/🌐️spatial-kernel/⚙️engine/📐️geometry/🧮️expressions/🟦️.ts` | 0/2 | 0/0 | – | 1, 2 | – | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/⏱️operation-jobs/🦀️.rs` | 2/10 | 0/0 | – | – | 1, 2 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧠️native-registry/⏱️operation-jobs/🦀️.rs` | 2/11 | 0/1 | – | 3 | 1, 2 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧪️tests/🔀️combinations/🦀️.rs (new)` | 0/50 | 0/0 | – | – | 1 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧪️tests/🦀️.rs` | 1/3 | 0/0 | – | – | 1 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧬️kernel-contract/🧭️operation/🦀️.rs` | 1/4 | 0/0 | – | 1, 2 | – | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/🛠️operations/🔀️boolean/⏱️jobs/🦀️.rs` | 5/15 | 1/1 | – | 1, 2 | – | – |

#### `cad-next/04-no-pick-candidates.patch`

Files 2; new files 0, of which present in live: 0.

| file (repo-relative) | added present/total | removed still present/total | landed hunks | pending hunks (base intact) | changed or absent hunks | lines there, context moved |
|---|---|---|---|---|---|---|
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎭️modes/✏️edit/🦀️.rs` | 0/5 | 54/54 | – | 2, 3 | – | 1 |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/🔬️unit/🌲️forest-mesh-and-schema/🦀️.rs` | 0/17 | 20/20 | – | 1 | – | – |

#### `cad-next/05-brep-engine-carve-out.patch`

Files 14; new files 1, of which present in live: 0.

| file (repo-relative) | added present/total | removed still present/total | landed hunks | pending hunks (base intact) | changed or absent hunks | lines there, context moved |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/⏱️operation-jobs/🦀️.rs` | 0/8 | 422/506 | – | – | 1 | 2 |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🏷️validation-gate-and-labels/🦀️.rs` | 0/0 | 12/12 | – | – | – | 1 |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🔀️boolean-transform-and-copy/🦀️.rs` | 0/0 | 12/12 | – | – | – | 1 |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🔍️intersection-evaluation-and-measure/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🦀️.rs` | 0/3 | 0/4 | – | – | 1, 2, 3 | 4 |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧠️native-registry/⏱️operation-jobs/🦀️.rs` | 0/2 | 1/1 | – | 1, 2 | – | 3 |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧠️native-registry/📦️packages/🦀️rust/Cargo.toml` | 1/2 | 0/0 | – | – | 1 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧠️native-registry/🦀️.rs` | 0/3 | 0/0 | – | – | 1 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧪️tests/🥣️companion/🦀️.rs` | 0/0 | 0/2 | – | – | 1, 2 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧱️primitive-and-curve-constructors/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/⚙️engine/🧵️wire-topology/🦀️.rs` | 0/3 | 191/191 | – | 1 | – | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/➰️curve/🦀️.rs` | 0/2 | 0/0 | – | – | 1 | – |
| `🧰️framework/🔨️modules/🧊️3d/📐️brep/📸️representation/➰️curve/🧵️curve-piece/🦀️.rs (new)` | 0/197 | 0/0 | – | – | 1 | – |

#### `cad-next/06-cad-editor-carve-out.patch`

Files 9; new files 0, of which present in live: 0.

| file (repo-relative) | added present/total | removed still present/total | landed hunks | pending hunks (base intact) | changed or absent hunks | lines there, context moved |
|---|---|---|---|---|---|---|
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.lock` | 2/2 | 1/1 | – | – | – | 1, 2, 3 |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📣️fault-notices/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml` | 0/0 | 1/1 | – | – | – | 1 |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🔧️config-store-preparation/🦀️.rs` | 0/7 | 3/3 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🗄️artifact-store-preparation/🦀️.rs` | 0/6 | 3/3 | – | 1, 2, 3 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs` | 0/6 | 14/14 | – | 1, 2, 3 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/📦️packages/🦀️rust/Cargo.toml` | 0/2 | 0/0 | – | 1 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧰️kit/🦀️.rs` | 0/7 | 0/0 | – | 1, 2 | – | – |
| `✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧵️retained-command-tools/🦀️.rs` | 0/1 | 2/2 | – | 1 | – | 2 |

#### `cad-next/06-hub-lock-file.patch`

Files 1; new files 0, of which present in live: 0.

| file (repo-relative) | added present/total | removed still present/total | landed hunks | pending hunks (base intact) | changed or absent hunks | lines there, context moved |
|---|---|---|---|---|---|---|
| `🌎️hub/Cargo.lock` | 2/2 | 1/1 | – | – | – | 1, 2, 3 |

#### `native-viewport/00-interaction-carve-out.patch`

Files 15; new files 2, of which present in live: 0.

| file (repo-relative) | added present/total | removed still present/total | landed hunks | pending hunks (base intact) | changed or absent hunks | lines there, context moved |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🌉️bridge/🗺️terrain-overlay/🦀️.rs (new)` | 0/58 | 0/0 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🌉️bridge/🚚️relocate-and-drop/🦀️.rs (new)` | 0/183 | 0/0 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🌉️bridge/🦀️.rs` | 0/6 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🦀️.rs` | 0/3 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🔬️unit/🦀️.rs` | 0/2 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🔭️unit-2/🥽️brush-environment-and-hover-laws/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🖱️pointer-gestures/🦀️.rs` | 0/2 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🧲️scene-input-residency/🦀️.rs` | 0/2 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🦀️.rs` | 0/2 | 0/1 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧱️scene/🏔️environment-and-terrain/🦀️.rs` | 6/45 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧱️scene/🦀️.rs` | 0/1 | 1/1 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/🌪️vortex-relocate-and-terrain/🦀️.rs` | 0/1 | 283/283 | – | 1 | – | 2, 3, 4, 5 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/🦀️.rs` | 0/6 | 8/9 | – | – | 1 | 2 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/🧪️tests/🔬️unit/🦀️.rs` | 0/3 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/🧪️tests/🖱️pointer-gestures/🦀️.rs` | 0/2 | 1/1 | – | 1 | – | – |

#### `native-viewport/01-tool-pick.patch`

Files 28; new files 4, of which present in live: 0.

| file (repo-relative) | added present/total | removed still present/total | landed hunks | pending hunks (base intact) | changed or absent hunks | lines there, context moved |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🌉️bridge/🎞️scene-bridge/🦀️.rs` | 2/8 | 1/1 | – | 1, 3, 4, 5 | 2 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🌉️bridge/🎥️camera-and-retirement/🦀️.rs` | 2/5 | 0/0 | – | 1, 2 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🌉️bridge/🖌️overlays-and-gumball/🦀️.rs` | 26/79 | 6/6 | – | 1, 2, 3 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🌉️bridge/🦀️.rs` | 0/2 | 1/2 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🎬️render/🦀️.rs` | 3/6 | 0/0 | – | 1 | 2 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/📦️packages/🦀️rust/Cargo.toml` | 2/4 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🔄️sync-and-overlay/🦀️.rs` | 7/14 | 1/1 | – | 2, 3 | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🎯️tool-pick/🦀️.rs (new)` | 0/273 | 0/0 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🔬️unit/🕹️gumball-and-authority-laws/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🔭️unit-2/🧲️native-gumball-and-primary-laws/🦀️.rs` | 0/2 | 2/2 | – | 1, 2 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🎛️host/🧪️tests/🧪️unit-3/🦀️.rs` | 0/6 | 2/2 | – | 1, 2 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🗃️model/🔖️interaction-transaction/🦀️.rs` | 2/20 | 5/5 | – | 1, 2, 3, 4 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🗃️model/🗂️registries/🦀️.rs` | 0/3 | 0/0 | – | 1, 2 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🗃️model/🧪️tests/🔬️unit/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🦀️.rs` | 0/1 | 1/1 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧩️components/🎯️tool-pick/🦀️.rs (new)` | 0/86 | 0/0 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧩️components/🦀️.rs` | 0/6 | 0/0 | – | 1, 2, 3 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧩️components/🪄️placeholder-mesh-and-gumball/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧲️cursors/🎯️tool-pick/🦀️.rs (new)` | 0/403 | 0/0 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧲️cursors/🕹️gumball-and-brush/🦀️.rs` | 1/5 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧲️cursors/🦀️.rs` | 0/3 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/⚙️authority-core/🦀️.rs` | 9/14 | 0/0 | – | 1, 2, 3, 4 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/🎯️tool-pick/🦀️.rs (new)` | 0/138 | 0/0 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/📜️plan-and-publish/🦀️.rs` | 3/15 | 2/3 | – | 1, 2, 3, 4 | 5, 6 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world/🧵️interaction/🦀️.rs` | 0/6 | 1/2 | – | 2, 3, 4 | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🖐️world-touch/🦀️.rs` | 0/6 | 2/2 | – | 1, 2, 3 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🎨️scene-render-entry/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |

#### `native-viewport/02-shell-pointer-carve-out.patch`

Files 33; new files 0, of which present in live: 0.

| file (repo-relative) | added present/total | removed still present/total | landed hunks | pending hunks (base intact) | changed or absent hunks | lines there, context moved |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/🦀️.rs` | 0/3 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌴️shell-tests-chrome-4/🦀️.rs` | 0/2 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍃️shell-tests-chrome-6/🦀️.rs` | 0/2 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍎️shell-tests-input-1/📷️camera-tests.rs` | 0/2 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍎️shell-tests-input-1/🦀️.rs` | 0/2 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍯️shell-tests-input-2/🦀️.rs` | 0/3 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍰️shell-tests-input-3/🦀️.rs` | 0/2 | 4/4 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍱️shell-view-chrome/🦀️.rs` | 0/2 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏙️shell-tests-windows-1/🦀️.rs` | 0/3 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🕹️shell-input/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖍️shell-view-paint/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖐️shell-pointer/🦀️.rs` | 0/8 | 16/16 | – | 1, 2 | – | 3, 4 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚶️shell-session/🦀️.rs` | 0/4 | 2/2 | – | 1, 2 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🥧️shell-tests-docs-1/🦀️.rs` | 0/3 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪝️shell-window-actions/🦀️.rs` | 1/7 | 4/4 | – | 1 | 2 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🕹️input/🖱️pointer-input/🦀️.rs` | 6/43 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🕹️input/🧰️window-actions-and-commands/🦀️.rs` | 5/29 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🕹️input/🧱️chrome-paint-and-navbar/🦀️.rs` | 6/46 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs` | 0/0 | 5/27 | – | – | – | 1, 2 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/🔁️deferred-menus/🦀️.rs` | 0/2 | 99/104 | – | 1 | – | 2 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/🦀️.rs` | 0/1 | 0/1 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🔖️identity-and-types/🦀️.rs` | 0/0 | 102/102 | 1 | – | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🖱️pointer-input/🔑️key-and-move/🦀️.rs` | 0/0 | 41/41 | – | – | – | 1 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🖱️pointer-input/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🧰️window-actions-and-commands/🦀️.rs` | 0/0 | 76/76 | 2 | – | – | 1 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🧱️chrome-paint-and-navbar/🦀️.rs` | 0/0 | 73/73 | 1 | – | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/🧰️window-actions-and-commands/🦀️.rs` | 16/87 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/🔖️identity-and-types/🦀️.rs` | 13/98 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/🖱️pointer-input/🦀️.rs` | 6/105 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/⌨️wgpu-shell-shortcuts-palette/🦀️.rs` | 0/4 | 4/4 | – | 1, 2 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🎡️wgpu-wheel-and-escape-routing/🦀️.rs` | 0/6 | 6/6 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-panel-anchor-model/⚙️settings-keybindings-hug-and-mobile/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-chrome-parity/🪟️window-scope-laws/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |

#### `native-viewport/03-value-row-focus.patch`

Files 7; new files 0, of which present in live: 0.

| file (repo-relative) | added present/total | removed still present/total | landed hunks | pending hunks (base intact) | changed or absent hunks | lines there, context moved |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖐️shell-pointer/🦀️.rs` | 0/2 | 1/2 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎹️commands/🧰️window-actions-and-commands/🦀️.rs` | 2/11 | 1/1 | – | 1, 2 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs` | 10/34 | 8/8 | – | 1, 2 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🖱️pointer-input/♿️access-and-routing/🦀️.rs` | 7/47 | 0/0 | – | 1, 2, 3 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🖱️pointer-input/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🎬️wgpu-window-actions-search-panes/🦀️.rs` | 33/76 | 0/0 | – | 1, 2 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🧫️fixtures/🎬️window-actions-search-panes/🔣️.json` | 3/15 | 0/0 | – | 1 | – | – |

#### `native-viewport/04-action-line-parity.patch`

Files 25; new files 0, of which present in live: 0.

| file (repo-relative) | added present/total | removed still present/total | landed hunks | pending hunks (base intact) | changed or absent hunks | lines there, context moved |
|---|---|---|---|---|---|---|
| `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🧩️node-model/🦀️.rs` | 6/19 | 0/0 | – | 1 | – | – |
| `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🍃️nodes/🪪️document-identity-and-composite-rows/🦀️.rs` | 0/1 | 0/0 | – | 1 | – | – |
| `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🔀️reconcile/🌳️ui-tree-reconcile/🦀️.rs` | 0/2 | 1/1 | – | 1 | – | – |
| `🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🔀️reconcile/🧰️reconcile-testkit-helpers/🦀️.rs` | 0/2 | 1/1 | – | 1 | – | – |
| `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚡️events/✍️drag-scroll-and-edit-api/🦀️.rs` | 2/9 | 0/0 | – | 1, 2, 3 | – | – |
| `🧰️framework/🔨️modules/🖱️ui/🧪️tests/🔬️targets-wgpu-events-unit/🧭️flow-direction-focus-visible-and-search-moment-laws/🦀️.rs` | 6/27 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖐️shell-pointer/🦀️.rs` | 0/2 | 1/2 | – | – | 1, 2 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs` | 2/7 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪝️shell-window-actions/🦀️.rs` | 0/1 | 1/1 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎹️commands/🧬️component/🦀️.rs` | 0/2 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎹️commands/🧰️window-actions-and-commands/🦀️.rs` | 7/30 | 2/2 | – | 2, 3 | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🐙️state/🧩️session-and-topology/🦀️.rs` | 0/2 | 0/0 | – | 1, 2 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/⌨️staging/🦀️.rs` | 2/6 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs` | 0/1 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🕹️input/⏪️time-travel/🦀️.rs` | 3/15 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🕹️input/🧬️component/🦀️.rs` | 0/2 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/⌨️keyboard/🦀️.rs` | 1/8 | 8/17 | – | 1, 3 | 2, 4 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/🦀️.rs` | 0/1 | 0/0 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🖱️pointer-input/♿️access-and-routing/🦀️.rs` | 42/163 | 0/5 | – | – | 1, 2, 3, 4, 5, 6 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/⚙️settings-and-dock-persistence/🦀️.rs` | 0/1 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪀️view-panels/🖱️pointer-input/🦀️.rs` | 0/1 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/🧰️window-actions-and-commands/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🎬️wgpu-window-actions-search-panes/🦀️.rs` | 42/124 | 0/1 | – | – | 1, 2 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🧫️fixtures/🎬️window-actions-search-panes/🔣️.json` | 4/29 | 0/0 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗣️Interpreter/🎯️targets/🧊️wgpu/✍️text-and-table-focus/🦀️.rs` | 1/4 | 0/0 | – | 1 | – | – |

#### `native-viewport/05-shell-actions-carve-out.patch`

Files 26; new files 0, of which present in live: 0.

| file (repo-relative) | added present/total | removed still present/total | landed hunks | pending hunks (base intact) | changed or absent hunks | lines there, context moved |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/🦀️.rs` | 0/4 | 4/4 | – | 2 | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌆️shell-tests-windows-2/🦀️.rs` | 0/2 | 3/3 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍰️shell-tests-input-3/🦀️.rs` | 0/2 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🎹️shell-commands/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📂️shell-doc-open/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | 2 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/📒️shell-directory/🦀️.rs` | 0/3 | 3/3 | – | 1, 2 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🔀️shell-actions/🦀️.rs` | 1/8 | 10/12 | – | 1 | 2 | 3 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖐️shell-pointer/🦀️.rs` | 0/4 | 2/2 | – | – | 1, 2 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚶️shell-session/🦀️.rs` | 0/1 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🪝️shell-window-actions/🦀️.rs` | 0/0 | 2/2 | – | – | – | 1 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🎹️commands/🧰️window-actions-and-commands/🦀️.rs` | 15/83 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/🦀️.rs` | 53/206 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📒️directory/🎬️shell-actions/🦀️.rs` | 3/87 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/⌨️keyboard-and-palette/🦀️.rs` | 0/3 | 3/3 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎨️theme-file-import-and-accessibility/🦀️.rs` | 0/0 | 92/106 | 1 | – | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🌐️open.rs` | 0/1 | 23/23 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/📂️open.rs` | 0/0 | 23/23 | – | – | – | 1 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/🎯️dispatch-action/🦀️.rs` | 0/4 | 4/4 | – | 1, 2 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🎬️shell-actions/📎️sync-attach-and-open/🦀️.rs` | 0/2 | 67/67 | 1 | 2, 3 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/📨️command-dispatch/📇️directory-and-hub/🦀️.rs` | 0/1 | 77/77 | – | 4 | – | 1, 2, 3 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/📨️command-dispatch/📨️dispatch-app-switch/🦀️.rs` | 0/1 | 36/36 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🔀️actions/🧰️window-actions-and-commands/🦀️.rs` | 0/0 | 12/64 | 1, 2 | – | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/🔎️pump-activation/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/🧰️window-actions-and-commands/🦀️.rs` | 13/81 | 0/0 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/🎨️theme-file-import-and-accessibility/🦀️.rs` | 0/0 | 11/11 | – | – | – | 1, 2 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🪝️window-actions/🧰️window-actions-and-commands/🦀️.rs` | 0/0 | 23/23 | 1 | – | – | – |

#### `native-viewport/06-shell-pointer-second-carve-out.patch`

Files 24; new files 0, of which present in live: 0.

| file (repo-relative) | added present/total | removed still present/total | landed hunks | pending hunks (base intact) | changed or absent hunks | lines there, context moved |
|---|---|---|---|---|---|---|
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌅️shell-tests-chrome-3/🦀️.rs` | 0/1 | 0/1 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌲️shell-tests-chrome-5/🦀️.rs` | 0/2 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🍰️shell-tests-input-3/🦀️.rs` | 0/2 | 0/1 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🏙️shell-tests-windows-1/🦀️.rs` | 0/2 | 0/1 | – | – | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🕹️shell-input/🦀️.rs` | 0/1 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🖐️shell-pointer/🦀️.rs` | 0/7 | 5/9 | – | – | 1, 2, 3 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🚶️shell-session/🦀️.rs` | 0/6 | 0/0 | – | 2 | 1 | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🧊️renderer/🛎️frame-actions/🎮️interaction-state/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🍱️view-chrome/🖱️pointer-input/🦀️.rs` | 0/2 | 2/2 | – | 1, 2 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/💾️save.rs` | 4/27 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🕹️input/🏛️space-admin-and-settle/🦀️.rs` | 9/83 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/⌨️keyboard-and-palette/🔎️pump-activation/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🎬️shell-actions/🦀️.rs` | 0/1 | 23/23 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🖱️pointer-input/♿️access-and-routing/🦀️.rs` | 0/3 | 93/107 | – | 7 | 3, 4 | 1, 2, 5, 6 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🖱️pointer-input/🔑️key-and-move/🦀️.rs` | 0/0 | 208/208 | – | – | – | 1 |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🖐️pointer/🖱️pointer-input/🦀️.rs` | 0/0 | 2/3 | 1 | – | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/🚶️session/🖱️pointer-input/🦀️.rs` | 33/235 | 0/0 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/⚙️settings-general-layout/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/📐️retained-tree-reorder/🦀️.rs` | 0/6 | 6/6 | – | 1, 2, 3, 4, 5 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-input/🎯️canvas-pointer-wheel-and-catalogue-drag/🦀️.rs` | 0/4 | 4/4 | – | 1, 2, 3 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-input/🖥️display-and-table-transfer/🦀️.rs` | 0/7 | 7/7 | – | 1, 2, 3, 4, 5, 6, 7 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🔬️wgpu-shell-input/🧭️dock-order-key-events-and-drag/🦀️.rs` | 0/1 | 1/1 | – | 1 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🪟️wgpu-window-pane-chrome/🦀️.rs` | 0/2 | 2/2 | – | 1, 2 | – | – |
| `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🧪️tests/🪟️window-lifecycle-template-drag/🦀️.rs` | 243/244 | 244/244 | – | – | 1 | – |
