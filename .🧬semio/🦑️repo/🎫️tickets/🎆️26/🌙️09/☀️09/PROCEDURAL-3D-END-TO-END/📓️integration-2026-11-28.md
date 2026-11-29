# Procedural 3D integration, 28 November 2026

## Browser geometry

Chromium loaded the installed Math and BRep WebAssembly components from the React development host. The capability probe read each example's graph, supplied operator defaults from the installed descriptor, invoked the authored operators, and checked the resulting mesh against the example fixture. These runs bypassed the editor requester. The Python SciPy oracle and TypeScript fixture results are recorded in [the geometry report](📓️geometry-and-app-laws-2026-11-28.md).

| Example | Triangles | Edge segments |
| --- | ---: | ---: |
| Hexagonal Mushroom Column | 20 | 18 |
| Rectangle Wire Preview | 0 | 4 |
| Rectangle Extrude Volume | 12 | 12 |
| Face Sweep Extrude | 12 | 12 |
| Box Shell Preview | 120 | 120 |
| Box Fillet Preview | 3,372 | 360 |
| Sphere Box Fuse | 4,990 | 240 |
| Sphere Cut With Torus | 26,320 | 329 |
| Mesh Workbench | 28 | 28 |

Box Shell failed with a cancelled tessellation when it followed three other examples in a single extension session. The same example passed on its own. Changing the mushroom height from 6 to 8 reproduced the same failure on the second tessellation in an otherwise fresh worker. The installed core in both runs had SHA-256 ba58ec9399d17712fdaa39f71d06469cf1cb1efba9760c58e7d942b87a0b7557. The kernel kept its completed cancellation selector after the BRep invocation released its handle storage. A later invocation could reuse that address with the same caller id, generation, string length, and tolerance. The BRep invocation now detaches the selector during paid query release. Explicit cancellation through the GeometryPort retains its cancellation semantics. A native test reuses the same source storage and caller. A rebuilt multi-example browser replay is required.

## Closed solid checks

Each solid ran in a fresh Chromium worker using the installed production Math/BRep capability bridge and authored DSL. The check compares bounds and signed triangle volume against the example fixture and requires every welded edge to occur twice with opposite direction. The seven BRep models also passed an independent kernel-volume comparison. Rectangle Wire Preview separately passed its 7-unit perimeter assertion, with four segments and zero triangles. Mesh Workbench publishes an inline mesh. Its signed volume agreed with the analytic fixture value of 1.32.

| Example | Kernel volume | Signed mesh volume | Welded edges |
| --- | ---: | ---: | ---: |
| box-fillet-preview | 7.88863492 | 7.88780501 | 5058 |
| box-shell-preview | 3.90400000 | 3.90400039 | 180 |
| face-sweep-extrude | 12.00000000 | 12.00000000 | 18 |
| hexagonal-mushroom-column | 3.89711432 | 3.89711425 | 30 |
| mesh-workbench | inline mesh | 1.32000001 | 42 |
| rectangle-extrude-volume | 12.00000000 | 12.00000000 | 18 |
| sphere-box-fuse | 9.70845079 | 9.69043491 | 7485 |
| sphere-cut-with-torus | 37.84114261 | 37.81115906 | 39480 |

## Extension round trips

On the installed BRep worker, Rectangle Wire Preview required 19 evaluate requests and 18.267 seconds at 256 work units per round. With a requested allowance of 4,096 it required two requests and 3.238 seconds. Both runs produced four segments with bounds from (0, 0, 0) to (2, 1.5, 0). Scheduling and host load also affect latency.

The flow host now uses the regular allowance for the first request and requests 4,096 units on a plain continuation. The extension retains its two-second progress limit and its worker poll/cancellation boundaries. The production request cursor passed the initial and resume byte fixtures, including Unicode, JSON escapes, and the maximum 64-bit node hash. The performance comparison requested each allowance throughout its respective run. The updated host's mixed cadence still needs a mounted replay.

