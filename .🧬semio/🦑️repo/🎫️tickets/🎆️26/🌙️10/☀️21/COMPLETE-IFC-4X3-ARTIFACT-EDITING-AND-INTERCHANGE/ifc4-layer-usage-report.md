# IFC4 material layer usage: read-only candidate

The candidate exposes a direct, unambiguous IfcMaterialLayerSetUsage on an IFC4 occurrence. It presents the authored layer sequence, each bare material and thickness, direction, sense, offset, optional reference extent, and a proved project SI length unit. It grants no mutation authority. Direct material precedence, ambiguous association refusal, inherited type navigation, cancellation and revision checks remain in the existing occurrence owner. Only 1–256 layers with resolvable bare materials are admitted; unsupported shapes remain unavailable. Missing or ambiguous project units are displayed as unresolved. Numeric display follows the existing binary64 material inspector, not exact source lexemes. The IFC source is not modified.

## Independent retained witnesses

- buildingSMART `official-slab-openings.ifc`, SHA-256 `736a4aad0f03ac6512d486e7d1e5e94e68cfe8b5916c7e9e6d14b0215e26ac62`: #303 → #311 → usage #310 → set #204 → layer #202 → Concrete #200, thickness 200 mm, offset −200 mm. Project unit is #102 millimetre.
- semio `ceilings.ifc`, SHA-256 `bd5fed8a346eb49bbafc82465a6d3c9c05589f1e28e1bbe53e405d210dc58d5a`: #99 → #140 → usage #100 → set #40 → ordered layers #38 Plasterboard 0.0125 m, #39 Mineral wool 0.05 m. The existing renderer does not focus #99; this result claims material inspection only.
- WebIFC 0.0.81 independently resolved both original chains and values using `ifc4-layer-usage-webifc.ts`: receipt `20261230T051422837Z-5631-ekeq5h`. Original exact browser red: `20261230T051543340Z-9781-vibal1`.

## Portable changes and integration

`ifc4-layer-usage-portable.ts` exports `guardedLayerUsageUpdates` and the app-independent `guardedLayerUsageNonAppUpdates`; its SHA-256 is `9660b0c996e23c4c8618347cfd837a61e0e10f428bd6cdf67ce7f1d224a95945`; `ifc4-layer-usage-plan.json` pins all four preimages and postimages (SHA-256 `a2f51297fa53972f32ca1b1e8b548d2be78cf6aec2e7dd2807b5b5674ec8061f`). It changes IFC4 occurrence proof, prototype edition and app, and adds `layer-usage-proof.ts`. `ifc4-layer-usage-ui.ts` exports the pure exact-anchor `layerUsageApp(source)` so independent later app changes can compose. The isolated UI transformer SHA is `a4e73f0efcd6a166db4a7be4b67f18c3c85b522b5c9c3696e9f7be354eee9583`; the new proof source SHA is `3d8f1e4408d94b06eb73ba6cbceb08155ddbd1dc04d06e479f1c0c05dcffe4e2`.

Strict TypeScript: `20261230T052454064Z-37405-uih5p2`, zero diagnostics. Schema-first neutral proof, malformed directions, thickness, layer limits, ambiguous units, stale revision, and in-progress unit-scan cancellation: 2 tests / 37 assertions, `20261230T052514189Z-38405-8p511c`. Actual Chromium original fixtures, English and German, read-only controls, ordering, exact source downloads and a worker mutation refusal: 3 tests / 34 assertions, `20261230T052644699Z-42868-c0uran`. Two independently built nine-file packages authenticated in `20261230T052644923Z-42869-lbdju1`; `🗑️generated/ifc4-layer-usage-auth` inventory SHA `59a2ac6dc705ab0efebe8831ce8f7b711eac87a8c812f1017de54f51f0c83bb9`.

Ticket-only test inputs: `ifc4-layer-usage-cases.schema.json`, `ifc4-layer-usage-cases.json`, `ifc4-layer-usage-owner.test.ts`, and `ifc4-layer-usage-browser.test.ts`. No ordinary source or registered suite was changed.
