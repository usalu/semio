# Retained source 8e0d audit

The authoritative `repo-2.receipt.json` identifies `/Users/ueli/.l/3f08/s/repo-2` as consistent snapshot `sha256:8e0d869229155cf14026152dab052ce54a74c582911315f5332292e40bf330b3`, generation 1152, 212,302 files. No lane or lease was changed.

| File | Retained SHA-256 | Expected |
| --- | --- | --- |
| Local-site held model | `27f7ef0ef5c49aa5719c93cebcb434a9fe17a499c2dec23856374f56e3975cd1` | Match |
| Local-site descriptor | `9d0030212f20a7112c2c17784aba07de258326611bea225a6f5d1bfaf5837d6c` | Match |
| Local-site schema | `0900780a8817458ab6862083b3a3571d4cf06f7bd2df0aaa44ca39fcbccdf2fd` | Match |
| Distribution script | `4fb363255504f21a46a4c1ea241c80b245600a145ba97866df9a5b09f70a4d4b` | **Mismatch**: recorded repair was `2472f7a6358f76b6a2086b45916948eae301ef2bdc73e76f76c8b8d2b138dcff` |
| Browser-site generation | `b6eeab76d59dbdf6ce4d034fc8d31495639c6fee2f398f717ab7560807aeb902` | Match |
| Generation schema | `2114c8009f11e2e09af24dad9376fb7774f137a4f4ab171d7e06c2553d70447b` | Match |
| Rewriting release browser suite | `78e5e8b701699929fab636d9f02e63a6ef7c38d4a394f49515eafd4124d207a9` | Present |
| Canvas runtime installer | `100161ff65126115681cfc97b092f1caa51519ca197a91222e3b15d901900e1a` | Match |

Both live and cut distribution scripts had the same old `4fb36325…` digest at inspection, including the stale `NativePinnedLocalSiteSourceV1` type name; the [earlier guarded correction](release-stale-site-proof-1302.md) used the held module’s `PinnedLocalSiteSourceV1` name and produced `2472…`. This is a source/type regression in the captured cut; the type-only import is erased at runtime, so this check does not predict an execution failure.

The real contribution loader and site validation run from the retained root passed 29 contributions, 17 sites and 40 asset references (`20261228T142900339Z-70388-zuarba`). This is not a successful build or browser acceptance.
