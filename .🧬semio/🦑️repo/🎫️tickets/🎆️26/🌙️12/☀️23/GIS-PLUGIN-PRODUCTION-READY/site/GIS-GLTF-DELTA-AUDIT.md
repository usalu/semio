# GIS and glTF held source delta

Comparing `.snapshot.rows` for held `4b38ae86e934` and `2124db71c60f`, filtered to GIS and glTF `.rs` and Cargo.toml paths, found exactly two changes among 1,538 paths in each capture (run `20261228T184757743Z-16147-n2newn`). The terrain snapshot manifest gained the two required schema composition/state paths; `2124` and live match. The glTF package caller changed from `map_err` to the invalid `ok_or_else` on the unchanged Result-returning encoder; live has since restored `map_err`. No other scoped source or manifest delta was found.

The hub and standalone terrain lock package rows carry both added terrain edges in `2124` and live. The glTF model package dependency rows are unchanged across both held captures and live in the hub and standalone glTF locks (`20261228T184821232Z-17183-lf8gzg`). This is an inventory and targeted contract comparison, not a compile or a guarantee about unchanged shared dependencies. No source was changed in this audit.

## Fresh held 1518 comparison

Comparing `1518eb069181` with `2124db71c60f` found one changed path among 1,545 scoped GIS/glTF Rust sources, Cargo manifests and lockfiles: the intended glTF package caller changes `ok_or_else` to `map_err` (run `20261228T185221569Z-29126-v6n206`). Direct inspection confirms the held new caller uses the corrected expression. The hub, standalone terrain and standalone glTF lockfiles are byte-identical across the two holds (`20261228T185234507Z-29716-a1mtvv`). No other scoped delta was found. This is not a compilation or a review of unchanged shared dependencies.
