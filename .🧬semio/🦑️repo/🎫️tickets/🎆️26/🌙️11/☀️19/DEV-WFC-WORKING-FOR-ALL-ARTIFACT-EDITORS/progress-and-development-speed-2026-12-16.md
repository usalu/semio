# WFC Progress and Development Speed

Status at 16:45 UTC on December 16, 2026.

## What has passed

- The WFC portable suite passed 275 tests and 3,279 assertions. It exercises all five artifact families and uses independent SQLite and Rust checks for the solver codecs.
- A fresh WFC WASI guest completed all 1,012 build units, linked, and published its browser modules. The repository’s component, source and transpile receipts bind that output. The live host–guest contract changed during the build, so this publication cannot verify the current browser route.
- The held React route now admits all five WFC editors. Its request and renderer tests passed 13 tests and 275 assertions. The held renderer reproduced the relevant compile paths after the decoder and escrow repairs, and the Surface WASM package published from the held cut. The completion-reader import and regression checks also passed.

## What I am finishing

The active run keeps the same held source digest for Surface, Editor, Graph and the WFC guest. It has a 3,072 MB managed reservation. The overlay finished copying and the launcher is back in source admission. Next it must finish the Editor link, publish Graph and the guest, and start an actual listener. I will run the Bitmap authoring, solver change, Fill, and archive reopen scenario, plus Fill and rendered-output checks for Grid2D, WFC2D, Grid3D and WFC3D. Each browser check runs in English and German. The acceptance record will name the source and artifact receipts.

I would budget another two to four hours from this checkpoint if the guest is mostly cold, approximately 19:45–21:45 Berlin time. The previous successful guest build and staging took about 2h 46m on this machine. A warm guest replay can shorten that substantially. The first useful revision to this estimate will be after the Editor link passes and the guest compiler reports its actual reuse. I am watching for graph and link grants, renderer publication, host–guest alignment, and actual browser behavior. Browser acceptance is pending.

## What cost time

- The WFC packages had inconsistent solver representations, retained ownership assumptions and oversized source closures. The repairs align Rust and TypeScript solver data, validate storage with an independent oracle, and split the oversized mutation closures by domain.
- Shared framework changes caused store getter, plugin projection, job facade and receiving API failures. The fixes restored the existing ownership interfaces, corrected renderer metadata to use its actual settlement type and added the missing escrow handback predicate with a four-state regression.
- The live checkout changed a host–guest contract source after the first native build finished. The activation policy caught it. The held React route now gives all five WFC variants a common source boundary for both sides.
- The hard-mounted replica store stopped responding. Native startup and a compiler wrapper were blocked inside filesystem syscalls until the store recovered. The run resumed without touching the mount. Fleet checks repeatedly found no eligible worker.
- The memory broker twice expired the Editor link's request while another graph job held capacity. Keeping finished units and obtaining the complete grant before the retry avoids repeating the same partial admission pattern. The first guest build also reported four WFC library units above the compiler memory target under the repository’s reporting policy.

## Use of resources

I used parallel agents for the launcher, WFC and shared-framework repairs, and independent source, admission and acceptance audits. The host agent is currently monitoring the active launch while I handle integration and verification. The other agents finished their assignments. The host has 10 cores and 16 GB of RAM. The build uses one Cargo compiler job because greater parallelism previously caused memory and capacity failures, and the heavy links share the machine with active repository work. The current attempt holds 3,072 MB through the scheduler before linking. I released verified idle graph-service reservations and left active jobs running. Disk pressure is clear, with about 42 GB free at this checkpoint.

## Long-term improvements, in priority order

