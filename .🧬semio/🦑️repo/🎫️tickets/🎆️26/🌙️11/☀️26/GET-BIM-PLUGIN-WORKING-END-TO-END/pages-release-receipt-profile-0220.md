# Production component profile at Pages sealing

The previous seal accepted a candidate component receipt if its BIM plugin ID, raw component SHA and transpile SHA matched, irrespective of receipt schema, package, target or profile. The existing runner compiler check admits any matching path containing `/wasm32-wasip2/`; its test explicitly accepts a `prototype` path (`bim-acceptance-runner.test.mjs:312–316`). Publication verification matches served and local receipt and verifies source freshness, but its shared parser admits both valid profiles. Release publication directory selection is not itself a profile assertion. Normal production builder `🧑‍💻dev/🚚️distribution/🔌️components/🟦️.ts:62–66` does check the profile, but that is an earlier producer gate and does not close the independent seal boundary.

A matching disposable prototype receipt passed the old seal (red run `20261230T021956168Z-16109-yn1bkc`). No claim is made that an actual candidate or real browser execution accepted a prototype. The seal now decodes the canonical shared ComponentReceipt schema, requires the shipped release profile, `wasm32-wasip2`, plugin `bim`, package `semio:bim`, exact requested component digest and exact transpile raw digest. Bad input is refused before writing `.semio-site.json`.

The valid-shape fixture and negatives cover prototype, missing profile, target, plugin, package, schema, component and asset mismatch. The independent Ajv schema oracle confirms a genuine prototype receipt is schema-valid while the release boundary rejects it. Green run `20261230T022042336Z-22578-lbgo5q`: 5 tests and 37 assertions. This validates receipt identity and profile as declared, not independent compiler flags or unforgeable provenance; browser acceptance must separately bind release provenance to actual output. No browser, build or Pages apply.

Current SHA-256:
- `pages-install.ts`: `82172480ab388686155d717a961210c6ea06b90d31776a683abb440c6bcbef9a`
- `pages-receipt.test.ts`: `12812ba65bb538446957f50bcc68669dafc9540fc5e189327589f09ecd4a544b`
