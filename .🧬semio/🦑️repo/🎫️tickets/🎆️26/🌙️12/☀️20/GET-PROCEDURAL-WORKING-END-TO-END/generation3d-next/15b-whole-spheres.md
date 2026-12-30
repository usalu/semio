# 15b: union, difference and intersection of two whole spheres

Apply after `15-boolean-contacts-coincident-spheres.patch`.

**Changed.** `boolean_job` first asks `whole_sphere_fast_path` (new `boolean/🌐️whole-spheres/🦀️.rs`). It uses centres and radii only, so seam orientations never matter: coincident, concentric, contained, internally and externally touching, crossing, disjoint. Crossing spheres become two caps charted around the line of centres, sharing one circle edge. Contacts within tolerance are touching without overlap: external touch unites to two lumps and intersects to empty; internal touch cuts to a cavity that meets the outer face in one point. Empty results stay `BooleanError::EmptyResult`, as before.

**Still partial.**
- No notice for touching spheres: the `00-result-notices` contract was not there yet. Wire it where the two contact branches are taken.
- "Whole sphere" means one shell with one spherical face bounded only by its seam and poles. Halves, caps, spheres with voids and earlier results go through the general engine; tangential contact of those is still refused.
- Spheres scaled non-uniformly are not spheres and are unaffected.

**Verdicts needed.** `semio-framework-3d-brep-boolean` (new `whole_sphere_cases`, existing sphere unit tests, differential matrix `sphere-identical-*`) and the TypeScript `whole-spheres` test.

**Checked.** The fixture's lens-formula values agree with manifold-3d (worst relative error 0.0014, run with node). The Rust code has never been compiled or run.