1. **Use one held source and tool revision for each integration matrix.** Capture guest, renderer, catalog and host-tool contract together, then keep all five variants on that recorded revision. Publish reusable checkpoint receipts per stage so a renderer failure can resume from a proven guest. Add a quick host–guest contract check before expensive work, and retain the same contract check at activation.
2. **Make reuse independent of the launch owner and physical checkout path.** Key verified component, renderer, and descriptor outputs by selected source closure, target, toolchain, flags and contracts. Keep held session identity separate from reusable bytes. Use selected source inventories or copy-on-write overlays when supported, with the same digest verification. A whole-tree copy and proof on each retry took several minutes here.
3. **Fund final links and post-link tools before Cargo takes unit locks.** Use observed peak memory for link and transpile admissions, reserve that capacity at the owning stage, and resume the exact pending stage after a temporary refusal. Give long-running graph jobs separate scheduling capacity or a separate worker. Record queueing, compilation, linking and staging times independently so bottlenecks are measurable.
4. **Keep the shared filesystem off the foreground command path.** Put synchronous Fleet mesh and shared-cache filesystem checks behind a bounded helper process. Publish locally cached health and freshness records atomically. Use a circuit breaker and the local store when the helper loses contact. A caller timeout in the same process cannot unblock a hard-mounted NFS syscall.
5. **Catch cross-package breakage before the next long link.** Publish importer and export changes together, smoke-test the entrypoint imports, and run narrow host and WASI checks for shared modules. Use compiler provenance to measure the WFC guest’s transitive dependencies and remove any accidental edges. Split units where measured peak memory justifies the boundary. Run the five browser scenarios only after the stage that all of them share has an exact verified receipt.

[Detailed verification evidence](verification-2026-12-16.md)

The held launcher currently owns the proof used to publish the guest. The standalone component iteration command can select source files, but it does not issue the held authority and cannot publish an interchangeable completion receipt. To parallelize Graph and the WFC component safely, the launcher could issue scoped child operations from one admitted held cut and let the scheduler run them together only when their combined memory demand fits. The existing receipt verifier should join the completed stages before activation. [Parallel component-build audit](wfc-held-component-parallel-audit.md)

### 20:35 UTC update

The Editor package finished and published after the reservation change. Graph reached its final link, but the memory warden remained at `guard` for 120 seconds even after admitting a 3,820 MB grant. There was no Rust error. I released an idle service reservation and resumed the exact source cut. The earlier finish estimate no longer holds. I will revise it once the Graph artifact publishes and the guest reports measured cache reuse. [Graph retry audit](wfc-held-graph-retry-audit.md)

### 21:22 UTC update

Graph reused 614 earlier compiler starts, linked its final unit in 43.48 seconds and published on the same held cut as Surface and Editor. The guest then refused a real protocol mismatch between the live broker and held Rust scheduler. The driver now selects the scheduler from the broker’s admitted workspace authority while keeping the guest and renderer source held. The focused driver suite passed 17 tests and 194 assertions. The managed retry is copying the held overlay. It has yet to report guest cache reuse, so there is no reliable browser completion time.

Fleet still has no eligible worker. This 16 GiB host is running the managed build with one Cargo job because prior higher-concurrency attempts ran into lock and memory constraints. Parallel agent work traced activation for all five variants and found that each public held launch needs its own admission. The cut-qualified products are reusable after publication. A future launcher could acquire that proof once and issue five variant-bound child activations under the same owner, with each browser result still tied to its own receipt. [Four-variant browser plan](wfc-held-four-smoke-plan.md)

### 21:38 UTC update

The live retry passed the repaired guest scheduler check. The descriptor emitter then failed the same check in a second scheduler-selection path. Both paths should eventually consume one verified host-tool identity issued by the broker at launch, while retaining independent checks on the Cargo inputs for each source cut. Running scheduler compatibility for all planned producers before copying the overlay would catch this failure within the first stage. An exact-source emitter-only target would also let its build overlap renderer preparation when memory permits. The current public snapshot `describe` command reaches emitter preparation, then continues into component work. [Emitter prewarm audit](wfc-descriptor-emitter-prewarm-audit.md)

