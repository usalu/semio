# 🧹️ 27: retained straight sweep with the path in the profile plane

`27-retained-sweep-in-plane.patch` stacks after `90-wire-*`; `99b-sweep-journey.patch` after `99-journeys.patch`. `95-review-kernel.patch` dry-runs cleanly on top.

## Changed
- `plan_straight_sweep` places the face with `turn_to_path` (now public): polygon faces through the prism draft, circle faces as an exact cylinder.
- Notice `sweep.profile-turned-to-path` through `straight_sweep_adjustment` (registry, engine, session, flow job).
- The area centroid no longer allocates, as retained turns are allocation-receipted.
- Native registry depends on `semio-framework-3d-brep-sweep`; regenerate the lock files.
- Two turned cases (20π, 12) in the straight-sweep fixture, Rust and Manifold tests.
- Journey `sweep-in-plane`: a circle swept along a two-point polyline, extents 4×2×2.

## Still refused
- A profile with holes in the path plane: perforated extrusion takes no placement.
- A path built by `brep.curve.line`: the retained sweep accepts only wires (unchanged).

## Found
Retained jobs do not receipt the heap of their notices (all of `90-wire`). The audited fixture drivers would fail on any adjusted result, so the new test drives the turned cases without the heap audit.

## Verdict needed
No cargo or repo command ran. Rust is unchecked by a compiler. The Manifold test passed under `node:test`; the matrix oracle and workflow schema passed; the journey has not run in a browser.
