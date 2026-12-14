# BIM progress and development speed

Status at 05:58 UTC, December 13, 2026.

## Completed and checked

- The private House IFC4 source fixture spans the openings, spaces, zones, area schemes, grid, five dimensions, four tags, and the note and leader. The added structural portion reaches the world-relative placement and analysis model, then the first analytical beam, column, and slab. The fixture asserts IFC rows 3599 through 3620 for that portion. The incremental structural writer can represent both curve and surface members and stage the group assignment once it receives the complete member inventory.
- The private IFC2X3 fixture now drives all six actual House wall type rows from the House snapshot. It validates source order, key, material layer sets, and the extra data on the one wall type that has it.
- IfcOpenShell independently checked the structural model, exact order of 36 members, first beam, first column, and first slab against the retained House exports and the authored source. Those exports are historical captures. The new Rust has passed syntax parsing and the composed sources were checked by hash and base ancestry. The new fixtures have yet to run.
- I caught a budget-handling issue during integration. The column and slab sources now yield when their scoped storey-level receipts are pending. A depleted turn no longer surfaces as a missing level in either of those source paths. The scope-bound level lookup itself still needs explicit work accounting for arbitrary identifiers. The generalized source should reuse a paid typed level and placement receipt.

The integrity check verified 35 ordered deltas, 85 changed paths, and 384 composed paths in run `20261213T055754952Z-28651-r77ggb`. The source index is `🗑️generated/bim-canonical-0558.json`. All BIM changes in this update are private and content-addressed. The comparison with the live replica identified the Cargo lockfile and two OS inference files as changed upstream. A promotion must check these preimages against the coordinator’s active replica. This worker was retired for stale-base writes during the rollout, so I kept the shared checkout and daemon untouched. The retained local source cut and prior IFC captures remain available.

## Remaining work and timing

| Gate | State at this update |
| --- | --- |
| Complete paid House export and production mount | 3 of 36 analytical members are staged in the source fixture. The remaining members, the full group row, and downstream relationships still need to pass together in the normal production path. |
| IFC2X3 House | Six wall types are staged for a source-bound fixture. Compile and execution are pending. |
| Complete runtime acceptance | The hosted and WASM House runs must verify all six downloads and same-run IFC GUID/BCF selection. The Office, Demo edit/camera/archive reopen, installed Stdio, and WGPU House Plan/World/Storeys/reopen gates need current-run evidence as well. |
| Schedule | The next code milestone is all six analytical beam, column, and slab members followed by the straight wall source. Agents found that the next three slab surfaces each use six authored vertices; the first wall follows them. The next verification milestone is an admitted, isolated Rust build of the exact source cut. There is no reliable end-to-end date while both verified build routes are down and the complete production path is open. |

## Blockers and resource use

- At 05:57 UTC, the scheduler still returned HTTP 401 and the worker status readers timed out. Local capacity and scheduler commands failed because the collector references `hostAvailableOrFreeBytesV1`, which the sampler does not export. The exact source cut has no admitted build or running compiler.
- The audit reported 3.82 GB free against a 14.50 GB admission floor. The cache reserve was reported separately. macOS reported 49% system memory free. That reading alone cannot authorize a build. A compatible authenticated worker can bypass the local disk constraint. An admitted local run needs the sampler contract repaired and enough verified free disk.
- Three agents worked in parallel with coordination. Two handled source proofs and the six-wall fixture, and one independently assessed the operations and remaining evidence. Native repo tools kept source composition, parsing and the external fixture checks moving. The host was kept free of heavy compiler and browser jobs because admission was unavailable.
- The macOS application-memory incident was traced to UI generation reentering itself through Cargo. The process tree had 388 descendants and about 23.5 GiB combined RSS on a 16 GiB Mac. The recursive tree was stopped. A reentry regression and sampler repair are privately staged. The sampler passed six isolated checks. Fleet or local deployment of these fixes has yet to be verified, so prevention remains open.

## Durable improvements

1. **Make the build graph acyclic.** Give UI generation one declared entry point and explicit upstream artifacts. Detect generator reentry before a subprocess starts and test that the failure names the repeated node. Eliminate the Cargo-to-generator-to-Cargo cycle.
2. **Admit and account for complete process trees.** Make the scheduler reserve CPU, memory, scratch space, and cache separately per job and per host. Use a single versioned capacity sampler contract across coordinator and workers. Test stale or missing telemetry, then refuse heavy launches when the reservation cannot be verified. Apply platform-native job limits where available and a macOS pressure watchdog that can cancel the job tree cleanly before it disrupts interactive applications.
3. **Run acceptance against immutable input manifests.** Send the exact source, fixture, lockfile, toolchain, and relevant environment hashes to an eligible worker. Keep the IFC, BCF, archive, downloads, logs, and scene results under one run ID. Refuse promotion if a shared-file preimage changed. A distributed checkout can still be live while build inputs remain stable.
4. **Separate fast correctness checks from complete acceptance.** Publish a small cross-language BIM contract suite for graph identities, relationships, and authored geometry, with IfcOpenShell as the independent oracle. Run targeted compile, fixture and replay checks on every source cut. Reuse trusted compilation artifacts and schedule hosted, WASM, WGPU, and Stdio acceptance in parallel once the shared build inputs are green.
5. **Replace serial donor work with reusable typed workflows.** Consolidate source-backed analytical ordering, scoped geometry reads, row emission, and relationship verification into the existing paid interfaces. Let bounded source adapters supply exact family counts and vertices. This makes the complete House export a test of generic behavior and lets agents advance different element families independently.
6. **Make fleet recovery part of the rollout protocol.** Give workers a stable supervisor restart and status path independent of daemon business logic. Roll out through a canary, retain rollback data, and publish one authenticated view of worker eligibility, queue depth, cache hit rate, memory high-water mark, and disk reservations. Keep a reproducible native path for a compatible worker whenever the coordinator is unavailable.
