# 📓️ Tools around the run (track `tools`, 2026-12-23/24)

## Audit: what comparable software offers around a run

Columns: RS = RealityScan, MS = Metashape, PC = Polycam (from product knowledge, not re-checked online). "Remodel" is the state found in the sources on 2026-12-23. Ordered by user value.

| # | Feature | RS | MS | PC | Remodel before this work |
|---|---|---|---|---|---|
| 1 | Export with texture (OBJ+MTL, GLB, PLY, STL, LAS, 3MF/USDZ), unit, up axis, texture size | yes | yes | yes | only "Export Mesh" (GLB) in the UI; OBJ/PLY/STL/LAS serializers exist without texture or options |
| 2 | Real scale (two points and a distance), ground plane, origin | yes | yes | yes (scale, measure) | none; no metric scale is ever produced |
| 3 | Reconstruction region / crop box, proposed automatically | yes | yes | crop | none |
| 4 | Guidance: empty states, quality presets, explanation per setting, what to photograph again | partly | partly | yes | parameters with names only; no presets; QC shows numbers |
| 5 | Mesh tools: simplify, smooth, close holes, remove small parts, delete selection, flip normals | yes | yes | simplify, crop | engine algorithms only, no commands after a run |
| 6 | Camera frusta with thumbnails, view from a camera, picture of a camera | yes | yes | no | camera positions as points |
| 7 | Display modes: solid, wireframe, textured, normals | yes | yes | yes | textured/vertex colour only |
| 8 | Sparse points coloured by error or view count; depth and confidence pictures; match view | yes | yes | no | point colours only |
| 9 | Live partial cloud and mesh during a run | yes | yes | no | provisional sparse cloud and cameras |
| 10 | Read-only viewer with the same display options | n/a | n/a | yes | viewer with all layers, no options |

## Plan and ownership

Order of building: 4 (no schema change), 2+3 (two new mutations), 5, 1, 6/7/8/10.

## Shell mechanisms the interactions must use (read, not run)

| Need | Mechanism |
|---|---|
| Pick a point on the mesh (scale, ground, origin) | `selection.toolPick` set → host sends `worldToolPick {id, granularity, position}`. Point clouds cannot be picked |
| Point on the ground plane | `worldPointerDown {x, y, z}` |
| Region box handles | `targetVolumesJson` with gumball relocate (Puzzle's `relocateTargetVolume {volumeId, mode, before, after}`) |
| Face selection | `selection.targets.face` + `componentIds` (lowpoly) |
| Camera click | camera frusta as pickable instances; `setCamera` moves the view |
| Display modes | `selection.shading` `solid`/`wireframe`; textures via materials; no normal arrows, so normals are vertex colours |
| Progress and cancel in 3D | `statusJson` |

Not wired today: remodel handles no world pick event, and `placeGcpObservation` is not bound to clicks in the Frames window.

## Decisions

- Placement and region are schema fields (`placement`, `region`) with `update-placement` / `update-region`, landed by the `inputs` track (coordinator's decision; a document asset was rejected). Region is an oriented box in reconstruction coordinates; a placement change never rewrites it.
- The region reaches the engine as `EngineParams.region` (oriented box), added by the `quality` track.

## State 2026-12-23 21:30 (all staged in `~/.rb/work/tools/new`, nothing in live)

Staged: quality presets and per-setting explanations; capture advice with the pictures to retake; alignment math (scale, ground, origin, region); mesh editing tool run (simplify, smooth, fill holes, remove small parts, keep largest, flip normals) with a Mesh panel; Export tab (GLB, OBJ zip, STL, PLY mesh and cloud, 3MF, LAS; unit, up axis, texture size; cancel); display modes and camera frusta in editor and viewer; view from a camera; camera selection followed by the Frames window.

Checked: the five kit Bun oracles pass (23 tests). No Rust compiled yet; first build queued.

Open:
- Scale, ground, origin and region commands wait for `placement` / `region` from the `inputs` track.
- Delete selected faces: no face picking in the Model window yet.
- Export progress reads "Completed units" without `%`: `ArtifactOperationProgress` has no total (framework).
- Frames measures (slider, stream select) do not show a camera picked in the Model window: measures cannot read transient state (framework).
- No sparse colouring by error or views, depth and confidence pictures or match view yet.
- Dropping vertex colour alpha and clearing the watertight report after a mesh edit.

## State 2026-12-23 21:40

- First batch `~/.rb/work/tools/new`: build queued (kit, modes, viewer, io, workflow commands, editor); lands fifth in the order in `📓️session-rules-2026-12-24.md`. Merge live into the staged copies after every other landing.
- Second batch `~/.rb/work/tools2/new` (on top of the first; `stage.sh` there): inspection previews written; export percentage and Frames measure follow wired against the runtime track's staged framework; alignment/region and face selection being written by agents. Lands seventh.
- Not done: match view with pictures reduced to about 1024 px long edge and normalised match coordinates, full crop on zoom; the same previews in the read-only viewer. The agent doing both stopped on a usage limit (resume agent `a3b62296bbbf79923`).
- Asked: runtime stores inspection data (builders in editor-kit `inspection`).

## State 2026-12-23 21:50: second batch is feature-frozen

Written in `tools2/new`, uncompiled: alignment and region (crop includes the clouds; live trace is placed), face selection by gesture (no id lists; delete bitset up to 131,072 displayed faces), sparse colouring, depth and confidence pictures, match view with reduced pictures and zoom, the same previews in the viewer, export percentage and Frames measure follow.

Framework needs (runtime track): camera in `worldPointer*` payloads (without it a gesture right after auto-fit can pick wrong faces), plus its staged percentage and measure changes. Builders for stored previews are in the io crate (`io::inspection`).

Before its first build: merge live, recount routes (61 at the last check), compile.
