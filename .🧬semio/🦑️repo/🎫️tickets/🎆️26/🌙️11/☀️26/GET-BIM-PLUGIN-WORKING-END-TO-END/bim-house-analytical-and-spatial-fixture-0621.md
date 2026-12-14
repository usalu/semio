# House analytical inventory and deferred relationships

Private source cut as of 06:25 UTC on December 13, 2026.

- The staged IFC4 House fixture now advances from the world-relative structural analysis model through all 36 authored analytical members: one beam, one column, four slabs and 30 walls. Three curved walls use 130 vertices each. The four roof-attached analytical walls use source-scoped elevation grids. The straight and curved storey-top walls use paid storey and building receipts. The column and slab paths also use typed level and placement receipts.
- The staged fixture checks the structural group assignment, project-to-library declaration, project/site/building assembly, and each storey's ordered space list through row #4123. The two roof layer relationships and five stair, railing and ramp assemblies now continue through #4130. The fixture retains all eight roof layer product receipts and retires geometry owners after use.
- Structural point publication now reuses the writer's paged exact-decimal index. The earlier linear scan could exhaust the fixture's turn allowance for a single curved wall with 130 points. The existing scan remains available for unsupported decimal keys. A separate static audit found five allocations charging release bytes. The staged fixes charge those allocations against retained capacity.
- IFC2X3's source-bound fixture still covers all six authored House wall types. The complete paid export, normal production mount, and current-run hosted, WASM, WGPU, and installed Stdio gates remain open.

## Verification

- IfcOpenShell verified the authored geometry against the preserved House exports. The all-wall oracle checked every point and both elevation extents for all 30 walls, including the three 130-point arcs and the four roof attachments. Run `20261213T060819602Z-31267-0ouchw`.
- The roof and circulation oracles independently checked the typed assembly children. Runs `20261213T062204319Z-34040-uwgu34` and `20261213T062434649Z-34635-ubhufl`.
- The structural relationships oracle checked the exact 36-member group, project library declaration, and all 14 aggregation rows against both historical captures. Run `20261213T060039056Z-29548-wgcmc1`. The specific storey-space oracle also compared counts 1, 2, 5 and 4 in both. Run `20261213T061326144Z-32135-8enxxt`.
- The current Rust passed syntax and source-integrity checks across 49 ordered deltas, 98 changed paths, and 392 composed paths. Run `20261213T062546808Z-34763-jkt07q`. The old IFC exports do not execute the new Rust or certify a production mount. The staged path has yet to compile, typecheck or execute. The upstream storey-level planner still has whole-key comparisons outside the typed analytical consumers.

## Build and custody

- The 06:25 capacity recheck and cache-GC preview failed on missing export `hostAvailableOrFreeBytesV1`. Fleet admission returned HTTP 401 and the worker status readers timed out. The host had about 3.8 GB free against a 14.5 GB admission floor. The cache-GC attempt used dry-run and did not reclaim anything.
- Two historical managed source cuts were renewed before the old lease expired. New PID 32445 confirmed both cuts in run `20261213T061720057Z-32438-39axik` and the previous holder was then retired. The shared daemon and shared product files were left untouched. The coordinated replica had three known drift paths in the prior verification: the Cargo lockfile and two OS inference files. The content-addressed overlay retains exact preimages for review on an eligible worker. The ordered source index is `🗑️generated/bim-canonical-0625.json`.
- The previously staged macOS recursion guard and capacity sampler repair remain private. The application-memory incident is contained, but fleet-wide prevention requires a deployed guard and verified admission.

The next IFC cohort is spatial containment (#4131–4135), followed by typing, materials, quantities and properties, the normal product entry point and the exact-run acceptance matrix. The historical captures contain 115 containment entries across four storeys and the building, including 60 ground-storey entries and 11 annotations. No completion date is supported by current admission evidence.