The root Cargo lock lost an already repaired local dependency again during concurrent changes. Make lockfile publication conditional on the digest of the manifests and prior lockfile used to generate it. When either changes, regenerate from the current input set before publishing. Report the first missing manifest edge at source admission. This would prevent stale replicas from replacing already reconciled dependencies without excluding concurrent authors.

On macOS this run fell back to the boot volume because it could not write the dedicated overlay’s event marker. Both source and overlay can still use APFS cloning on the boot volume. Measure the actual copy and verification times before changing storage policy. Reuse an already verified overlay under its source digest so a retry only rechecks the necessary inputs. [macOS overlay audit](mac-overlay-marker-audit.md)

### 22:04 UTC update

The latest exact-cut retry failed while replaying Cargo discovery, and the previous cut was unavailable immediately afterward. A fresh capture is queued. A held retry should retain its source generation through the operation’s retry window and publish the exact refusal before disposing of scratch state. The repository should record a bounded retained-source removal event with the cut digest and reason so it is possible to distinguish collection from source loss. [Retained discovery and retry audit](wfc-retained-workspace-discovery.md)

At 22:19 UTC the fresh WFC capture was updating Cargo locks for unrelated CAD workspaces in its writable staging directory (`20261216T221904494Z-76123-roeyvs`). Resolve the full selected plugin and renderer workspace closure together with the emitter and font producers before running lock settlement. Use the existing scoped settler’s full-scan fallback when either the live or staged inputs cannot prove an owner. Keep the discovery verification so it can still reject additions or edits that would change the build. Record preparation timing and workspace count per owner. [Scoped settlement design](wfc-snapshot-lock-scope.md)

### 22:45 UTC update

The fresh candidate sealed, but the live build tool was midway through a fixed-capacity storage transition. Stale imports, backend registration and a retired host sample field each stopped a subsequent startup stage. Compile the actual live provider and all admission record producers against a proposed schema before promotion. Include an owned preflight that checks the selected backend against the first lease receipt. When a receipt belongs to a different backend, surface the existing supported machine-state placement option before Cargo preparation. Keep the prior directory and its lease ownership intact while another state is in use.

This retry uses the supported separate library state directory because the checkout’s old lease volume is actively mounted. Fleet still has no eligible worker. The new state starts cold, so completion timing depends on which inputs can be provisioned and reused. [Fixed state root audit](wfc-fixed-state-root-audit.md)

### 22:57 UTC update

The documented root script reached Native provisioning. The default library volume failed its case-sensitivity check. The new dedicated APFSX state is writable and has reached the pinned tool downloads. On macOS, make the case and atomic-rename probes part of initial state selection, before command admission or tool downloads. Present the authoritative root-script command when a shorthand fails to resolve against the active release. The prior full native guest build took about 2 hours 45 minutes, so the next estimate depends on observed reuse in this cold namespace. [Alternate-state dispatch](wfc-alternate-state-dispatch.md) [Case-sensitive placement audit](wfc-case-sensitive-placement.md)

A fresh state also recompiles pinned tool executables such as `wasm-pack` and `wasm-bindgen-cli`. Publish reproducible tool binaries independently of writable build state, keyed by platform, exact toolchain, locked crate inputs and install options. Verify the pinned receipt from the new state before admitting an executable. This would make it possible to provision a fresh cache without rebuilding the same toolchain adjuncts.

### 23:36 UTC update

The renderer preflight now prepares Binaryen on a cold state. The next launch exposed an additional host-tool boundary when the shared broker added `HeartbeatV1` while the source cut retained the earlier wire. All admitted native producer plans should resolve their one host scheduler identity during preflight and retain that verified tool generation for the build’s lifetime. Apply this to renderer, descriptor emitter, guest and font producers so later changes to the live workspace cannot split their broker and scheduler versions. [Held renderer scheduler selection](wfc-held-wasm-scheduler.md)
