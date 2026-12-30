# Browser staging owner recovery

Preflight `20261226T214022473Z-12233-xhibbi` identified absent Canvas runtime producer and two development browser command owners. All three exact paths were missing on g1-m17, g1-m21, g1-m22 and retained local snapshots.

The Canvas producer was recovered from the HEAD predecessor’s inline staging behavior: it retains compiler capacity admission, the same managed artifact staging provider, source trees, owner, mode and 60-second phase. Its import succeeds and the existing neutral staging test passes (60 assertions, run `20261226T214307132Z-21032-jxv7u0`). Actual publication was not launched.

The browser-assets and browser-tools dynamic imports and their registry descriptions are newly authored and have no corresponding implementation in HEAD or the checked peers. Their synopsis alone does not establish exact asset custody, engine ownership, engine selection, or publication semantics. They remain unresolved pending their producer’s source; no permissive substitute was created.

The browser-assets route was subsequently implemented against the registered command contract. It requires exactly one build mode, validates it with the owned mode parser, and passes the workspace and original invocation unchanged to the Canvas producer. The neutral routing cases were independently validated against the mode schema with Ajv, and the mocked producer confirmed forwarding and rejection: 5 tests, 15 assertions, run `20261226T215014623Z-40472-adlh87`. Browser-tools remains unresolved.

## Browser-tools ownership audit

Rechecked at 21:50: the exact browser-tools owner remains absent locally and on g1-m17, g1-m21 and g1-m22. The registry documents `dev browser-tools <engine> [<engine>…]` and says it publishes selected engines and fonts; it specifies neither mode nor engine identifier namespace.

The active playground owner’s `ensureRendererEngine` obtains a *variant-dependent* facet from the contribution, resolves managed engine deliveries by products root and mode, checks a receipt plus the declared files, and invokes the selected source owner’s `WasmScript` with the original invocation. Its stage wrapper has a closed `renderer-engine` request containing variant, profile, deferPuzzle and engine, and admits each stage separately. The engine delivery catalog contains four renderer IDs (surface, editor, graph, puzzle), while its larger source package roster includes other delivered and source-bound engines, so the registry word `engine` alone does not determine the accepted set.

The existing `ensureInfiniteFontPublicationV1` produces managed fonts only after verifying native original-caller authority, matching checkout and mode; it conditionally builds the native packer then publishes the font. Playground browser support also handles preview2 vendor and shard worker, so using that wider helper would add unspecified work. The native WASM provider is `buildRepositoryWasmWebV1` and individual package `WasmScript`s supply package-specific build arguments and custody.

No existing API accepts exactly the documented command arguments while selecting the matching facet and satisfying the original mode/capacity contract. Still unspecified are whether the positional IDs mean renderer catalog IDs, source-package identities or variants; whether and how the mode comes from the issued original invocation; whether duplicate IDs and order are meaningful; whether prerequisites, support files and font publication are unconditional; and how this command obtains per-stage admission. A new implementation would have to invent these choices. No browser-tools implementation was written and no build was started.

The authored browser-tools owner was later found on g1-m07 and recovered byte-for-byte, with its schema and neutral test cases. The peer implementation resolves the previously unspecified command contract. Its focused suite passed 3 tests and 18 assertions, run `20261226T215835838Z-67963-uuhlvh`, covering registered selection, font production, cancellation and producer failure. No publication was run.
