# WGPU receipt and job cancellation types

The receipt constructor uses an explicitly typed schema identifier and checks it against the authored JSON schema; tests parse their session fixture through the real session validator, preserving its literal type. The spawned-job cancellation port now awaits the shard cancellation and returns void as required by the shared drive contract. The shard client still validates every cancellation outcome and propagates errors; the existing shared drive deliberately ignores that outcome during cleanup.

Strict targeted TypeScript verification of the receipt implementation and tests passed. A strict driver check reported no diagnostic in the driver but exited 2 on five unrelated solid-cut dependencies, so it is not a clean dependency-closure check. Three receipt tests (32 assertions, independent AJV schema) and 38 existing driver tests (243 assertions, including cancellation/retirement) passed under Bun. No whole-project typecheck was repeated.

## Files

- [🧾️response-receipt/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🧾️response-receipt/🟦️.ts)
- [🧪️tests/🟦️.test.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🌐️server/🧾️response-receipt/🧪️tests/🟦️.test.ts)
- [🖼️render-and-turn-drivers/🟦️.ts](../../../../../../../🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🖼️render-and-turn-drivers/🟦️.ts)
