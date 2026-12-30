# Lowpoly preview and release verification

## Active component preview

The React viewport now uses one detached preview scheduler for the existing single-mesh face, edge and vertex gestures. It stages positions, adjacent normals, bounds, and upload ranges offscreen, keeps the preceding completed sample visible, and disposes pending copies when the exact original, root or selection changes. The scheduler checks a 4 ms deadline between slices. The retired synchronous path was removed, and its normal, bounds, reset and sparse-upload checks now use the same staged path as the viewport.

Large standard and wide-edge draws copy typed buffers in chunks of up to 64 KiB. Wide edges retain their instanced geometry type, instance count, and shared interleaved storage between the start and end attributes. The selected ID set is also built incrementally. This bounds CPU copying and staging work. Initial full GPU buffer upload and packaged interaction latency remain unmeasured.

The Lowpoly guest currently publishes only the singular component-transform target. Multi-mesh publication remains dormant. It still needs an authoritative grouped commit receipt that covers each changed or unchanged member and release-qualified native presentation.

The gallery picker again uses the icon ID declared by Rust `ExampleDefinition`, with the shared file icon for a missing ID. The TS manifest row now declares the optional field.

## Verification

- Wide-edge test reproduced the unsliced interleaved copy in `20261228T010017151Z-3340-vzlnex` and passed against the actual Three wide-line clone in `20261228T010105541Z-4727-gfn04x`.
- Deadline regression was reproduced in `20261228T010754845Z-18056-gkbb92`.
- Captured-ID test reproduced an eager read of all 512 IDs at preview construction in `20261228T010925164Z-20860-vqp9k0`.
- The gallery icon regression was reproduced in `20261228T010953320Z-21544-3bxie3`. Both the live option boundary and the localized picker checks passed after the repair.
- `20261228T011133969Z-24737-9lw5e5` passed 170 tests across 37 files. `20261228T011133991Z-24738-bn0c5j` passed isolated strict leaf typechecking against installed Three types. Full app typechecking and browser verification remain pending.
- The [100,000-vertex harness](benchmark-component-preview.ts) selected 1,000 vertices on an indexed mesh and checked the positions against Three’s matrix transform. Run `20261228T011344287Z-28795-q2louc` measured 12.93 ms for the first stage, 2.57 ms for a second detached copy and 0.73 ms for an already resident copy. The largest observed CPU slice was 0.84 ms. This was an isolated Bun run with no GPU drawing.

## Canonical release

The previous release handles no longer existed after the host resumed. A fresh scoped release request reached the native descriptor emitter, with real Rust units compiling inside the managed source snapshot. It remains live at session `28811`.

The first full release retry refused the commands crate at 4,035 lines against a 4,000-line bound. The transform command implementation now has its own Cargo member, as media, paint and dispatch already do. The umbrella commands package exposes that member in its normal module API. The shared object edit guard lives beside the object flags and is reused by transform, mesh editing and retained commands. Four touched Rust roots parsed successfully, including `20261228T010605177Z-14290-aj4oxx`. The workspace lock refresh remains queued at session `52336`.

The next managed release passed the preflight refusal point and reached its generated-assets stage at session `76366`, where normal memory admission is still pending. The selected production Vite index remains absent and the Pages receipt is still the December 24 publication (`20261228T011408752Z-29490-qcn75m)). No candidate was promoted, and the Forest and transform journeys still need a browser run against the exact release.

## Native component traversal

The grouped transform resolver now reuses the mesh kernel’s checked face boundary and corner reads. It accumulates selected vertices without allocating a temporary polygon per face or a vector for each edge or vertex. The cursor consumes one boundary corner per step and refuses an invalid or nonclosing loop. The grouped resolver still drains the cursor synchronously. A retained job must consume those steps under its original effect budget before grouped transforms can ship.

The [boundary fixture runner](check-component-boundary.ts) drives the production cursor against a narrow mesh API stub and checks the valid topology with SQLite. The expected missing-owner failure was `20261228T011656615Z-34712-ssmudi`; the cursor with valid face, edge and vertex targets and malformed-loop refusal passed in `20261228T011740106Z-36289-ick8rd`. A separate Cargo metadata query in `20261228T011508660Z-31301-bagxhb` verified that the transform crate is a workspace member and the umbrella commands crate depends on it. Metadata and extracted-source testing provide no full native product linkage proof.

The final React regression run passed 170 tests across 37 files (`20261228T011846756Z-38411-5y13tw`), and the strict leaf check passed again (`20261228T011846763Z-38413-6u2zkb`). The updated Rust transform root parsed (`20261228T011846764Z-38410-jfru2b`), and the latest cursor check passed (`20261228T011812283Z-37228-1b5p7x`). The Pages working copy was clean in `20261228T011846781Z-38412-1ytfqx`. Live polls confirmed the selected descriptor still compiling through the framework kernel and the full release still waiting to start the generated-assets stage.