## Kernel test registration

The original Session source and unit tests exceeded the repository's 262,144-byte Rust source limit. The stateless operator registration, native JSON invocation and mesh export now have separately admitted packages. Session retains its original kernel lock and handle claims. The external tessellation lifetime and capture-close tests exercise the public APIs. The source reader measured 209,028 bytes in the production closure and 259,026 bytes with the private tests at 22:35. Native Cargo locked metadata found all three new workspace packages and the two test targets. The ownership fixture matched the actual names of all 21 registered tests. This check covers registration and source admission only.

## Mounted application

The installed requester from 20:18 served its expected 225,252,534-byte Wasm payload. Chromium mounted Edit, Generate, and Viewer. Edit displayed seven graph nodes and failed its initial mesh assertion. The clean replay took 13.348 seconds to deliver its first Math result. A 519 ms delivery in the role-switch run emitted no follow-up effect and does not measure the same work. See [React browser evidence](play.md).

The WGPU host served a prior native renderer with current browser code. Its 300-second idle probe reached a boot fault before a generation row became available. The Add Generation probe now requires a delivered physical click, an added roster row, and two consecutive samples with geometry. It returns a failing exit code if any example fails. Synthetic pointer pumping was removed so the probe observes idle presentation at startup.

The component, renderer, and native law builds are in progress. The full mounted React journey, a successful WGPU Add Generation interaction, and native app-law execution remain open.

## Native regression results

The compiled Session library passed both standalone tessellation lifetime tests. The reuse case admits a query, releases it one work unit and one retained item per turn, and admits the same operation, generation, and handle storage again. The caller supplies each turn's quoted copy, capacity, release, and depth demand. The analytic metadata case verifies that an undersized release grant produces an empty receipt before retrying with the exact requested bytes. Both cases completed in 0.08 seconds. The production source closure measured 209,360 bytes and the closure with private tests measured 261,567 bytes.

## Rebuilt browser component, 29 November

The isolated development host returned all seven BRep files byte-for-byte. Chromium loaded the 73,899,720-byte main core with SHA-256 `942565f2a2da069240c8f6b8d03d837c2551be1cf5707112e678b347ba49e726`. The built component has compiler evidence for its inputs, including a dependency compiled at two different source revisions. Canonical publication requires a consistent source receipt.

The same Chromium caller changed the hexagonal mushroom height from 6 to 8. Both tessellations completed with 20 triangles. Their measured volumes were 3.897114 and 5.196152. The original component had cancelled the second tessellation.

The single-worker authored replay validated hexagonal-mushroom-column, rectangle-extrude-volume, face-sweep-extrude, box-shell-preview, box-fillet-preview. The next evaluation, the first node in Sphere Box Fuse, reached the 16-entry evaluation registry limit after completed evaluations had accumulated. A separate SDK repair and a 20-key regression are underway.

A fresh worker then ran the remaining four examples. The sphere and box union produced 4,990 triangles, the sphere and torus difference produced 26,320, and the mesh workbench enclosed a volume of 1.32. The rectangle wire returned four edges with a perimeter of 7. Together the two workers covered the nine authored examples. An independent Math worker isolated the registry defect with 16 successful additions under distinct keys. Its seventeenth addition failed at admission.

Nine native history-index tests passed, including early release of an index with no allocated storage and paid release of a cleared index that still owns storage. An independent IndexMap implementation reproduced the distinction.

## Mounted requester replay

The requester compiled with 8,392 compiler checksums and 9,364 unique SHA-256 source records. Chromium downloaded the new requester core (225,286,561 bytes, SHA-256 `8b03025df5a13b478c1a6ced0fc59ffdd988eec33b08f6f4557fa1f9fe094b3b`) and the rebuilt BRep core through the editor's ordinary module URLs. The editor reached the initial preview, but Hexagonal Mushroom Column remained at 4/7 with zero meshes after 601 seconds. The edit, undo, and redo checks depend on that first draw. A second mounted run enables worker profiling and contribution tracing.

