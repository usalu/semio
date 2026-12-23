# Exchange journeys (`journeys/exchange.ts`)

Never run in a browser. Verified only: `--list` loads them; the generated sample files (GLB, OBJ, PLY ascii/binary, STL ascii/binary) read back with the independent readers as the reference (16 triangles, 12 corners, area 54.37, signed volume 24.17); the grid file has 5,024,369 bytes and reads as 200,000 triangles.

`E` = `✏️s/🔌️plugins/💠️lowpoly/🗿️artifacts/💠️lowpoly/🏅️standards/🔖️1/🪆️subsets/✳️any`, `R` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements`.

## Journeys

| Journey | Does |
| --- | --- |
| `io-import-{glb,obj,ply,stl}` | replace import of a generated file; published surface equals the reader's surface; names (GLB, OBJ); PLY and STL also binary (shifted by 1) |
| `io-export-{glb,obj,ply,stl}` | import the OBJ reference, export, read the download independently; PLY and STL text and binary; OBJ keeps 6 quads and 4 triangles |
| `io-roundtrip-{glb,obj,ply,stl}` | export, replace with a cube, re-import the downloaded bytes, same surface |
| `io-import-undo-redo` | add import, undo, redo, replace import, undo, redo |
| `io-import-reload` | GLB import, reload, same surface and names |
| `perf-import-100k` | 250x400 quad grid: import time, orbit rAF p50/p95/max, reload, pick, translate and undo latency (all in `latencies`) |

Run the perf journey with `--timeout=1800`. Frame times come from swiftshader (software rendering). Import time starts at the execute click, resolution about 100 ms.

## Relies on

| What | Source |
| --- | --- |
| commands `loadMeshRequest` (`mode`), `exportMesh` (`format`), `translateSelection` (`dx`) | `E/✏️editor/📋️manifest/🦀️.rs:104,105,131,147,168`; `E/✏️editor/🌉️args-bridge/🦀️.rs:206,215,216` |
| picker with 8 MiB limit, download effect, undoable add/replace | `E/✏️editor/🎮️commands/📤️media/🦀️.rs:21,46,55,132`; `R/🏛️ShellHost/⚡️host-effects/📥️document-load-effects/🟦️.ts:217`; `R/🏛️ShellHost/⚡️host-effects/📤️export-effects/🟦️.ts:71` |
| format choice by extension, file stem as PLY/STL name, ZIP only with companions | `E/🚪️io/🔀️exchange/🦀️.rs:43,60,70,81` |
| 100,000-face ceiling | `E/🚪️io/🎬️scene/🦀️.rs:16,308` |
| `data-instances-json` (with `label`), `data-meshes-json` | `E/✏️editor/🎭️modes/✏️edit/🪟️windows/🌐️model/🦀️.rs:171,277,294`; `E/✏️editor/⚙️engine/🗃️cache/🦀️.rs:294`; `R/🌐️World3dHost/🟦️.tsx:182,184` |
| view space is z-up, journeys convert back to document space | `E/🧬️schema/🧭️axes/🦀️.rs:7,12` |
| orbit on middle drag, else left drag | `🧰️framework/🔨️modules/🖱️ui/🧱️elements/🎬️Scene/🟦️.tsx:373-380` |

## Guessed

1. `loadMeshRequest` and `translateSelection` rows stage a form with an execute control (they declare arguments); the picker opens from that execute click and Playwright sees a `filechooser`.
2. The `mode` control seats by value, or answers the English or German option label (accepted).
3. The exported box is unpainted (the default "Base" layer is empty), so OBJ and PLY download as single files, not ZIP. A ZIP fails the file-name assertion.
4. Importers keep positions bit-near (compared at 3 decimals) and winding; GLB and OBJ keep the names `box` and `tetra`.
5. One `mod+z` reverts a whole import with the model surface focused; 3 s is enough for persistence before reload.
6. `data-meshes-json` carries the full 100,000-face mesh (no paging or size budget). If it does not, `perf-import-100k` times out at the import.
7. After reload the grid is in view and the world origin projects onto it, uncovered.
8. `translateSelection` with an object selected changes the published instances or meshes.

## Seen in the shared runner (not edited)

`importCube` in `lowpoly-journeys.ts` calls `loadMeshRequest` without values and expects one object. The command declares a `mode` argument (default `add`), so the form is probably not submitted, and add mode would keep the boot document's objects. `import` and `export-{obj,ply,stl}` are likely to fail for that reason.
