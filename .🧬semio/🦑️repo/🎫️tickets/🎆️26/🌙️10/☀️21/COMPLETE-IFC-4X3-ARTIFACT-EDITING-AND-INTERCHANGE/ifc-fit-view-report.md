# R170 whole-view Fit candidate

The composable app and viewport transforms are in `ifc-fit-view-overlay.ts`; the independently pinned R170 preimages and postimages are in `ifc-fit-view-plan.json`. No ordinary files were changed.

Fit, Home and isolation use the same viewport action and a callback that resolves the current type preview or placed/visible/isolation preview. It checks the existing fixed-size view AABB and canvas CSS dimensions, uses `focusPreviewBounds`, preserves yaw, pitch and active section, and invalidates pending picking before redrawing. It performs no mesh traversal. Missing model, empty or degenerate bounds, nonfinite data and zero-size canvas are no-ops. The unclipped AABB is conservative for an active section.

The language-neutral JSON cases validate with AJV. JSDOM exercises the actual viewport button handler and Home keyboard handler using the actual fit helper and independent projected-corner math. It covers placed, visible, isolated and type views; square, portrait, landscape and off-center bounds; camera orientation; 80% margins when zoom is not clamped; invalid/empty no-ops; and zoom clamp extremes. Six tests and 65 assertions pass (20261229T121341073Z-91446-u5qbe5); the old viewport fails the matrix (20261229T121340934Z-91447-x4fx29). Strict TypeScript on exact R170 sources passed (20261229T121351062Z-91744-3x92ly).

The renderer and scheduler are not exercised end-to-end in these tests. Real browser Fit, keyboard focus, type/isolation transitions, section and a large scene should be checked on the packaged candidate, including that the R169 frame-supersession fence rejects an old frame. A minimum zoom clamp can prevent the 80% margin on extreme bounds.
