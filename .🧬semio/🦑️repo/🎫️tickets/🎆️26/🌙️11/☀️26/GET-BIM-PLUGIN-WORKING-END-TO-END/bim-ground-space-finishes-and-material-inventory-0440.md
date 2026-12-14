# House Ground Space Finishes and IFC2X3 Materials

2026-12-13 04:40 UTC

## Staged changes

- Added the scoped IFC4 Space covering rows in authored floor, wall and ceiling order. The writer finds the source material by indexed key and uses its display name. It retains the original finish keys for later authoring properties. The successor checks the covering relation when finishes exist, so the next placement can follow that relation without skipping the warm graph rows.
- The private House fixture now advances from `sp-b2` through Hall `sp-g1` at #3251 and WC `sp-g2` at #3263, with their covering relations through #3268. The clear-height owner now ignores a same-storey hanging ceiling only after an incremental authored contour bound proves it disjoint from the room seed. A ceiling that may cover the seed still requires a general proof. The two rectangular Hall/WC paths still need funded execution and actual joined wall verification.
- Refactored IFC2X3 common, thermal and authoring groups to share a sealed source-ordinal material proof. Successor material admission derives the next ordinal from the previous authored group and retains a cheap scope receipt thereafter. The mounted fixture source now checks through two complete material families and an exact inventory completion frontier. The generalized Rust path has yet to execute against the House's 13 materials.

## Independent checks

- The captured Hall and WC CoveringRequirements use source-derived material names, three IFC labels each, and the expected property-set and relationship IDs tied to the correct spaces. The curved basement space has no covering set. Both pinned captures passed. `20261213T043604572Z-10417-k5jpih`
- The source-derived rectangle checks matched Hall, WC and upper `sp-u2` in both captures. A separate clear-height check matched three ground and two upper spaces. The later ground room `sp-g3` retains a different contour rotation and is outside the staged rectangular fixture. `20261213T043907160Z-10866-514ysd` and `20261213T043907170Z-10865-m1k8io`
- IfcOpenShell verified the actual House source order and all authored values of 13 materials in both retained IFC4 exports. It independently constructed and round-tripped the 13 corresponding IFC2X3 materials through #168. This gives a portable material inventory expectation. It does not execute the staged Rust. `20261213T043836353Z-10686-8wx65o`

## Source custody and availability

Parent `house-bcf-all-openings-64-roof-space-scoped-product-fixture` at `e0866329719e2f4c36164d505ca2019973c8521d0f9ed0964c11d8f488ec0619`. Apply these deltas in order.

- `house-basement-space-profile-and-ifc2x3-world-delta` at `b7dbc24bbf415a61bd1981af84d5ea11c04039505805ff0f69d02198cbf1412c`
- `house-curved-room-input-and-repeated-space-delta` at `e7ac157355930b7f6ff7ea7526b9c7f9c79cf4ee1da68ee0e998bd63190f847e`
- `house-room-extent-and-ifc2x3-context-delta` at `9bd8d8e887a6d5faa09235eac3092f416340f66e44edff886d1a78722c9918a1`
- `house-curved-room-and-ifc2x3-type-frontier-delta` at `e36c195177d6300978694a65cb34456a8369f8eac4f47647b457daef5392f80f`
- `house-indexed-room-and-ifc2x3-material-groups-delta` at `fcdb343fd519d69b40379c395e27898e03586e4d28b6bf9acd2ae87bddc2465b`
- `house-ifc2x3-first-material-authoring-delta` at `d5551110c0bb86824789ceddb2f8adb147d1b2cc1f2d8560e55d35606a86ef71`
- `house-curved-space-funded-fixture-delta` at `60a6a8d24d9a0cfc202cd4d7c8e1b8075e830909256542520e370c335c117f40`
- `house-ground-hall-wc-finish-frontier-delta` at `93274a9082ffceb742f3e1138f1cafea599db53b6976d202439702f2a7b53863`
- `house-ifc2x3-repeatable-material-families-delta` at `b090e8806190ac3cfa7e24ad1689f887f514c15fd206c45bcf3ad7f6ccf8a46f`

Verification covered 311 parent paths, one additional pinned framework preimage, 36 distinct changed Rust paths and 337 resulting paths. All staged object digests and syntax checks passed. The same three live preimages differ in the hub lockfile and two OS inference files. The local g1-m15 replica remains retired, and no shared product files were changed, services restarted or results published. `20261213T043907173Z-10867-yik2vt`

Both historical source cuts received a new 120-minute shared holder at 04:34:38 UTC. The replacement explicitly confirmed both digest-pinned cuts before the previous ticket-owned holder was signaled to release. The replacement was verified alive at 04:39. Current scheduled expiry is approximately 06:34 UTC. `20261213T043438586Z-10181-guurjr` and `20261213T043918827Z-11016-9t8qy4`

The fleet scheduler returned HTTP 401. The local read-only sampler reported 3.12 GB raw free disk, 29,307 MiB swap, warning pressure, −2,870 MiB memory headroom and no project grant or waiter. No local heavy compile or current runtime acceptance run was admitted. `20261213T043918813Z-11015-bhah1t`

The remaining cold source work includes later Space outlines and zone relationships, IFC2X3 types and spatial bootstrap after the material inventory, remaining IFC families and complete serialization. Hosted and WASM downloads, Office, Demo edit and reopen, same-current-run IFC GUID and BCF selection, installed Stdio, WGPU and the production mount all still require current-runtime acceptance.
