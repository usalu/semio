# GIS terrain: ranked gap list

Basis: seven read-only audits (commands, viewer and camera, io, schema and history, accessibility and German, performance, tests). Claims came from reading code. Status below was re-checked against the source on 2026-12-23. "Done" means present in source; Rust evidence is only as good as the last row of the test table.

Short paths: `S` = `✏️s/🔌️plugins/🌍️gis/🗿️artifacts/🏔️gisterrain/🏅️standards/🔖️1/🪆️subsets/✳️any`, `T` = `🧰️framework/🔨️modules/🗺️surface/🏔️terrain`, `L` = `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🗺️WorldTerrainLayer`, `W` = `🧰️framework/🛍️products/💻️os/🔨️modules/♾️infinite/🌍️world`.

| Rank | Gap | Status and evidence |
|---|---|---|
| 1 | Load failures invisible | Done. `L/🚦️load-status/🟦️.ts:17` notices with retry and cancel, `L/🟦️.tsx` publishes a data failure. WGPU: `T/🚦️load-status/🦀️.rs`, `W/🎛️host/🏔️terrain-overlay/🦀️.rs`. |
| 2 | No ramp choice or legend | Done. `S/✏️editor/🎮️commands/👁️view/🦀️.rs` `configure_terrain_display`, `L/🧭️legend`. WGPU: `W/🧱️scene/🦀️.rs` `TerrainPaint`, `T/🧭️legend/🦀️.rs`. |
| 3 | No slope, aspect, hillshade | Done. `T/🎨️display`. Sun azimuth and altitude per window added. |
| 4 | No readout, distance, profile | Done in React (`L/📏️measure`). WGPU: `T/📏️measure/🦀️.rs` and `W`; open there: typed coordinate entry, profile table and profile hover readout (the painted overlay has no text input or table). |
| 5 | GeoJSON import refused by export | Done. One set of limits, `S/🚪️io/📝️text/🌍️geojson/🦀️.rs:5-9,43`. Stale "24 KiB" description in `S/✏️editor/🦀️.rs` corrected to 256 KiB. |
| 6 | Exaggeration accepts zero and negative | Done. `S/🧬️schema/📸️snapshot/🦀️.rs` `exaggeration_in_range`, used in the mutation diff `:11` and `S/✏️editor/🎮️commands/🏔️exaggeration/🦀️.rs:35`; default 1.0. |
| 7 | No fit or reset view | Done. `fitTerrainView` in editor and viewer. |
| 8 | ASCII grid rejects `dx`/`dy` | Done. `S/🚪️io/📝️text/🏔️ascii-grid/🦀️.rs:11,120` and `IGNORED_HEADERS`. |
| 9 | English-only refusals, "Formart", address mix, body ids | Done, string by string audit: German uses "du" throughout; wording, casing and spelling fixed. Open: mutation refusal messages and a few viewer faults are English only (the outcome API takes one string), and the GeoJSON refusal detail is English only. |
| 10 | Grid 65×65 cap | Done: 129×129, `T/🕳️missing-samples/🦀️.rs:4`. Numbers in `📓️grid-size.md`; 257×257 stays blocked by the sync ceiling (side 157 at most). |
| 11 | Blocking grading and contours, full-grid stamps | Done. Contours report progress (`PREVIEWS`); stamps visit their footprint (`S/🧬️schema/💡️inferences/📐️elevation-edit/🦀️.rs:152`); grading stays one step because it measured 0.1 ms at 65×65 and 4.9 ms at 257×257 (`📓️performance.md`). |
| 12 | Picking scans every triangle | Done. `T/🎯️pick/🦀️.rs:95` walks only the cells along the ray. |
| 13 | No shortcuts; no viewport control | Done. Shortcuts V R L S M D T G, F, 1-4 (viewer: F, 1-4). Brush outline added. Flatten and grade region have viewport gestures (`terrainFlatten`, `terrainGrade`). |
| 14 | Dead command handlers | Not a defect: `set_camera::handle` and `configure_terrain_brush::handle` are the arms `app_commands!` requires. Left as is. |
| 15 | Missing tests, unmounted folders, unrun oracle | Pick and topology tests exist. Open: the two `S/🧪️tests` folders are listed in the repo's `🧭️test-registration/🧪️tests/orphans.json`; `🐍️polar.py` not run (needs `pyproj` and `shapely`, not installed; installing means downloading). |

## Added beyond the list

Two more examples (Alpine Valley, Volcano Crater; computed landforms, not survey data), contour labels, sun position, brush outline.

## Open for a user

| Item | Reason |
|---|---|
| Drag and drop import | With a worker of the coordinating session (`World3dHost`). |
| Keyboard focus for WGPU Retry, Stop loading and Clear | Needs focusable controls in the Shell. Escape clears the measurement. |
| Contour limits 4 096 segments, 512 routes | Unchanged; dense surfaces are refused more often at 129×129. |
| Labels on DEM tile terrain | Occlusion needs the embedded elevation grid; tile terrain labels are only de-overlapped. |

## Tests

| Run | Result |
|---|---|
| `repo test-file` on all terrain `*.ts(x)` tests, 2026-12-23 | 29 files passed, 0 failed. `🧪️tests/🔬️rust-package-commands/🟦️.ts` declares no runner and was not run (exit code 2). |
| Rust | see below |
| App in the browser, React and WGPU | not run (coordinator) |

## Checked and fine

No reachable `todo!`, `unimplemented!` or ignored tests in terrain code. Every registered command has a dispatch arm. NaN and infinite input is rejected. Replay is deterministic. Undo inverses read from the base snapshot.
