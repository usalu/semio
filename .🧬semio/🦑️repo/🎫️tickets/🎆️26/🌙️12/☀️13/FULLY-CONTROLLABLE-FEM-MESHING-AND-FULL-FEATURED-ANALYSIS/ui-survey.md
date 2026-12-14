# 🧭️ FEM Editor UI Survey (2026-12-13)

`EDITOR` = `✏️s/🔌️plugins/🏗️fem/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/🌐️any/✏️editor`; the 3D editor mirrors it.

## Settings and properties
- **Analysis settings** live in the results panel, `EDITOR/📌️panels/📊️results/🦀️.rs` (~L256): a `number_row` per field calls `setAnalysisSettings`. The command `EDITOR/🎮️commands/🧮️set-analysis-settings/🦀️.rs` patches one field through `apply_field()` and emits `UpdateAnalysisSettings`.
- **Region mesh size** lives in the inspection panel, `EDITOR/📌️panels/🔍️inspection/🦀️.rs` `region_rows()` (~L303): `number_row("region.mesh-size", …, "patchRegion", "meshSize", id)`.
- **Labels**: `🗣️terminology/🦀️.rs`, `Fem2dLabels` with `native_en`/`native_de` pairs.
- There is no schema-driven inspector. Rows are hand-built.

## Mesh preview vs analysis mesh
- Both call `semio_s_fem_mesh::triangulate` with `max_edge = region.mesh_size`, from `⚙️engine/◻️2d/🗺️mesh-preview` and `⚙️engine/◻️2d/🕸️meshing`, so the two meshes are the same.
- **Blocking limit:** the mounted session admits at most `MOUNTED_MESH_POINT_SLOTS = 80` points and `MOUNTED_MESH_TRIANGLE_SLOTS = 40` triangles.
  - They are aliased as `SESSION_MAXIMUM_MESH_POINTS/TRIANGLES` in `🧵️session/🪪️session-constants-and-owner-catalog/🦀️.rs` L27-29.
  - They are checked in `🧵️session/🏗️model-build-job/🦀️.rs` L164.
  - `add-region` and `patch-region` reject mesh sizes that would exceed them.
  - Controllable meshing needs these fixed slot caps replaced by the document's `mesh.maxElements` budget, backed by retained capacity sized from it.

## Results scalars
- Today the contour is von Mises only: `StressScalar::VonMises` at `mesh-preview` L54, with `VON_MISES_BANDS` in `⚙️engine/🖥️app-surface/🦀️.rs`.
- Adding a scalar touches:
  - the `set-result-display` command and the results-window config schema;
  - the results panel `select_row` (~L249);
  - the results-window contour branch (~L609) and its legend (~L154);
  - the terminology labels.

## Matrix rows
- Rows are built by `matrix-v3/checks-core.mjs` `mk(id, area, action, expected, inv, run, o)`.
- Examples: `checks-model.mjs` L55 is the `region-mesh` edit and L228 is `setAnalysisSettings`. Register the area in `RANK` in `run.mjs`.
