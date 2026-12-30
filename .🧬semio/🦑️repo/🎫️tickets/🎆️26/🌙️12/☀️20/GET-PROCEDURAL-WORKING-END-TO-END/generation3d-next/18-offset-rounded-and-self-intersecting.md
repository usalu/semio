# 18 — rounded and self-intersecting offsets

Apply after 17.

## What changed (`B/🛠️operations/↔️offset`)
- `offset.round-corner-surface` and `offset.cone-round-corner` removed: corners that cannot be rounded (also when the rounding pass itself refuses the edges) stay sharp, reported as `offset.corner-kept-sharp`.
- Complete torus grown past its ring: trimmed spindle solid, `offset.self-intersection-trimmed`.
- Torus fillet patches that stay clear of the axis may get a tube wider than the ring.
- Round faces that run out: rounded edges/corners of a convex tangent solid at inward distance, holes of a convex planar solid at outward distance — removed, `offset.faces-removed`.
- Fixtures (`reshaped`) with analytic / manifold-3d values, Rust and TypeScript tests.

## Refusals kept, and why
- `offset.torus-self-intersects`: only for a bare surface (single-face offset, thicken) or a torus patch that reaches the axis inside a larger solid; needs surface self-intersection trimming.
- `offset.radius-collapses`: a solid that vanishes (sphere, torus tube, cylinder), and collapsed faces in non-convex solids or open shells (needs general defeaturing).

## Needs verdict
Spindle torus (first torus face with minor > major): tessellation, mass properties and `validate_body` are unverified. Nothing compiled or run in Rust.
