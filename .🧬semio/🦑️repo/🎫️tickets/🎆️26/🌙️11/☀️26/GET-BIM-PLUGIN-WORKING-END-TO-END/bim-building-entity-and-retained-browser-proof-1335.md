# BIM building entity and retained browser proof

## Private IFC integration

Rebased the three verified building-entity files from `zdv-building-entity` (manifest `b1531ae5938ead8e887503869cc6ab6cc0638fee443d53937d412ed910648c60`) onto the previously integrated `zgk-house-bcf-building-placement-and-slab-containment-inputs`. The guarded merge checked preimages and combined disjoint hunks in the IFC root, writer and snapshot without touching the live sources. The resulting `zgl-house-bcf-building-entity-and-slab-inputs` inventory is `0646f3739d37a13c7408d8e06ce88dd8bd32aefbed1840fc37bc3b9888d2e7ba`. Its 104 paths passed guarded inspection, and the parser audited 91 Rust files with zero unconditional inherent-method collisions. Runs `20261212T133508974Z-59279-gxc6hx`, `20261212T133535899Z-59655-kcl7ob` and `20261212T133535885Z-59656-rzx331`.

The staged writer computes the first source-ordered matching storey's datum under the original source loan. It reproduces warm stacking and floating-point operation order, then funds the building's IFCBUILDING row after its placement. Four portable vectors and 5,000 independently ordered model comparisons passed. Historical House row #479 confirms the expected GUID. The Rust regression and release compilation remain unexecuted. [Datum evidence and pins](ifc-house-material-prefix-090.md)

The slab material candidate remains fenced. The earlier carrier and geometry owners allocate distinct IFC graphs, so an ID produced by one cannot identify a row owned by the other. The private shell candidate `ifc-original-carrier-staged-test` retains the source loan and full original writer, but has no geometry connection and the generic retirement derive requires a trait the carrier does not implement. It was kept out of the integrated cut pending a lawful close path and a real geometry caller.

## Retained browser package evidence

Both the workspace cache and the retained browser cut contain a BIM manifest and component, source and transpile receipts. A bounded streaming audit passed the project’s `verifyPublishedCoresV1` for all three core WASM files per package and checked the raw component receipt, source digest and transpile receipt links. The workspace component source digest is `f603a55b3580a0e42c0fc58d98d31ff0c60c3003d6f4840e8e553d7108af53de` and the retained component source digest is `b2d04212cdab606886508e1270001d420276e17e4a605a1aac8ee8cf72590b8e`. Both source inventories list pre-overlay IFC root and writer hashes. The raw transpile inventory's only byte difference against each published package was the JS glue, which the assembly code rewrites to bind the vendor imports before probing or publishing. The official receipt check covers core WASM. Run `20261212T133419033Z-58469-j342kn`. Local playground port 6307 refused the connection.

## Host and remaining acceptance

The g1-m15 retirement marker and supervised native/browser retention were still in place. Local free disk fell to 398 MB and rebounded to 4.57 GB, below the 14.50 GB admission floor. The live capacity command still failed to import `hostAvailableOrFreeBytesV1`. I used bounded metadata, file streams and the three-path private rebase. No daemon restart, deployment, unrestricted build or cache deletion was attempted.

Outstanding evidence includes a fresh hosted House and all downloads, Office, edited Demo persistence and camera, freshly paired BCF GUID selection against the actual exported IFC, registered Stdio execution, native WGPU House Plan/World/Storeys and shortcut/reopen checks, and the fully funded cold House. A same-writer geometry and material path and fresh build under healthy admission are prerequisites. Current fleet and disk evidence cannot support a reliable finish ETA.
