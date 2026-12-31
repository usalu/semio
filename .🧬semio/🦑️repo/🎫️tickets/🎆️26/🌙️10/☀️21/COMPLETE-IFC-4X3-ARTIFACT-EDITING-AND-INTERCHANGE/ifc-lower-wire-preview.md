# Original AdvancedBrep selected-side wire candidate

The ticket-only inspectLowerWirePreview function exposes four independently identified source-side boundary segments in the existing CurveLine shape used by inspectSelectedDirectrix. It accepts the original source, selected product #181, the caller's existing geometry diagnostics, a cancellation signal and a caller-supplied current-model/selection guard. It requires the existing geometry.unsupported-item finding referencing #181 and #180, and returns the original diagnostics array unchanged. It returns no mesh or fill. Its English and German notices explicitly state that trim and solid are unvalidated and the output is not for measurement.

Each segment is read from the 3D authored u-lower, v-linear side-surface controls after the [lower-loop certificate](ifc-lower-loop.md), not from a guessed 2D-to-3D lift. The exact source pin and checked identity object/context placement make the returned coordinates also the original model's world metres. Each record supplies native edge, curve, incident face and surface IDs and vertex IDs; curve IDs are provenance only, not a claim that the bare polyline was embedded. Lines follow the cap edge direction:

| Edge | Face / surface | Vertex IDs | Exposed 3D endpoints in metres |
| --- | --- | --- | --- |
| #49 | #131 / #122 | #30 → #36 | (−0.5,−0.5,0) → (−0.5,0.5,0) |
| #61 | #179 / #170 | #36 → #34 | (−0.5,0.5,0) → (0.5,0.5,0) |
| #57 | #163 / #154 | #34 → #32 | (0.5,0.5,0) → (0.5,−0.5,0) |
| #53 | #147 / #138 | #32 → #30 | (0.5,−0.5,0) → (−0.5,−0.5,0) |

The caller must supply diagnostics and guard for the same selected source and must display the notice with the lines. The candidate is an exposed data contract, not a shipped UI or a browser-rendered overlay. It admits only the pinned original bytes and selected identity; it checks the source owner and frame, bounds source length, checks cancellation and staleness during staged work, and rejects an absent unsupported diagnostic. It does not assert lower trim embedding, cap fill, complete shell, manifoldness or solid validity. The ordinary geometry path still reports zero meshes and unsupported #180. No ordinary source, suite or release artifact was modified.

The real-source test executes the ordinary parser and extractor, verifies its actual unsupported diagnostic and empty geometry, preserves its diagnostics by identity, compares exact four CurveLine results and provenance IDs, and independently checks line lengths with Three.js. It exercises wrong owner, missing diagnostic, changed source, cancellation and staleness. Focused test **20261230T172859733Z-79645-sxiwkr**, one test / 18 assertions; isolated typecheck **20261230T172911065Z-80956-8hj9al**. Earlier independent NURBSSurface checks, exact source geometry and Ajv language-neutral cases are recorded in [lower-loop evidence](ifc-lower-loop.md).
