# 🧲️ Native tool picking, value rows, action line and object snaps (2026-12-24)

Nothing was compiled or tested in Rust or TypeScript. Run: the two python oracles (`🧲️object-snaps`: 14 cases agree; `🧲️scene-effects`: 40 agree, now with intersections), JSON parsing of edited JSON, `check-module-paths.py` (698 files, 0 absent) and `crate-source-size.py`. Everything else is by reading.

## Blockers for the coordinator (crate source limit 262,144 bytes)

| Crate | Bytes | Share of this task |
|---|---|---|
| `semio-s-artifact-cad-cad-editor` | 284,730 | about 2 KB estimated (`setSnap` registration); it measured 247,215 just before that registration, so most growth is from others |
| `semio-s-artifact-cad-cad-interaction-commits` | 273,712 | none seen; it measured 209,354 at the same moment |
| `semio-renderer-wgpu-shell-window-actions` | 278,826 | 34 bytes |
| `semio-renderer-wgpu-shell-actions` | 265,624 | about 700 bytes |

The last two were over before this task. `native-viewport/05` carves out `shell-actions`; `02`, `05` and `06` were not applied.

## Task 1: native viewport

Applied to the live tree with `patch -F3`, rejects merged by hand:

- `01-tool-pick`, `03-value-row-focus`, `04-action-line-parity`.
- `00-interaction-carve-out`: needed, because `01` put `semio-os-infinite-world-interaction` at 270,501 bytes. It is 250,945 now. The terrain brush outline, newer than the patch, stayed in the interaction crate.
- `02`, `05`, `06` (pure moves): left out.

Rebased by meaning:

- `with_line_value` now lives in `shell-pointer` (`♿️access-and-routing`): the keyboard moved to the new `shell-keys` crate, which depends on `shell-pointer`, not the reverse. `shell-keys` imports the two surface-id functions.
- New `contact` field on the two intents built in the interaction crate, `srgb_byte_to_linear` import there, `world3d_modelling_accessibility` call in `🧪️unit-3`.
- `cad-next/04-no-pick-candidates`: applied; the live `pick_preview` lane cache is removed with it.

