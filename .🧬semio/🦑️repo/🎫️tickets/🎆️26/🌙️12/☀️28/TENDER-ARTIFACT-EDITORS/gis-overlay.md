# GIS overlay package

Restored the missing `semio-s-artifact-gis-gisterrain-overlay-commands` package at the editor's existing dependency path. Its crate entry mounts the existing overlay source and re-exports the existing schema, snapshot and mutation owners. This preserves the source and ownership split; no overlay implementation was copied. The editor dependency already points to this package.

Nightly Cargo metadata for the hub resolves the package graph. The library itself was not compiled in this task, so metadata alone does not establish type correctness. The Tender source-preservation work is separately covered by its descriptor tests; full native build remains with the parent worker.
