# BIM Progress, House Spaces and Zones, and Fleet Capacity

2026-12-13 04:53 UTC

## Progress and evidence

- The private paid IFC4 House fixture now advances through all 12 authored Spaces, their expected finish relationships, and the three authored zones through IFC row #3370. Its assertions cover room envelope and contour counts, floor and clear heights, product and finish rows, and ordered zone membership. The original source-ordered space inventory now supplies the exact typed relationship IDs. Same-storey rooms borrow the existing arrangement and retire each room selector separately.
- Clear-height staging now covers flat suspended ceilings with curved boundaries and the sloped main-bedroom ceiling. Source-derived checks matched the four new clear heights in both pinned exports. Current source determines the start of a positive contour. The historical g3 export used a cyclically equivalent rotation, so the new fixture uses the current source envelope and count.
- IfcOpenShell checked all three zone memberships and the first wall type’s source-authored LayerFunctions against both historical exports and round-tripped the typed IFC2X3 scalar independently. The final proposed IFC2X3 wall-type source stages that scalar and its Semio_Authoring property set and wall-type roots. The paid synthetic fixture expects rows #37–39. House rows #169–171 are expectations derived from source and preserved IFC4 captures.
- The full ordered chain passed hash, predecessor and Rust syntax checks across a 311-file parent, 12 delta manifests, 43 changed paths and 342 composed paths. The Rust fixtures have yet to typecheck or execute. No fresh package, editor acceptance result or product publication came from this checkpoint.

## What remains and completion timing

Continue the cold IFC4 authoring rows at the area scheme and then the remaining table families. Continue the IFC2X3 type cursor from the first wall and carry both schemas through a complete writer receipt and the production export mount. Verify the exact reconciled source in the funded fixture before running hosted and WASM House downloads, Office, Demo persistence and camera, and same-run IFC GUID to BCF selection. Fresh installed and registered Stdio and native WGPU House Plan, World, Storeys and reopen also remain. Previous acceptance cuts provide regression references.

The next verifiable milestone is a source-matched compile and funded fixture run, followed by browser and native acceptance. There is no reliable completion time while exact-source compilation lacks a confirmed admission route and the remaining production path is open.

## Capacity, memory and convergence

- Used three independent agent lanes for implementation and read-only review alongside coordination, and ran local hash, syntax, IfcOpenShell and capture checks. Kept local work bounded while capacity was under pressure. The 04:40 sample showed about 29 GiB swap in use, negative admission headroom and 3.1 GB free disk. The 04:52 capacity query still exits on the missing `hostAvailableOrFreeBytesV1` module export. The fleet status query returned exit 2, following the earlier scheduler HTTP 401. Admission to a new compile remains unconfirmed. The independently observed browser compiler broker wait had recovered through ordinary nested grant growth.
- The application-memory incident traced to recursive UI generation reentry through Cargo. The cancelled process tree had 388 descendants and approximately 23.5 GiB aggregate RSS on this 16 GiB Mac. A scoped reentry and process-tree containment regression, and a live-capacity sampler repair with six isolated checks passing, are staged privately. Deployment and observation under a representative load remain. Elevated `fseventsd` memory warrants separate measurement. The incident evidence does not establish it as the cause.
- The coordinator retired g1-m15 for stale-base writes. The ticket preserves the private work and verifies the live preimages. Three known differences remain in `hub/Cargo.lock` and the OS inference inferred-field and driver sources. Promotion requires a fresh authority-owned base that retains those edits. The replacement holder for both historical cuts was live at 04:52 under PID 10188 with roughly 38 MiB RSS. Its current reservation runs until roughly 06:34 UTC.

## Long-term development speed

1. Give generators a dedicated acyclic repo target. Let Cargo consume the generated outputs without reentering the orchestration layer. Run a low-cost recursive-entry regression and make cancellation drain the full spawned tree.
2. Require fresh memory, swap and disk samples before heavy admission. Account for nested compiler work within its parent reservation, measure whole-tree growth, and exercise each OS sampler continuously. Bound watcher roots before event subscription and audit watcher event volume and memory after deployment.
3. Make cross-host reuse content-addressed at source, toolchain, target, feature and generated-input identity. Persist small acceptance receipts with run IDs and process ownership. Transfer artifacts once, and verify them on demand from a host with capacity.
4. Give coordinators one view of authenticated worker readiness, source provenance and admission failures. Publish only after comparing staged preimages to an authority-owned current snapshot. Keep historical artifacts visibly distinct from current acceptance receipts.
5. Keep portable export vectors and funded fixture stages independently runnable before the browser and GPU acceptance matrix. Carry a single run identity across exports, selection and reopen evidence.

## Source custody

Parent `house-bcf-all-openings-64-roof-space-scoped-product-fixture` at `e0866329719e2f4c36164d505ca2019973c8521d0f9ed0964c11d8f488ec0619`. Compose the following manifests in this order.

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

Verification runs `20261213T045223745Z-13732-v01wsf` for full source custody, `20261213T044706727Z-12859-22dcak` for the IfcOpenShell vectors, and `20261213T045223753Z-13734-cjnws0`, `20261213T045223745Z-13736-ofg7s3` and `20261213T045223757Z-13735-cfbhun` for House clear-height and contour checks. The privately retained wall-root evidence records the two expected production GUIDs and the IFC2X3 owner-history link.
