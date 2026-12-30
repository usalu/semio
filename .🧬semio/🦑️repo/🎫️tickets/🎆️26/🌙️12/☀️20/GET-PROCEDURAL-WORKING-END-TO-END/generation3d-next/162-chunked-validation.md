# 162 — chunked validation (package P2)

- `BodyValidationJob::step`/`step_scoped`: shell closure one shell per unit, winding one face, self-intersection one admit/face/pair/release per unit. Same findings; closure findings are now in ascending edge order (were hash order).
- `step_scoped` with a scope: the three checks now walk only reached shells, faces and solids, as its doc states. `step`/`validate_body` unchanged.
- New `close(&mut self) -> bool`: one buffer per call; a closed job does nothing and never `passed()`.
- Funded path (`step_funded*`) untouched.
- Files: `✅validation/{🦀️.rs, 🧩️chunked, 🎟️loop (two fields pub(super)), 🧾️findings, 🧪️tests/{🧩️chunked, 🧫️fixtures/🧩️chunked}}`.
- Verdicts needed: `semio-framework-3d-brep-validation`; `semio-framework-3d-brep-operations` (`scoped_validation_units_follow_the_result_and_not_the_arena`: unit ratio now includes these checks, not run).
- Ran: TypeScript oracle under Node (2/2). Rust not compiled.
- Reviewer: unit counts in the Rust test; `🧪️tests/🌳️broadphase` was already unmounted and stale, left as is.
