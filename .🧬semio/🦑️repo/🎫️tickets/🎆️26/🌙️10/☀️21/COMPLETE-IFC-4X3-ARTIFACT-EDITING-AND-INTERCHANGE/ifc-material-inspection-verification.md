# Material inspection verification

The source-vector test reads the official IFC4X3 wall and column fixtures and checks direct and inherited association IDs, the shared set identities, ordered layer and profile membership, null air, project millimetres and cardinal point. It also checks cancellation. The authored `material-constituents.ifc` fixture covers a type-only constituent set, two members, an optional fraction, a missing reference and duplicate associations.

WebIFC 0.0.81 independently parsed the official wall and column and the authored constituent fixture using `ifc-material-webifc.cjs`. Its relationship IDs, member order, dimensions, null material, profile references, cardinal point and constituent fractions matched the language-neutral vectors. The script expects the pinned package in the ticket's generated `web-ifc-proof` directory.

`repo tools exec --light bun -- test` passed both material suites: six tests covering source inspection, malformed input, cancellation, existing and new material assignment, reversible diffs and rejection of assigned targets. Focused `repo test-file` and typecheck requests queued due to capacity; a separate strict TypeScript check by the coordinating worker passed.

WebIFC 0.0.81 also parsed both browser-authored IFC exports. It verified occurrence #16, named material #17, and native association #18 in the first; in the second it verified one shared material #21 associated separately with walls #16 and #20. New material authoring changes only metadata and preserves the preview style. The independent oracle passed as `20261228T013016787Z-57832-x498qz`; the browser authoring scenarios passed as `20261228T012946845Z-56896-fhm7v9`.

The focused source suites passed as `20261228T013004574Z-57460-agdj0q` (six tests, 34 assertions). The SHA-256 hashes of the verified core sources are `1709f76c8c11c8cb32ee32b8a5aadefcc81e0dde2ab14b451ea900837bb84a10` for `material-inspector.ts` and `f5feffdba3e94056d98a2c3e96d2ca68d4f9ccdcbd5aec488b15abcad78d9656` for `material-authoring.ts`.
