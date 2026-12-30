# Drag drawing constraint audit

In `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🖊️dwg/🏅️standards/🔟ac1024/🪆️subsets/✳️any/✏️editor/🕹️interaction/🦀️.rs`, `pointer_up` computes the release point with `aim` at line 298 before pushing the drag start at lines 328–329. With no existing points, ortho and polar have no origin and cannot constrain the endpoint.

Repro: on an empty canvas with ortho enabled and object/grid snap disabled, choose Line, press at (0,0), drag to (20,10), release. The emitted line ends at (20,10), although two-click drawing with ortho constrains the second point to an axis. The first drag also cannot compute from-dependent perpendicular or tangent snap.

Add a neutral fixture exercising click-click and press-drag with equivalent coordinates, asserting matching constrained endpoint and committed geometry, plus a from-dependent snap case. Resolve the start first and aim the release against it. Source-derived; no running desktop reproduction or test was executed.
