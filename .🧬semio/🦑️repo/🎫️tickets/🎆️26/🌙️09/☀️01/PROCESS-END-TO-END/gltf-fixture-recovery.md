# glTF Pages fixture recovery

The missing `🧪️tests/🧫️fixtures/gltf-pages.json` was restored exclusively from g1-m14, g1-m17 and g1-m20, whose 1,102 bytes share SHA-256 `75326ff54f2d586a72fb10ec5419cfcc64db708cf228f09901bcb0c2a1aaa505`. The live importing `gltf-pages.test.ts` matches all three peers (SHA-256 `cf133e5dfcb039f40e65e5a06490a791176b2643a1c067759cd16bad75411386`). No existing file was overwritten.

Focused run 20261228T050433366Z-73475-e8ghvf via `repo tools exec --light bun -- test` loaded the fixture and ran five tests: the canonical mesh descriptor test passed; four failed because the current site definitions lack `gltf` and the current stdio-gltf contribution lacks its `site` field. The latter is a separate cross-owner integration gap; no glTF configuration was changed. No Release build was started.

The three peers agree on a glTF site entry and a contribution `site` pointer, but current site schema has `additionalProperties: false` and does not define the peer entry's `requiredApps`; current `verifyStaticSiteInputs` also does not accept the required-apps fourth argument used by the peer test. The pointed `stdio-gltf/🌐️site/🔣️.json` is absent locally. These are multiple missing contract owners, so restoring only two declaration rows would produce a schema-invalid and incomplete site. No declarations were changed.
