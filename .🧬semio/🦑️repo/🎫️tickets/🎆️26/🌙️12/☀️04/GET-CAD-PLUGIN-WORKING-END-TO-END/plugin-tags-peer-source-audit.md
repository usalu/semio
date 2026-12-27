# CAD plugin tag module recovery

The CAD closure’s unresolved import was `framework/modules/manifest/🏷️plugin-tags/🟦️.ts`, imported by the manifest barrel. The live leaf arrived while checking it and now matches the available peer version from `g1-m17` byte for byte: SHA-256 `dd72d4c5eb1d4b99f49ec0e50249509ca7781234bbe3c3432c1405bdd39bfb6f` (876 bytes). It exports `pluginIdsForTag(manifests, tag)`, using exact tag membership, distinct IDs, and Unicode code-point ordering.

The peer’s two associated authored test files were still absent locally. I restored them with exclusive-create writes, so a concurrently landed file would have been preserved:

- `🧪️tests/🟦️.ts`: SHA-256 `cad9a00e9fccd7f4daaa00fdbbf79baf93183054b020783311718e01a00fbdd1`
- `🧪️tests/🔣️.json`: SHA-256 `60e7cff453310abc31e4249566bc20ce0e3281266e3ed1cbf973dfbf52894868`

The tests import the current leaf API. The test compares authored expected vectors with both the TypeScript implementation and an independent SQLite query using binary ordering. Validation passed:

```
repo tools exec --light bun -- test './🧰️framework/🔨️modules/🛂️manifest/🏷️plugin-tags/🧪️tests/🟦️.ts'
1 pass, 0 fail, 6 expectations
```

This confirms the new module and its tests resolve and pass locally. The broader staged CAD renderer closure should be rerun to confirm no other unresolved imports remain.