The extended mounted trace identifies requests 1, 2, and 4 as one evaluation of the vector at height 6. Request 4 completed all 2,689 units. Request 6 started the same node again with identical inputs, dependencies and 64-bit hash. The polygon also restarted after its terminal reply. Code inspection located the split ownership. The terminal receiver inserted into the session neural cache, while each mounted preview tick constructed a host with a separate empty cache. The mounted 3D path now constructs its host with the session cache.

Two fresh Chromium workers also replayed the exact vector request recorded by DevTools. With an initial 256-unit grant, the replies advanced to 256, 2,204, and 2,689 units. With a bounded 4,096-unit grant on the first request, the same result arrived in two replies at 2,204 and 2,689 units. The mounted and incremental request encoders now supply that grant on both first invocation and resume. The language-neutral byte fixture failed before the change and passed afterward.

## Consistent native test inputs

Under concurrent edits, a provider and its consumer sometimes compiled against different interfaces during one long Cargo invocation. The RowAction pressed-state and NativeSnapshotFailure cases each interrupted multiple builds. The native fallback captured the source inputs on an isolated compiler volume with short paths. The final check recorded individual SHA-256 identities for 171,561 files. The operating system then remounted the volume read-only. Its source manifest has SHA-256 `5061e6a9485f66db4df09505ae25e5f60b424a45d43d1df26a53020672ac166d`. Offline, locked Cargo metadata succeeded for the root, hub, framework, spatial kernel, BRep, Math, and composition-law workspaces. The volume carries build inputs only. Editing continues in the original shared workspace.

The topology arena now quotes zero cold-retirement bytes only for a physically empty backing list. The production arena and independent Slab library both reported unallocated, allocated, and still allocated across insertion and removal. This complements the index test for a cleared collection that retains backing storage.

## Repeated evaluations in one geometry worker

Chromium ran all nine authored examples in sequence with the repaired evaluation registry. The same BRep worker completed 23 operator evaluations, including the 26,320-triangle sphere–torus difference and the final four-edge rectangle with perimeter 7. The worker loaded the 73917071-byte diagnostic core (SHA-256 `f4c1236e6db24e60b956273c19ab3ee370a3e762a4c7d18fcee2a37ebe57db1b`). The live compiler observed two revisions of one retained-turn context source file. Release staging rejected that combination. A build against the single read-only compiler input is in progress.

The same diagnostic build also passed a second-worker edit from 6 to 8. Both meshes have 20 triangles and independently measured volumes of 3.897114 and 5.196152.

The compiler also requires seven generated Rust sources excluded by Git. Their hashes matched the original compiler witnesses. The extended read-only image contains 171,568 files with manifest SHA-256 `ab46c0989b3baae3423c138b022030f36d4e25dcea36ed2cf00092eabd3ce632`. The BRep, Math, and application builds resumed from this image.

## Mounted undo and cancellation replies

A real edit committed height 8. The editor accepted Undo, then its typed completion receiver refused the geometry cancellation replies. The captured evaluation reply was 39 bytes of UTF-8 JSON and the tessellation reply was 23 bytes. The receiver expects intrinsic Pack. A separate Chromium test started two real BRep jobs with adjacent UInt64 keys 17647890481751977919 and 17647890481751977920. Cancelling the first returned a zero retirement count, and the Pack decoder rejected the reply. The producer used a floating-point conversion on the node hash. The regression checks the exact retired key, the neighboring job, and the termination of cancellation before reusing that worker.

The older requester accepted the physical undo in a controlled replay that re-encoded just the two captured JSON cancellation replies as Pack. Its typed operation published `canRedo=true` and `canUndo=false`, then the rendered graph restored the original height 6 roughly 137 seconds after the chord. The earlier 45-second observation had expired before that projection. This replay used diagnostic interception. The rebuilt editor journey measures the real component replies.
