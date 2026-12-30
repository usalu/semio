# 07 — draft beside curved faces

Refusal `draft.curved-face` is removed. Apply after 04.

## What changed (`B/🛠️operations/↔️offset`)
- A cylinder whose axis is the neutral normal becomes the cone through the same circle on the neutral plane (frame keeps x/y so p-curves keep their seam side; the face orientation bit is toggled when handedness changes).
- A selected face pulls every face it continues into without a crease along with it. A group reaching a face that cannot taper (horizontal fillet, sphere, torus, spline) is left as it was.
- Creased curved neighbours are recomputed by intersection (04 machinery, surface intersection as fallback).
- Typed report `OffsetAdjustment` (`draft.cylinders-to-cones`, `draft.tangent-faces-drafted`, `draft.faces-left-undrafted`, EN/DE), read with `DraftJob::adjustments()`.
- Fixture `curvedDrafts` (analytic, confirmed with manifold-3d under node) with Rust and TypeScript tests.

## Open
The report is not yet on the shared result-notice contract (see 00-result-notices). Planar faces selected alone keep the refusals `draft.face-parallel-to-neutral` and `draft.pull-does-not-taper`. Nothing compiled or run in Rust.
