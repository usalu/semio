# BIM House Grid, First Dimension and IFC2X3 Wall Scope

2026-12-13 05:26 UTC

## Source progress

- The private House IFC4 fixture now advances from all six axes through the building-relative placement at #3399 and aggregate IFCGRID at #3400. The grid retains the validated axis IDs before grouping, and builds the source-key text in warm vertical-then-horizontal order. Source staging also mirrors the warm one-direction fallback by writing a distinct axis that shares the curve and keeping the duplicate out of the authored key list. The original placement cursor currently supports building ordinal zero.
- The first House dimension now has a complete staged path through seven open polylines, the two axis-spacing labels, a shape representation and definition, storey-relative placement and rooted IFCANNOTATION at #3434. The typed graph path reuses the 2D text direction for the second span. The paid linework currently supports ticks. The remaining annotation variants and the joined wall-face input for the thickness dimension still require implementation.
- IFC2X3 wall properties and layer sets now have a single source-ordered successor owner. A sealed wall-root scope lets later layer turns validate the same graph without replaying the expensive extra-set proof. The private fixture expects the complete second layered wall through #49 and uses the next synthetic wall to test source-ordered extra scalar rows, rooted Pset_WallCommon, wall-type set references and the first subsequent material layer through #57. The predicted actual IFC2X3 House rows remain source-derived.

## Verification and availability

- IfcOpenShell verified the grid placement and grouped source IDs, the second wall type and the exterior wall's source-authored properties in both retained exports. It independently round-tripped the one-direction fallback with distinct axis IDs referencing the same curve. Run `20261213T052610061Z-21479-plp6hg:`.
- The independent first-dimension oracle matched all seven source-derived lines in both captures and rejected a changed endpoint. The prior IfcOpenShell check covers the same preserved annotation's text and geometry. Runs `20261213T052536117Z-21223-7702mj` and `20261213T050609137Z-16558-hzr3q5`.
- Verified all hashes, predecessor links and Rust syntax across 23 manifests, 64 changed paths and 363 composed paths. The original parent contains 311 paths. Run `20261213T052536117Z-21222-4lj9rk`. The same live differences remain in the hub Cargo lock and two OS inference paths. The local machine is retired as a fleet writer. Staging remained private and publication requires a current authority-owned base.
- The local capacity query still exits on the missing `hostAvailableOrFreeBytesV1` export, and the fleet status route still fails. The fleet scheduler answered HTTP 401 earlier in this checkpoint window. At the live audit the Mac had roughly 2.9 GiB available disk and no browser or compiler job. The read-only audit verified that the two historical capture cuts still have live holders. No staged Rust fixture has typechecked or executed. Production serialization, same-run IFC GUID and BCF evidence, hosted and WASM editor acceptance, installed Stdio and WGPU all remain open. No reliable finish date can be assigned yet.

## Ordered private source manifests

Parent `house-bcf-all-openings-64-roof-space-scoped-product-fixture` at `e0866329719e2f4c36164d505ca2019973c8521d0f9ed0964c11d8f488ec0619`. The consolidated grid and wall manifest supersedes the earlier private individual experiments for those changes.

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
