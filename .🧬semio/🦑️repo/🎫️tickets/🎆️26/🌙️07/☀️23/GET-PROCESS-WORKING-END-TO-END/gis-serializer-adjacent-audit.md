# GIS Serializer Adjacent Audit

The retained `9d8662bce1cb` build failed on the GIS map viewer's inclusion of the shared `🚪️io/🦀️.rs`, which calls the UTF-8 `txt` export serializer. The cut and current shared IO file had the same SHA-256 prefix `cbc80d51307048fe`. The viewer mirror changed during the separate repair: cut prefix `e797e7d478b2b2ed`, observed live prefix `3d7b6c18898edc2e`.

The `semio-s-artifact-gis-gismap-mutations` owner defines the UTF-8 serializer, and the top-level map and inferences-test mirrors already expose it. The editor mirror does not include that shared IO component; it only re-exports its text snapshot. The terrain root separately exposes its own txt serializer from its schema owner. No second definite missing serializer export was identified in this bounded static inspection. This is not a Rust type-check or a guarantee about downstream feature combinations; no build or production edit was made by this audit.
