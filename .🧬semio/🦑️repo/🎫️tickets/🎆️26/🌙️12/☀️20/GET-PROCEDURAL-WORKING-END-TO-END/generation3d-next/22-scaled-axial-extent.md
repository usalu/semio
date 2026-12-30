# 22: non-uniform scale of long cylinders and cones

**Changed.** The converted NURBS cylinder or cone now reaches twice the trim's axial parameter (at least 1e6): new `Surface::transformed_over`. The truncation refusal is removed. The result is exact, so no notice.

**Kept.** `transform.unrepresentable-scale` for a conic without a recipe: by the code that needs a non-finite radius or sweep, which has no sensible answer.

**Tests.** `non-uniform-scale` fixture (far rim point, analytic and manifold-3d volume). Needs a verdict: `semio-framework-3d-brep-construction` (or the crate owning `transform`), `-surface`, the TypeScript test. **Never executed.**
