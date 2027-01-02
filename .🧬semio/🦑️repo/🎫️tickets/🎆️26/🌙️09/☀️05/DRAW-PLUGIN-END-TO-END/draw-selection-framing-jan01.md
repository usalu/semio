# Draw selection framing and text entry

Fit Selection now uses the prepared frame of all visible selected artwork, including locked layers. Editable handles still use the separate unlocked selection bounds. The vector projection test exercises locked-only, mixed, and editable-only selections with distant unselected artwork. A SQLite oracle independently validates the separate unions.

A retained canvas reuses these two extents for the exact prepared build and selection. Unbound pictures and selections larger than the existing 256-node overlay allowance still compute the complete bounds. For a content-capable canvas, fitting a valid selection or using the captured initial frame no longer requires projecting all scene nodes for the framing calculation. The active group remains included in the projection used by its overlay.

The independent SQLite fixture passed. The focused limits check found nothing near or over quota, and the scoped diff passed whitespace checks. The grammar audit found no new diagnostics across 38 files. The direct-call audit found zero candidate arity mismatches in 132 inspected Rust files. The integration and memo regressions have not been run with native Cargo.

Other verified source changes in this batch are [pattern opacity matching](./select-same-pattern-opacity.md), [SVG HSL angle units](./svg-hue-angles.md), and [Escape during IME type-ahead](./type-ahead-ime-escape.md). The last fix preserves Escape in a live composition when the platform omits the keyboard composing flag. The [remaining editor-arrival IME handoff](./type-ahead-ime-handoff-audit.md) needs a shared owner that preserves the authoritative committed input.
