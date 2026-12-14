# BIM paired acceptance, project, site placement, and slab representation

Private BIM candidate `zge-house-bcf-site-placement-and-slab-representation` has 104 paths and inventory SHA-256 `a01db11c3f05b2f47eaebf251063a877415f005fdda85cc049ddd1c9a875b6f8`. Exact stage composition `20261212T131338530Z-38979-50yu23`, manifest guard `20261212T131420662Z-39603-n3jc6n`, and Rust AST audit `20261212T131420662Z-39604-8zbcm8` passed across 91 Rust files. The staged Rust is uncompiled and no shared product module was changed.

- The candidate now stages all five ordered door type receipts through #465, the source-bound IFC project with actual units and context at #466, and the first site local placement from the issued origin axis at #467. Independent IfcOpenShell 0.8.4.post1 checked both pinned historical captures against the authored source, including all 50 door rows, left/right/double swing, and project references #4/#12 as `20261212T130742469Z-34531-gsfqcf`. The site footprint and representation remain open.
- The holed slab source continuation now progresses from the extrusion receipt to the warm Body/SweptSolid shape and product definition receipts. The staged writer regression checks consecutive row order, denial, replay, and controlled retirement. It uses a manufactured internal extrusion receipt and has yet to run. The same-source upper fixture, actual slab product, link publication and successful final owner retirement remain open.

## Paired House acceptance gate

The existing ticket reader had regressed to title-only BCF checks and no paired IFC argument, even though its callers and regression expected both. `bim-house-exports-oracle.py` now verifies the authored House topic and comments, exact viewpoint reference, selection and isolation, camera vectors and six clipping planes. Its paired IFC mode resolves the GUIDs through IfcOpenShell and checks the authored stair and wall identities. Generic BCF/PDF validation remains available.

`bim-acceptance-runner.mjs` now invokes the exact-byte pair checker whenever the same acceptance run archives both current House files. The checker receives the authored House snapshot from the same verified source root and records SHA-256 for both exported files. The runner passes only the files tracked from that run, so a separate isolated BCF run or stale retained IFC cannot satisfy the pair.

- All 19 runner groups, including pairing, passed with the exact recovery overlay in `20261212T131420646Z-39605-ood28d`.
- The historical baseline and six malformed content controls passed the intended accept/refuse expectations. The historical GUID mismatch and wrong IFC stair-flight type were refused, and the deliberately linked positive control was accepted by `20261212T131238434Z-38011-c62h8t`. A direct CLI run with the held browser cut's authored snapshot independently passed the positive control and produced both artifact hashes in `20261212T131420646Z-39606-b8k3up`.
- The original generic Frame BCF and committed PDF checks, plus corrupt-input controls, passed `20261212T131337742Z-38930-373uui`. Neither the positive control nor the historical capture is a freshly generated pair.

## Current runtime

Source-cut lease session 22282 remained live. The origin remained coordinator-retired and the fleet reported zero ready workers. Free space was 2,910,244,864 bytes at the start of this work, below the recorded 14,495,514,624-byte build floor. The memory warden returned to hold after a brief normal-pressure sample and reported 3,757 MiB available and 29,521 MiB swap in use at 13:14. No heavy build or product publication ran.

Full current acceptance is still open for hosted/WASM House and all six downloads, Office, edited Demo/camera/archive, freshly generated same-cut BCF-to-actual-IFC GUID selection, registered Stdio execution, native WGPU House Plan/World/Storeys/Cmd+Shift+W and reopen 3D, and an actual cold source-funded full House export. There is no reliable completion time before an admitted compile and the remaining cold integration.
