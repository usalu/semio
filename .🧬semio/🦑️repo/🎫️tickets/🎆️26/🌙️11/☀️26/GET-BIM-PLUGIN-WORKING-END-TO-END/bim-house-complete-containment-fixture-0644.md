# House IFC4 containment fixture

Private source cut at 06:44 UTC on December 13, 2026.

- The staged paid House fixture now collects all 115 occurrence receipts and reaches the five `IFCRELCONTAINEDINSPATIALSTRUCTURE` rows #4131–4135 after the structural group, project declaration and 14 aggregates. It first verifies that withholding one occurrence cannot admit the containment writer.
- The receiver partitions authenticated product receipts by host in two bounded passes. It takes the authored storey or building key and graph-issued host ID, preserves occurrence emission order, and checks each published reference against its retained input. It uses the same relationship row machinery for the 60-child ground-storey case. The staged row contract rejects swapped references.
- The fixture captures all 30 walls, 34 filled openings, 26 spatial and sweep products, 12 hosted or freestanding components, the cable tray, the grid and 11 annotations. The lone unfilled opening is excluded. Wall proofs carry the writer and source ordinal stamped at actual product publication. Door and window proofs use issued fill receipts and the graph placement chain. The new host evidence for components reuses the already resolved source storey loan.

## Evidence

- IfcOpenShell independently verified the exact ordered children and 115 unique occurrences across all five relationships in both historical IFC4 exports. Run `20261213T064357772Z-38170-k6kqca`. It also verified all 34 fill-to-storey placement chains in both. Run `20261213T064057554Z-37478-ber2eb`.
- The source verifier accepted 57 ordered deltas, 111 changed paths, and 395 composed paths. Run `20261213T064331487Z-37762-i3acp2`. The current Rust passed syntax checks. No typecheck, fixture execution, or production run has been admitted.
- The canonical private source index is `🗑️generated/bim-canonical-0644.json`. The same three active-replica preimages need review before promotion: the Cargo lockfile and two OS inference files. The shared checkout and daemon were left untouched. The two retained source cuts remain protected by the renewed read-only holder.

## Open gates

The next cohort is 33 type assignments (#4136–4168), then materials (#4169–4226), quantities and properties, and normal production wiring. The first historical type row assigns the four attic walls to `wt-attic-34`. The staged IFC2X3 six-wall fixture also needs an admitted run.

The end-to-end gates remain hosted and WASM House with all six downloads and same-run IFC/BCF, Office, Demo edit/camera/archive reopen, installed registered Stdio, WGPU House navigation and reopen, and the complete paid cold House in its normal production path. The historical captures are independent reference evidence. An exact-source run is still blocked by the local sampler export failure, fleet authentication and worker timeouts, and disk below the local build floor. There is no reliable completion date until an eligible route is established.
