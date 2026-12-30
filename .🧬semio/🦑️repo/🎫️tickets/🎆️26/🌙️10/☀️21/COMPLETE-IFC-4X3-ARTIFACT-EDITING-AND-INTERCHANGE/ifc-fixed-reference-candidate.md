# Ticket-only fixed-reference sweep candidate

The candidate is intentionally narrow and has not been installed or integrated as a release. `ifc-fixed-reference-overlay.ts` exports `fixedReferenceUpdates()`, guarding the current ordinary source SHA-256 values and replacing three owners. The adjacent `ifc-fixed-reference-candidate.ts` is the contributed owner function; it is inserted virtually into the existing sectioned-solid owner so it reuses its native profile parser, section triangulation, represented winding, writer grants and cancellation. The current candidate handles directly represented occurrence geometry only; mapped occurrence and Type routes still refuse.

The fixture's positive vertical fixed reference is restricted to that direction. Its derived operator is restricted to an unscaled, untranslated quarter turn with default second axis. The first fixed profile axis is vertical-reference projection into the normal plane, namely gradient `up`; its second axis is `-left`. The authored derived operator maps (x,y) to (y,-x), so their composition is exactly `left*x + up*y`. Matching the existing native sectioned-solid sampler and arithmetic order yields byte-identical position and index arrays against the separate official `sectioned-solid-horizontal.ifc` on the same gradient and station domain. This is a geometric equivalence for this admitted operator, not a general equivalence of the two IFC entities.

The gradient owner additionally reports the minimum vertical-profile forward tangent, using endpoints of each admitted line or short circular segment. Existing gradient admission requires positive forward tangents and circle angular spans under pi/2; cos over that admitted positive domain has its minimum at an endpoint. Requiring at least 0.5 gives a whole-path, not sample-only, lower bound on projection of vertical reference into the directrix normal plane. Existing gradient admission also tests handoff position and tangent, and the same knot-aware sampling, curvature envelope, value grants, and cooperative yields as the sectioned owner are preserved. Other references, profile operators, non-length trims, out-of-range or reversed limits remain refused.

## Evidence

- Exact original `fixed-reference-swept-area-solid.ifc` #107/#113 produces 392 vertices and 780 triangles, with analytic first/last corners, closed oriented triangle incidence and Three.js nondegenerate face/volume checks. The independent language-neutral vectors are `ifc-fixed-reference-cases.json`.
- `ifc-fixed-reference.test.ts` covers source refusal, a self-intersecting profile, a synthetic low-conditioning path, native source Position translation, a reflected owner frame, whole mesh/index equivalence with the independently authored sectioned fixture and cancellation during the actual `fixed-reference` progress phase: 9 tests / 3,167 assertions, receipt `20261230T025647755Z-96249-hxgq1i`.
- The three virtual ordinary owners pass strict TypeScript, receipt `20261230T025651996Z-96475-pqswo7`. A nine-asset candidate build from current ordinary app and this overlay succeeds, receipt `20261230T025657983Z-96816-zxgdjj`. Chromium paints the original model and downloads original bytes unchanged, receipt `20261230T025709345Z-97293-i2mmjb`.
- WebIFC 0.0.81 independently identifies and meshes #113, but does **not** provide a suitable trim oracle: its result spans approximately x=0–886.65, with volume ~8436, while the declared 300–600 interval yields ~2700. The independent output is `ifc-fixed-reference-webifc.ts`, receipt `20261230T025224703Z-82886-pbp4bj`; a whole-directrix result is not used as a correctness target.

## Source pins

| Owner relative to IFC4.3 any root | Before SHA-256 | After SHA-256 |
| --- | --- | --- |
| `🚪️io/geometry.ts` | `6e3edd96ebbf2a944f6ef97bad2110166e43c61401e8daa66a84aae818468e73` | `f1c3c801cb094db3037dc0fcb2933dd036716cb7a8f43fd81002f500441198af` |
| `🚪️io/geometry/sectioned-solid.ts` | `5c2c95f1072ece607bfabeb71e54d183e63362a4cfe173195fe16b1cd5b3c21d` | `e58f180e46fe43e6e73893b808d6a0d1e685c52ddde5fb572226f3a9eff807df` |
| `🚪️io/geometry/gradient-path.ts` | `6be7c144798cc96def59651d6a59b23e6f8a47af750503d702e3672577b7aa20` | `64578dc52eb922da619f072f6f780b8594620407c1f04313dc27ca60e498016d` |

Overlay `44e65da1e562d67b943d345270523efa8a1347c1a5eb3d9d6f6e9e742792de95`; candidate function `4f5bdd0a4d86582c75987c4ea2853c130b66ed05e9109790f8c1780683f931c0`; owner test `18098e1e9ec097265976cfaa3744085f3c3c1245a7e3c54b772748d489c175c4`; browser test `1c9fa4e6d674f6babdc1e0d31df5c78ccc75e18a42a31e8117c743ef10770dd5`.

Further review should independently validate the continuous tangent bound and inherited chord policy and run the exact composed package before promotion. Reflected frame testing is at the owner boundary, since mapped occurrence and Type routes remain unsupported. This document does not assert mapped Type support or independent mesh agreement with WebIFC.
