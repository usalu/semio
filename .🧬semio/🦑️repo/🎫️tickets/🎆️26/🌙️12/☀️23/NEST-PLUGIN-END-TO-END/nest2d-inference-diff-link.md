# Nest 2D inference contour diff linkage

The WASI build reported two missing `crate::diff` paths in the retained stock contour source. `ContourAnchorEdit` and `ContourAnchorProjection` already belong to the separate `semio-s-artifact-nest-2d-diff` crate, which depends on the schema crate and not on inference. The inference package now declares that existing workspace dependency and reexports its canonical `diff` module in the same form as the parent artifact crate. The contour types and projection implementation were not duplicated or changed.

The focused link check compiled the actual inference reexport against a separately compiled typed owner adapter and checked both referenced paths; SQLite independently checked the declared dependency graph is acyclic. The existing real extracted retained-source fixture passed projection, flattening, guarded rejection and early cursor abandonment checks, with SQLite independently verifying anchor and adjacent control translations. These focused checks do not replace a full workspace or WASI build.

The 2D and Hub workspace lockfiles currently lack the new local dependency edge. They were deliberately left untouched; the next official native build owner must refresh the selected workspace locks before a locked build. No release or compiler grant was started in this repair.
