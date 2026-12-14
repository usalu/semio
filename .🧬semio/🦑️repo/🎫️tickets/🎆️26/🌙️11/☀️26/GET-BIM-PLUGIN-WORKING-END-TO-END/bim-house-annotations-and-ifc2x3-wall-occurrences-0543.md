# BIM House Annotations and IFC2X3 Wall Occurrences

2026-12-13 05:43 UTC

## Source progress

- The private paid House IFC4 fixture now advances through all five dimensions, four tags, the authored note and the leader through #3598. The reusable dimension cursor retains typed drawing and text receipts. The joined-face proof uses the existing wall-shape owner for the thickness dimension and leader. The shape writer handles both two-point lines and three-point arrows and checks the authored order across every annotation family.
- The IFC2X3 wall occurrence owner sequences authored functions, rooted type, optional wall-common set, material lookup and layers. Its staged synthetic fixture now completes all three synthetic occurrences through #61, including the extra properties and four layer references of the final type. Independent checks cover all six authored House types, materials and thicknesses. The paid IFC2X3 fixture still needs to exercise those six actual types.
- Dot marks that require an IFC circle remain outside the mounted writer. The next contiguous House IFC4 rows are the structural placement and analysis model at #3599–3600. Later structural, relationship and property rows, writer completion and the production mount remain.

## Verified evidence

- IfcOpenShell checked both South dimensions and note against the hash-pinned authored snapshot in both retained exports. Run `20261213T053327651Z-23252-7f40ek:`.
- Separate IfcOpenShell checks confirmed all four tag labels and extents, the note and leader offset, mark and text in both retained exports. The leader check uses the preserved tip as the input and therefore leaves independent validation of its joined-face pick open. The staged writer derives that pick from the retained wall shape. Run `20261213T054259045Z-25467-1s7mum:`. The Arrow oracle verified both three-point curves in both captures and rejected a changed wing. Run `20261213T054105523Z-24907-tquzq0`.
- The six-wall IfcOpenShell oracle checked both IFC4 exports and rejected a modified layer thickness. This is warm-export evidence. The IFC2X3 House frontier through #214 is a source-derived expectation. See [the wall occurrence oracle](bim-house-wall-occurrence-oracle-0537.md).
- Verified Rust syntax, object hashes and predecessor links for 29 manifests and 76 changed paths out of 375 composed paths. Run `20261213T054307363Z-25519-sz8sop`. No Rust typecheck or funded fixture execution occurred.

## Fleet, runtime and convergence

- The local capacity and lease queries still fail on the missing `hostAvailableOrFreeBytesV1` export. The fleet scheduler answered HTTP 401 earlier in the checkpoint and the final status observation still failed. The live audit saw no browser or compiler handle, about 2.9 GiB available disk and 33% macOS memory headroom with roughly 7.8 GiB compressed. Used parallel source implementation, review and bounded evidence checks.
- The capture holder was live at 05:43 UTC under PID 10188 with roughly 36 MiB RSS. Its current reservation runs until roughly 06:34 UTC. The pinned stage still differs from live source at the hub Cargo lock and two OS inference paths. Changes stayed in private ticket custody and need reconciliation against an authority-owned current base before promotion.
- Fresh production IFC artifacts, hosted and WASM House/Office/Demo acceptance, same-run IFC GUID to BCF selection, installed Stdio and WGPU all remain open. No reliable finish date can be assigned while exact-source compilation and runtime admission are unavailable. [Memory incident and development-speed findings](bim-all-house-spaces-zones-and-wall-0453.md)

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
18. `house-grid-axis-bounded-point-receipt-delta` at `7965e1f79d8744435495619af2f9e4fe9ab63f417cc1fa89473b42bd55077ef5`
19. `house-grid-axis-pin-point-receipt-delta` at `f27596d0fc35781bb8ffc408a7ba573807e5bfa585822c0f9a98ed512cca3dac`
20. `house-grid-product-and-repeatable-ifc2x3-walls-delta` at `b51f9017cbb58252adc7e18728e570db591e6d2c924a5ec4e605472c2ddcb03c`
21. `house-first-dimension-polylines-and-product-donor-delta` at `2a6c8e25e1f8bf00e0f86d5be992d17b2d5543875cf18ef21b1a6231b35ee4e4`
22. `house-first-dimension-text-and-annotation-delta` at `2696a7f2287fb2a847cb2225d1525a4e44e73ff7951f9ae3afc3026add96019d`
23. `house-ifc2x3-scoped-wall-roots-and-common-properties-delta` at `d783d46cf43797677709f5fd6157574a5b958c5f3cbd76b145dec02d27b9de62`
24. `house-repeatable-dimension-occurrence-and-south-fixture-delta` at `58c05f4792c4e9997c075f9307484296c300c2c981ef99cb0d058914a6ef893b`
25. `house-source-ordered-annotation-product-delta` at `a6789f1b26459dc1755c19530b6924fb461371fb7a353b4e1f756a3ceaf6bd4c`
26. `house-source-bound-tag-note-occurrence-delta` at `e3bcd0349339762eeeb0e3be35be31b2899cd7d220dc2ff1e6aa5224369e4dc6`
27. `house-five-dimensions-four-tags-and-note-fixture-delta` at `0db6b4f94c5bd7d33a25b2551110390c5f626c4d4b56c3bdc2e3066b89540e3e`
28. `house-leader-and-complete-annotation-fixture-delta` at `cb754ce2751cf00f1df6bd645ceb94727e8cc5630ead01ea21895ec372282fa3`
29. `house-repeatable-ifc2x3-wall-occurrence-fixture-delta` at `9e517a66fc2ca62641b9e2a5082f7db0ba9caaaaf2b1fb1eff679956244678c2`