`worldToolPick` in the hub composition: it belongs there. `CAD/…/🧭️app-manifest` declares it (`action_with`, audience, interactive job) and both hosts dispatch it. `🌎️hub/🧩️compositions/📐️cad/🧩️component/🔣️.json` is emitter output beside a binary `🛂️.descriptor.semio`, so it was not hand-edited: regenerate both (or land the overlay's pair after checking the manifest is current). The regenerated descriptor will also need `setSnap`. The overlay was only read.

## Task 2: object snaps

Engine (`🕹️interaction/🔎️index`):

- Order: endpoint, intersection, midpoint, centre, quadrant, perpendicular, tangent, edge, nearest, grid. `edge` is a straight segment; `nearest` is a point on an arc (exact) or a spline (on its chords).
- Intersection: straight and arc pairs near the pointer, at most the 32 closest of each. Perpendicular and tangent start from the anchor of the state's `lengthEntry` row, so tools without one offer neither.
- `snap_from(point, tolerance, from, SnapOff)`; `snap` keeps its signature. `ExactEdge` gained `turn` (arc normal and sweep).
- Test `🔎️index/🧪️tests`: the shared fixture, and 100 against 10,000 objects with counted visits.

Toggles: `CadWindowView.snaps_off` (window config, local and persisted), command `setSnap {kind}`, "Object snaps" group in the four world windows (en, de), schema in the five window-config forms. `runtime_of` hands the mask to the running session.

Both renderers draw the new marks through the existing annotation lane; no renderer code was needed. `onObjectSnap` in line, polyline and the two curve tools counts the new kinds. `snapKind` enum updated in the interaction-spec schema and the two TypeScript files.

Shift: `cad-next/02` landed meanwhile and brings it; nothing added. Its `alt` (snapping off) and pixel reach work with `snap_from`.

## Not done, untested

- The TypeScript engine only learned the new names; it computes no new snaps.
- Solids have no arcs in the index (cylinder footprints are boxes), so quadrant, tangent and nearest apply to curve objects only.
- Non-coplanar arc pairs and spline crossings give no intersection.
- All Rust types, borrows and lints; the tests of patches `01`, `03`, `04`; behaviour in a running shell; hover speed on large scenes; whether the action line keeps focus when the guest republishes.
- No shortcut or menu entry for `setSnap`; no test drives the command itself (it is in the dispatch fixture and the retained-jobs fixture).
- Another worker added the view commands while this ran; `set_snap` sits in their `🔭️view` command and option files.

## Files

- World (`OS/♾️infinite/🌍️world`): `🌉️bridge` (incl. new `🚚️relocate-and-drop`, `🗺️terrain-overlay`), `🎛️host`, `🗃️model`, `🧩️components`, `🧲️cursors`, `🧵️interaction`, `🧱️scene`, facade, new `🎯️tool-pick` files and test. Full lists: the headers of patches `00` and `01`.
- Renderer and UI: the files in the headers of patches `01`, `03`, `04`, plus `⌨️shell-keys/🦀️.rs` and `🖱️pointer-input/🦀️.rs`.
- CAD: `⚙️engine/🕹️interaction/{🔎️index,🧵️wires,⌨️typed,🖼️display,🦀️.rs}`, `🎚️config`, `🪟️windows/{🎚️config,📐️shape,🏢️building,🏛️structure-classic,🔥️energy}`, `🔭️view` command and `👁️view` option, `🦀️.rs`, `⌨️command-from-action`, `🪟️editor-and-interaction-scope`, `🧵️retained-command-tools`, `🧭️app-manifest`, `🎭️modes/✏️edit/🦀️.rs`, two test fixtures, four interaction specs, `🎬️interaction-spec` schema and fixtures.

Scratch copies of the pre-images and rejects are in the session scratchpad, not in the ticket.

# 📦️ Crate size carve-out of the two shell crates (2026-12-24, follow-up)

Nothing was compiled. Read: the moves. Run: `repo limits`, `check-module-paths.py` (757 files, 0 absent), and scripted checks for missing manifest dependencies and for private items used across the new crate boundary (none found).

The measuring command is `repo limits <folders|files> [--json]`: no compile, seconds, same limits as the source admission (262,144 bytes, 32 files, 4,000 active lines), test units included. `production/crate-sizes.py` wraps it (all pages, rows above 90 % by default, `--above`).

| Crate | Bytes before → after | Active lines before → after |
|---|---|---|
| `shell-window-actions` | 302,153 (test) → below the 80 % warning; library closure 209,188 | 5,082 → 3,281 (82 %) |
| `shell-actions` | 259,610 → 222,888 (85.0 %) | 3,802 → 3,251 to 3,310 (81–83 %) |

So the room is 15 % in bytes and 17–18 % in lines. No behaviour change intended.

## Moves

- `window-actions` mounted the whole `os-artifact-access` crate a second time as a module although it already depended on it: now `use semio_os_artifact_access as artifact_access` (−41.7 KB).
- `window-actions` → `shell-commands`: media frames, theme documents and argument merge; ToolRun panel and staged-argument records (with `staged_number` from `shell-session`); window-scope chord routing.
- `shell-actions` → `shell-commands`: file, folder, theme, icon and input-file pickers, now free functions taking the components they use.
- `shell-actions` → `shell-frame-pumps` as extension traits of `ActionsCtx`: `ActionsBoot`, `ActionsGesture`, `ActionsShellCommands`, `ActionsOpenCompletion`; also `command_rejection_notice`. `refuse_browser_open`, `fail_browser_open`, `publish_browser_document` and `apply_settled_session_command` became `pub`.
- From `native-viewport/02`, `05`, `06` only the idea of `05` was used (scope and pickers to `shell-commands`). Its `doc-open` destination was not taken: that crate is at 87 % of the line limit. The hub-verb split of `05` was not needed.

## Manifests and lists

`Cargo.toml` of `shell-commands` (new `testkit` feature), `shell-frame-pumps`, `shell-keys`, `shell-view-chrome`, `native-probe`, `runtime-mailbox`, `frame-transaction`, `browser-worker`, the input-3 and chrome-3 test crates, `shell-window-actions` (testkit); the root and the two `✏️s/🧑‍💻dev` `Cargo.lock` files, edited by hand (dependency names only); `🏃️process/🧰️tools/🔣️.json` (ffmpeg caller path). No new crate, so workspace members and `📋️build-owners.json` are unchanged. Source laws that split on `async fn settle_boot`, `announce_session_example` and `journal_panel_selection` now name the full signature, because the trait declaration comes first; `📄️surface-document/🟦️.ts` reads the boot file at its new path.

A slip to know about: the lock script also wrote into five `.cache/f/lost/*/Cargo.lock` recovery copies. The added lines were removed again with the same list; a byte comparison was not possible.

## Above 90 % in CAD, BREP, infinite world and shell

As `repo limits` reports them after the moves (`(test)` = the peak is a test unit):

```
 191.2 %     7647 /    4000 lines  semio-s-artifact-cad-cad-interaction  (test)
 170.3 %     6812 /    4000 lines  semio-renderer-projected-linework  (test)
 166.5 %   436464 /  262144 bytes  semio-s-artifact-cad-cad-interaction  (test)
 117.1 %     4683 /    4000 lines  semio-renderer-wgpu-icon-export-vector  (test)
 112.0 %   293521 /  262144 bytes  semio-renderer-projected-linework  (test)
 107.2 %     4286 /    4000 lines  semio-framework-3d-brep-mesh-io  (test)
 106.6 %     4264 /    4000 lines  semio-os-infinite-world-model  (test)
 106.2 %       34 /      32 files  semio-s-artifact-cad-cad-mut-nodes
 106.2 %     4249 /    4000 lines  semio-framework-3d-brep-curve  (test)
 106.2 %     4247 /    4000 lines  semio-framework-3d-brep-tessellation  (test)
 103.5 %     4139 /    4000 lines  semio-framework-3d-brep-offset-blend  (test)
 103.3 %     4133 /    4000 lines  semio-renderer-wgpu-agent-elements  (test)
 100.8 %     4030 /    4000 lines  semio-os-infinite-world-interaction  (test)
  98.5 %     3938 /    4000 lines  semio-renderer-wgpu-asset-decode  (test)
  97.3 %   255028 /  262144 bytes  semio-s-artifact-cad-cad-spatial-archive  (test)
  97.1 %     3883 /    4000 lines  semio-renderer-wgpu-scene-render  (test)
  96.3 %     3851 /    4000 lines  semio-renderer-wgpu-host-winit  (test)
  95.9 %   251335 /  262144 bytes  semio-os-infinite-world-interaction
  95.2 %   249566 /  262144 bytes  semio-os-infinite-world-host  (test)
  94.3 %     3773 /    4000 lines  semio-framework-3d-brep-engine  (test)
  93.8 %       30 /      32 files  semio-s-artifact-cad-cad-io  (test)
  93.8 %       30 /      32 files  semio-s-artifact-cad-cad-spatial-archive  (test)
  93.0 %     3720 /    4000 lines  semio-os-infinite-world-cursors
  92.8 %   243343 /  262144 bytes  semio-renderer-wgpu-runtime-mailbox-tests  (test)
  92.8 %     3712 /    4000 lines  semio-renderer-wgpu-hub-workspace  (test)
  92.7 %     3709 /    4000 lines  semio-renderer-wgpu-runtime-mailbox  (test)
  92.6 %     3704 /    4000 lines  semio-renderer-wgpu-shell-view-chrome  (test)
  92.1 %     3683 /    4000 lines  semio-renderer-wgpu-ui-engine  (test)
  92.0 %   241176 /  262144 bytes  semio-renderer-wgpu-program-bridge  (test)
```

`semio-os-infinite-world-interaction` (251,335 bytes, 96 %) is the closest library to the byte limit. Next cut there: the terrain sync and placeholder-mesh steps left in `🌪️vortex-relocate-and-terrain` into `world-scene`.

## `cad-editor` and `cad-interaction-commits`

Both dropped below 90 % while this ran (library closures 209,401 and 136,701 bytes by `crate-source-size.py`; other workers' changes, not looked at). If they grow again:

- `cad-editor`: the trait impls on `CadPlayApp` must stay with it. Move the work behind them into a lower `cad-editor-works` crate as plain types (import parsing and admission from `📂️picked-import-job`, export encoding from `📤️media-export-job`, the child-edit and add-object transforms), leaving thin `ArtifactCommandWork` and `ArtifactReservedWork` adapters. The context-menu builders of `🪟️editor-and-interaction-scope` (38 KB) can follow as free functions into `cad-editor-menus`. `CadCommand` has to move down first where the works name it (assumed from the references, trait bounds not checked).
- `cad-interaction-commits`: split by operand family: `✏️curve-tools` + `🌀️surfaces` + `🟦️surface-tools` as `commits-surfaces`, `🧊️solid-tools` + `🎨️edge-blends` as `commits-solids`, `🧮️edits` + `🏁️commits` stay as the dispatcher that depends on both.

The CAD interaction test unit is far over (436,464 bytes, 7,647 lines): its inline tests should become separate test targets.
