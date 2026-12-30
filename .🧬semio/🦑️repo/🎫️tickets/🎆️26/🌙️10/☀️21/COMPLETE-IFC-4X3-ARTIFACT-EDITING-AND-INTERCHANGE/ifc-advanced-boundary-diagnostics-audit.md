# Advanced B-rep boundary observations

The original IFC4.3 `basin-advanced-brep.ifc` has no native preview body: occurrence #213 reaches advanced B-rep #612 and closed shell #611. Its four edge curves #510, #523, #527 and #540 explicitly declare `SelfIntersect=.T.`; #523 and #540 have 2D control points while their edge vertices are 3D. This says what the file declares and does not establish an actual intersection, invalid geometry, or a valid 2D-to-3D lift. An existing independent WebIFC 0.0.81 traversal confirms the source chain and fields (`ifc-advanced-boundary-basin-webifc.ts`, run `20261230T050910059Z-90434-f1e482`). Source SHA-256 is `e947de66cadaefe167e77da75eaaeca864cfcc47f7d1ed197b760b466ae081a9`.

The ticket-only `ifc-advanced-boundary-overlay.ts` adds two localized warnings for those observed facts while retaining the existing unsupported-item warning and zero body. It does not publish geometry or assert geometric validity. It traverses only the current owner graph, with a shared 4096-node work allowance, cooperative progress and cancellation. Malformed or budget-exhausted traversal emits no new facts; existing refusal remains. Its helper is structurally edition-neutral but has only an actual IFC4.3 integration; no authentic IFC4 AdvancedBrep fixture or IFC4 owner adapter was established. The helper is an observer, not independent source authority, and must be invoked over the stable admitted graph.

Evidence:

- Language-neutral JSON vectors and tests: `ifc-advanced-boundary-diagnostic-cases.json`, `.schema.json`, `ifc-advanced-boundary-diagnostics.test.ts`; independent basin source test `ifc-advanced-boundary-basin.test.ts`. Four tests, 38 assertions passed `20261230T051014522Z-93515-apdl1k`.
- Actual owner basin and live traversal cancellation: `ifc-advanced-boundary-integration.test.ts`, two tests, seven assertions passed `20261230T051328565Z-3049-z0qh8b`.
- Exact virtual source strict type check `20261230T051352211Z-4211-zslh4e`; Chromium English/German disclosure and byte-identical download `20261230T051506330Z-7881-g9k0pv`.
- The 43 retained official IFC4.3 fixture files at most 100 KB were separately parsed and processed before and after the overlay. Native output geometry and every pre-existing diagnostic compared byte-for-byte equal after removing only the two new codes (`ifc-advanced-boundary-corpus.ts`, compare `20261230T051506325Z-7880-1mn3zr`). This is bounded corpus evidence, not an all-model proof.

The overlay's absolute production paths are relative to the standard's `✳️any` root:

| Path | Before SHA-256 | Candidate SHA-256 |
| --- | --- | --- |
| `🚪️io/geometry.ts` | `82983eff4b846f3426f95b00ec1fa66dd0123486a94034dad366f77bf1617340` | `e48b611caac16c7d75939b35837afcefbb228dbf10836943b81fe5236e10a622` |
| `🧪️prototype/app.ts` | `6a74869abddfb8fa0a7058eb90403a88fc77788d9b57161a3a0c6d1d1eb9d8b6` | `67ecb327a33e4b3eea31f9cc83e0e5ac3447a17c12ec074659b9f5cf3093e6b7` |
| `🚪️io/geometry/advanced-boundary.ts` | absent | `3f43e0ea084530167d3ce5867f17c751d96a8ac068d16a95c6ca7a6547ef2712` |

`advancedBoundaryUpdates()` enforces these preimages; `advancedBoundaryApp(source)` provides exact, unique UI anchor transformations for composition over a separately authenticated newer app. Re-run strict, packaged browser and independent oracle against the actual combined source and package before release. Ordinary source was not modified by this work.

The independently composable geometry map is advancedBoundaryGeometryUpdates(), with checked original geometry, checked helper absence, and checked payload and postimage. Portable plan SHA-256 37c75d3878c308cdac158312a0317f15116b1ded708451610514571daa07251c records the original app baseline, which requires a guarded composed pre/post pair for R317. Overlay SHA-256 02c9be09ad9e99e7f76dbf032ac288edcabd122a378cec4f20fca4bac54e9d54. Owner and cancellation rerun after API separation: 20261230T051636719Z-12531-kbb5cd.
