# BIM House Area Schemes, Grid Axes and Wall Layers

2026-12-13 05:07 UTC

The private paid IFC4 House fixture now advances from all three zones through the four area-scheme groups at #3371–3374 and six source-ordered grid axes through #3398. Each axis uses source-derived points and an open polyline. The final building-relative placement and aggregate IFCGRID remain in progress. The original source dimension fixture covers Axis spacing, its 10 m baseline and two spans. IFC annotation rows remain pending. The thickness dimension still requires a joined wall-face receipt.

The private IFC2X3 writer now stages all four layers and the first wall's layer set. Its synthetic fixture expects layers #40–43 and layer set #44. The warm House order predicts #172–176. The next immediate row belongs to the Basement Bearing Wall and material associations are deferred.

IfcOpenShell independently checked all four area groups and metadata, the first dimension's baseline, extensions, ticks and labels, and the wall's four layers against both retained exports. It round-tripped the IFC2X3 layer schema and repeated material reference. A separate six-axis check passed against both captures. Runs `20261213T045631730Z-14910-te8yuw`, `20261213T050609137Z-16558-hzr3q5` and `20261213T050647452Z-16761-fpo99o`.

The full chain passed source hash, predecessor and Rust syntax checks for 17 manifests and 52 changed paths. The combined source spans 351 paths. Run `20261213T050647467Z-16763-iazwg9`. The hub Cargo lock and two OS inference paths retain the three known live differences. Local work stayed in private ticket custody. Coordinated promotion requires a current authority-owned base.

The 64-work-unit compatibility audit found no definite static issue for the House geometry. The generic grid point receipt check can stall on unusually long decimal coefficients under the same limit and needs a paged verification path. The current Rust fixtures have yet to typecheck and run.

Fleet admission observation failed. Live local capacity still fails on the missing `hostAvailableOrFreeBytesV1` export, the reported compiler process was absent, and the Mac had roughly 2.9 GiB available disk. Used parallel source implementation, audits and bounded verification. PID 10188 still held both historical cuts at 05:07 UTC, with about 37 MiB RSS, until roughly 06:34 UTC. A source-matched compile, production writer completion, hosted and WASM acceptance, installed Stdio and WGPU acceptance still require fresh evidence. Completion timing is unresolved. See the [memory findings and speed priorities](bim-all-house-spaces-zones-and-wall-0453.md).

## Ordered private source manifests

Parent `house-bcf-all-openings-64-roof-space-scoped-product-fixture` at `e0866329719e2f4c36164d505ca2019973c8521d0f9ed0964c11d8f488ec0619`.

1. `house-basement-space-profile-and-ifc2x3-world-delta` at `b7dbc24bbf415a61bd1981af84d5ea11c04039505805ff0f69d02198cbf1412c`
2. `house-curved-room-input-and-repeated-space-delta` at `e7ac157355930b7f6ff7ea7526b9c7f9c79cf4ee1da68ee0e998bd63190f847e`
3. `house-room-extent-and-ifc2x3-context-delta` at `9bd8d8e887a6d5faa09235eac3092f416340f66e44edff886d1a78722c9918a1`
4. `house-curved-room-and-ifc2x3-type-frontier-delta` at `e36c195177d6300978694a65cb34456a8369f8eac4f47647b457daef5392f80f`
5. `house-indexed-room-and-ifc2x3-material-groups-delta` at `fcdb343fd519d69b40379c395e27898e03586e4d28b6bf9acd2ae87bddc2465b`
6. `house-ifc2x3-first-material-authoring-delta` at `d5551110c0bb86824789ceddb2f8adb147d1b2cc1f2d8560e55d35606a86ef71`
7. `house-curved-space-funded-fixture-delta` at `60a6a8d24d9a0cfc202cd4d7c8e1b8075e830909256542520e370c335c117f40`
8. `house-ground-hall-wc-finish-frontier-delta` at `93274a9082ffceb742f3e1138f1cafea599db53b6976d202439702f2a7b53863`
9. `house-ifc2x3-repeatable-material-families-delta` at `b090e8806190ac3cfa7e24ad1689f887f514c15fd206c45bcf3ad7f6ccf8a46f`
10. `house-space-inventory-zone-and-ifc2x3-wall-frontier-delta` at `1c6b9bdb6cc5148b5876fc644fb937ddc0781b2dd269303103d790d4dd5a80d3`
11. `house-all-spaces-and-zones-cold-fixture-delta` at `eb5d20d6b52800e6b82d80949cd9f18b3b2eb10298d26b99612f2dd63bc90945`
12. `house-ifc2x3-first-wall-type-receipt-delta` at `84b899697b13ddabf1768737d36238acd9935424d272dcae1e5be55870c71cb6`
13. `house-area-scheme-groups-and-frontier-delta` at `04831c057b2743fa13f4d5b075e2ab4080ae07eeb57d007131d0d42c82b55b02`
14. `house-ifc2x3-first-wall-layer-lookup-delta` at `e202d38b47e5de9a90784373fb7d3d3b54f5117c05a48d913c8cf9dac380bd26`
15. `house-authored-dimension-anchor-geometry-delta` at `870d123b251e556965a30908ce5e14b91c6698abdb3ff004172710c8dc0f3c43`
16. `house-ifc2x3-first-wall-layer-set-delta` at `e3845ba2fd5347344f5f205ef220eb4e2f6f95343a82a2b8368e15e0cae0e93d`
17. `house-source-ordered-grid-axes-delta` at `a622dadb1976c81d2845d3e598792808ee2044924cce8ae1188c7f7506188b31`

## 05:09 UTC grid receipt follow-up

Replaced the all-at-once point decimal check with bytewise comparison and pinned the same point ID throughout each receipt. This addresses the static audit's 64-work-unit issue for long coefficients. The current fixture still uses the House coordinates, and no Rust fixture executed. Full verification now covers 19 ordered manifests and the same 52 changed paths. Run `20261213T050932340Z-17377-8e8b81:`.

18. `house-grid-axis-bounded-point-receipt-delta` at `7965e1f79d8744435495619af2f9e4fe9ab63f417cc1fa89473b42bd55077ef5`
19. `house-grid-axis-pin-point-receipt-delta` at `f27596d0fc35781bb8ffc408a7ba573807e5bfa585822c0f9a98ed512cca3dac`
