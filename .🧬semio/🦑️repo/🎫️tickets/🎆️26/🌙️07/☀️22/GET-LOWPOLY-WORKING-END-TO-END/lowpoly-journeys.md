# Lowpoly browser journeys (`lowpoly-journeys.ts`)

Never run against a server. Only transpiled (`bun build --no-bundle`) and loaded (`--list`, which also resolves the framework helper imports and Playwright).

Run: `bun lowpoly-journeys.ts [--lang=en|de] [--only=a,b] [--url=...] [--timeout=600]`. Without `--lang` both locales run. Output: `🗑️generated/journeys/<lang>/{*.png,results.json,export.*}`.

A journey fails on any assertion, console error, pageerror, crash, failed request or HTTP >= 400. There is no noise allowlist.

## Paths

- `E` = `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`
- `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`
- `M` = `🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev/🧪️tests/🧮️program-matrix/🟦️.ts` (helpers imported: beacon 186, introduction 206, clickUncovered 228, actions rail 259, staged args 314, command row 373, execute 392; seatLocale in sibling `🎛️ui.ts`)

## Observables every journey asserts on

| What | Source |
| --- | --- |
| Model surface `[data-surface-id="lowpoly.play.main"]` | `E/🎭️modes/✏️edit/🪟️windows/🌐️model/🦀️.rs:18`, `R/🌐️World3dHost/🟦️.tsx:166` |
| `data-instances-json`, `data-meshes-json`, `data-selection-json`, `data-viewport-camera-json` | `R/🌐️World3dHost/🟦️.tsx` (host div), `R/🌐️World3dHost/🔗️instance-selection/🟦️.ts:424`, `R/🌐️World3dHost/🔭️scene-schema/🟦️.ts:467` |
| Mesh keys `positions`, `indices`, `faceIds`, `edgePositions`, `paintTextureBase64` | `E/../🧬️schema/🦀️.rs:129` |
| Canvas pixels | screenshot with panels, notices, engagement and action pane hidden; decoded on a separate page; content = pixels unlike the dominant colour |

## Journeys

Each starts with `boot` in a fresh browser, so none depends on another. `export-*` and `import` first load the reference cube (side 2) through the picker, so export needs a working import.

| Journey | Does | Relies on |
| --- | --- | --- |
| `boot` | navigate, beacon, spawn from palette if no editor, mesh published, non-blank canvas; records ms; seats language | `data-semio-os-ready` (M:186); `spawn.lowpoly[.app]` (`R/🏛️ShellHost/📋️panel-hosting/🔸️search-items/🟦️.tsx:102`) |
| `add-{box,plane,cylinder,cone,ico_sphere}` | catalogue panel row; asserts localized label, +1 instance, more triangles, pixels | `E/📌️panels/🛍️catalogue/🦀️.rs:22,43`; labels `E/🗣️terminology/🦀️.rs:23-27`; tab `framework.panel.catalogue` |
| `pick-{object,vertex,edge,face}` | granularity option, click the projected point of an unoccluded triangle; asserts ids and highlight pixels | `E/🎭️modes/✏️edit/🦀️.rs:100` (`lowpoly.opt.select-*`) |
| `gumball-move` | move utility, pick object, drag from 0.7 to 2.2 gumball units along +X; asserts +X only | gumball scale `distance/8` (`🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎬️Scene/🕹️gumball/🟦️.tsx:271`), handle length 0.98 (`🔩️gumball-handles/🟦️.tsx:8`) |
| `extrude` | pick face, key `e`; asserts more triangles | `E/📋️manifest/🦀️.rs:178` |
| `undo-redo` | add box, `mod+z`, `mod+shift+z`; asserts counts and pixels | `E/📋️manifest/🦀️.rs:173-174` |
| `paint-stroke` | brush utility, drag across a face; asserts texture and pixels | utility ids `E/📋️manifest/🦀️.rs:146-152` |
| `fill` | `paintFill` (action rail, else command panel); default colour 255,64,64 | `E/🎭️modes/✏️edit/🪟️windows/🌐️model/🦀️.rs:23`, `E/🎚️config/🦀️.rs:131-134` |
| `uv-window` | paint mode, UV canvas non-blank, fill | `playground.navbar.modes.paint` (`R/🏛️ShellHost/🔎️command-bar/🔶️scope/🟦️.tsx:105-111`); surface `lowpoly.play.uv` |
| `import` | command `loadMeshRequest`, file chooser; asserts 1 object, 12 triangles, size 2 | `E/🎮️commands/📤️media/🦀️.rs:87-120` |
| `export-{obj,ply,stl}` | command `exportMesh` with `format`; download parsed by `download-geometry-oracle.mjs` (three.js): 8 corners, area 24 | `E/📋️manifest/🦀️.rs:122-126` |
| `reload` | add box, fill, wait 3 s, reload; asserts objects, triangles, texture | host persistence |

## Guesses to confirm at the first live run

1. Command panel row selector and staged `format` control for `exportMesh`; whether `loadMeshRequest` (label ends in an ellipsis) has a row.
2. Utility bar button ids: assumed `[id^="ui.utilities."] [id$="brush|move"]`, with a group picker `...group.paint|transform` when hidden. Pressing an already armed utility might disarm it.
3. Engagement option ids reach the DOM unchanged, and the rail unfold helper also reveals them.
4. Panel tab `framework.panel.catalogue` and tree row attribute `data-ui-node-key` carrying the authored row id (it may be prefixed by a tree path; `id$=` is the fallback).
5. `data-meshes-json` carries full mesh data (a paged geometry lane would leave it empty and fail `boot`), and `data-instances-json` uses `position`, `rotation` (xyzw), `scale`.
6. Camera up is +Z when unpublished; vertical field of view; no extra host auto-fit beyond the published viewport camera.
7. Gumball: move leaves the change visible in instances or positions; handles align with world axes.
8. Catalogue row label matching assumes the panel follows the seated locale.
9. Undo and redo keys reach the shell with the model surface focused.
10. Fill: the action may need a second click or staged form. UV pixel change is only noted, because the texture layer is dropped above the 26 KiB scene budget (`E/🎭️modes/🎨️paint/🪟️windows/🖼️uv/🦀️.rs`).
11. `reload` assumes the local-first store has persisted within 3 s without an explicit save.
12. `requestfailed` includes browser-aborted requests; if boot produces benign ones, fix the source rather than filtering.
