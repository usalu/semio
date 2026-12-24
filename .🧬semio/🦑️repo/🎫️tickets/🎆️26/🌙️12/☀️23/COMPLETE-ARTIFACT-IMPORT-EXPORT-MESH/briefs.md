# Briefs for split work

Each part below moved from its first owner to its own agent. The new owner owns the named folders under `✏️s/🔌️plugins/` (unless another path is given) plus their compositions under `🌎️hub/🧩️compositions/`, and nothing else. The first owner stops editing them.

Taking over: look for `handover-<part>.md` in this folder and for files changed since 21:17 today in your folders. Continue from those edits, do not restart or revert them. If files there are still changing, wait for the handover note while you read.

General rule for artifact parts: register `IoEntry` edges to and from the named hubs with the recipe's constructors; convert units and axes once; return a diagnostic for every loss; replace or delete empty `register() {}` leaves; keep a direct file format converter only where it preserves more than the hub route, after checking who calls it; keep the TypeScript mirror and parity fixture in step. Test each edge with an asymmetric example as a round trip or a stated loss.

| Part | First owner | Folders | Edges |
|---|---|---|---|
| block | puzzle-block | `🧱️block` | 2d <-> `drawing`; 3d <-> `mesh`, `brep` where solids exist; 5d <-> `mesh` and `drawing`; all -> `table`, `graph`; <-> `kit` where the content is one. Direct block <-> puzzle edges stay with puzzle-block. |
| remodel | lowpoly-remodel-procedural | `📸️remodel` | <-> `mesh` for textured mesh and point cloud, <-> `image` for source frames. Reuse `scene_mesh_semio`, `scene_textured_mesh_semio`, `scene_cloud_semio`, `scene_from_semio_mesh`, `scene_from_semio_cloud`. |
| procedural | lowpoly-remodel-procedural | `🌀️procedural` | generation2d <-> `drawing`; generation3d <-> `mesh`, -> `brep` if solids. An import is a fixed input; no invented rules. |
| bim | cad-bim-process | `🏙️bim` | <-> `model`; -> `brep`, `mesh`, `table`; from `brep` and `mesh` as unclassified elements with a diagnostic. |
| process | cad-bim-process | `🏭️process` | <-> `brep`, <-> `mesh`, -> `flow`. Reuse `🧱️brep-converters`, `🌉️converters`, `🔀️flow-and-scene-converters`. |
| gis | fem-gis-wfc | `🌍️gis` | gismap <-> `drawing`, <-> `table`; gisterrain <-> `mesh`, <-> `image` as height map if scale fits. Keep the coordinate reference system or name its loss. |
| wfc | fem-gis-wfc | `🀄️wfc` | bitmap <-> `image`; grid2d and 2d <-> `drawing` or `image`; grid3d and 3d <-> `mesh`. An import becomes the sample or fixed cells; no invented rules. |
| raster | draw-raster-note-writer | `🖨️raster` | <-> `image`, layers as frames or composited with a diagnostic; fix `import-png-file`, which always errors. |
| note-writer | draw-raster-note-writer | `🗒️note`, `✒️writer` | note <-> `document`, -> `drawing` for ink, real SVG import or none; writer <-> `document`, `text`. |
| norm | engineering | `📕️norm` | One shared implementation for all 15: <-> `value`, -> `table`, -> `document`; iso16757 and vdi3805 also -> `mesh` or `brep`. Structural safety values: no number or unit may change, missing inputs stay missing and are named. Test exact equality for all 15. |
| energy | engineering | `🔋️energy` | <-> `model`, <-> `mesh`, -> `brep`, -> `table`; register the epJSON leaves. No invented constructions, schedules or loads. |
| logic | graphs | `➗️mathematical`, `📜️imperative`, `🌿️vcs` | equation <-> `text`, <-> `value`, -> `document`; procedure <-> `text`, -> `flow` if it maps; vcs -> `graph`, -> `table`, back only if honest. |
| timeline | media-misc | `🎞️animate`, `🎥️shooting`, `🎬️sequence` | presentation <-> `presentation`, -> `document`; shooting <-> `mesh`, from `image`; sequence <-> `video` or `animation`, <-> `table`. |
| hubs-text | hubs-media | hub subsets `document`, `presentation`, `text`, `table`, `value` in `🗄️stdio/🗿️artifacts/🧿️semio/🏅️standards/🔖️v1/🪆️subsets/` | Every edge among these five, their file format leaves, new text, table codecs edges (txt, md, csv, tsv, xlsx), and the PPTX placeholder text fix. Edges that touch drawing, image, graph or flow stay with hubs-media. |
| codecs | formats | stdio artifacts `idf`, `inventory`, `idml` in `🗄️stdio/🗿️artifacts/` | Complete the missing codecs from the published specifications, with both carrier edges, sniffing and hostile input tests; state what is left out. |
