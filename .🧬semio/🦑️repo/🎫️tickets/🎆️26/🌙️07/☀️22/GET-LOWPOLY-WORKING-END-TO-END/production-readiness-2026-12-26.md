# Lowpoly production readiness, 26 December 2026

The release target is the working directory at `/Users/ueli/Documents/lowpoly.semio-tech.com`. The current checkout contains a generated site, an ownership manifest, the custom-domain file and the published runtime. Build candidates belong under the ticket’s generated directory until their browser journeys and publishing dry run pass.

## Existing Pages baseline

The local static tree served four English journeys. Boot reached the first drawn 3D canvas after 8,078 ms. Projection switching passed. Move, undo and redo passed. The 3D paint journey timed out at 45 s. The existing renderer bundle predates the source change `worldInstanceSurfaceAnswers`, so this run cannot establish current-source paint behavior.

## Source changes being verified

The Layers palette skips paint stacks that cannot contribute a color. Previously an empty primitive, or an object whose paint was entirely hidden or set to zero opacity, still allocated and cached a full white texture and scanned it. A regression checks that only the contributing stack is composited.

The generated editor page shows its existing editor illustration while the runtime loads. The page uses a fixed aspect ratio, scales the illustration for narrow and short viewports, and keeps the editor heading and localized loading status available to assistive technology.

## Build and environment

Initial sealed-graph queries failed because the graph or Rust partition was unavailable. The managed cache collector recovered approximately 317 MiB. The initial Rust test invocation remained below the 8 GiB admission floor and did not execute a test binary. Release verification continues through the Lowpoly component’s declared site target.


## Second baseline and updated verification

A newer, pre-existing local site reached the first drawn 3D canvas in 7,093 ms. Its model brush changed the texture in 903 ms. In that run, paint undo failed, and the rotate and scale journeys did not resolve their target handles. The File New journey activated successfully but displayed the concrete forest reference model. The editor wrapper used the testing/reference birth snapshot as the empty-example document. The editor now exposes a separate empty-example producer, and Lowpoly uses its blank model snapshot while its named examples and reference birth continue to supply their authored geometry. The browser journey also checks that the original document stays in Recent Documents and that reopening the new document restores its first model.

The framework site and Lowpoly variant passed all 21 Bun tests, including the localized preview, manifest, hosted file ownership and publication law tests. The independent Ajv and Three.js export fixture passed. The native palette, export and blank-document Rust integration tests were submitted separately. I cancelled them during preparation and compilation to give the release build the host reservation. No result from those test binaries is claimed.

The volume reached 23.8 GiB free after removing the single idle Cargo-tagged `xlsx-merged/build` cache. The adjacent lock files and retained test output were preserved. A superseded read-only graph enumeration was interrupted after it occupied a memory reservation for 15 minutes; the active build service was left running.

## Publication probe

The framework publisher staged the cached browser bundle with the current loading preview and packed the WebAssembly cores. It produced 205 manifest entries totaling 121,988,960 bytes. A dry run against the Pages checkout found no ownership conflicts: 9 writes, 3 retirements and 196 unchanged files. The dry run left the Pages checkout intact. Independent file checks verified the existing Pages tree and the newer cached site (205 entries each). The probe uses an older compiled component, so it remains separate from the release build.

The fleet build was refused because no eligible worker had the required 2,048 MB of headroom. The direct repository Cargo route is running locally with a single compile job. Rustfmt parsed the changed release and test files without writing to them.


## Paint ordering and dependency recovery

The immediate Undo shortcut could overtake a queued stroke release. A five-second diagnostic wait on the previous build yielded Undo at 311 ms and Redo at 166 ms. The current renderer registers the pending release with the shell's input barrier, and all 29 bounded Bun tests passed across the publishing, Lowpoly variant, and paint gesture suites. A fresh browser rerun remains required.

The first local release attempt received a capacity grant and refused the stale hub Cargo lock. The repository Cargo fallback refreshed the hub lock and populated its pinned registry before re-entering the compiler queue. The earlier failed capture is not a release artifact. I reclaimed an additional 2.73 GiB from the idle Cargo-tagged `xlsx-rebased-wasm/build` cache, preserving its separately retained wasm and surrounding directories.

A fleet retry reached worker g1-m02 and entered the replica catch-up gate. Its output, if the build succeeds, is separate from the local component capture.


## Cold boot trace

For the publication probe, the illustrated preview was fetched at 11–19 ms. The model canvas mounted by 4,624 ms with no failed requests or JavaScript errors. This is a canvas-mount measurement, distinct from the drawn-geometry timing in the journey suite.

The trace observed 13,157,517 bytes of renderer JavaScript and 22,700,933 bytes over three gzip parts of the Lowpoly component. Those parts downloaded in parallel and their local responses ended before 500 ms. The graph and surface engine wasm and the Typst font asset were absent from the critical request trace. The elapsed time after local transfer points mainly to runtime initialization in this software-rendered browser run. The release comparison still needs measurements of the new minified renderer and component.

The first accepted fleet action reached g1-m02 but never passed its source-cut comparison. I cancelled it after 6 minutes and 51 seconds and submitted the refreshed source cut after the hub lock update.


## Release acceptance

- Build the Lowpoly WASM component from the refreshed hub workspace and materialize it with its real component identity and artifact provenance.
- Build the renderer from the current TS sources and include the paint release barrier and local document controls. Keep the externally existing CNAME and README.
- Smoke-test the assembled artifact in English and German, including an empty New document and Recent Documents, immediate model-paint undo, move/rotate/scale, snap, an export/import round trip and phone touch.
- Verify every file against the generated Pages ownership manifest and dry-run the publisher against the intended checkout before applying it.
- Treat the publisher probe and prototype renderer probe as diagnostics while a complete release remains unverified.


## Minified renderer and current release diagnostics

The repository-managed Vite build transformed 2,461 modules. Esbuild reduced the renderer from 13,157,517 to 7,238,224 bytes, a 45% reduction. The staged diagnostic site contains 205 files totaling 114,381,647 bytes. Every file passed the Pages manifest check. The target dry run found 18 writes, 16 retirements and 187 unchanged files. The staged bundle combines current renderer sources with a previously compiled prototype component.

The English diagnostic reached the first drawn 3D canvas in 6,778 ms, passed phone touch in 102 ms, and passed the GLB round trip (115 ms export, 1,811 ms reimport). The calibrated gumball probes passed rotation, scale, grid snap, Shift snap and drag latency. Immediate paint undo passed in 1,506 ms after a 729 ms stroke. The first redo check compared encoded image data. The transient preview and committed painting use different PNG encoders, so the journey is being checked against decoded pixels.

The refreshed local Cargo attempt reached compilation after about 20 minutes in the admission queue. Its shared build lane lost the jobserver FIFO, and Cargo could not open a unit fingerprint output. A retry in a fresh repository-owned release lane is running. Two unused duplicate OS MCP processes from this session were shut down after verifying their parent and ownership. The release browser build awaits the adopted Lowpoly receipt and release outputs from the Surface, Flow and Typst owner targets. The Pages checkout is intact.


The corrected English paint journey passed immediate undo and redo against decoded pixels from the final pre-undo publication, with the original geometry preserved. The German diagnostic passed boot and phone touch, with 6,972 ms to first drawn geometry and 132 ms to touch selection. An independent minified-site cold trace mounted the canvas by 5,903 ms, loaded 42 page resources, and recorded zero JavaScript or request errors. This trace ran while the repository build system was active and remains separate from the first-drawn-mesh measurement.

The fresh lane preserved its directories and bootstrapped the refreshed 775-package lock. The assigned 1,136 MB initial host reservation was followed by a reported compiler-unit grant of 1 MB. The first uncached compiler unit requested a 387 MB grant expansion. The OS browser tests finished and their browser processes released memory. The release wait continues through the normal capacity governor.

The native governor admitted the first unit growth requests and compilation advanced. I removed the idle Cargo-tagged `lowpoly-frozen/build` intermediate cache after checking for open files, leaving the frozen source, separate `target`, cached site and Pages checkout intact. This brought local free space to 29.95 GiB, above the 25 GiB soft watermark. Remote workers were asked to build the declared Typst, Surface and Flow release owners with local fallback disabled. The first matched worker declined on memory headroom. There is no remote artifact result yet.

The full release path uses the component emitter and its recorded Cargo unit provenance to bind the semantic descriptor, current component bytes and toolchain identity. The browser package will be accepted only if its emitted descriptor matches the source-owned descriptor pair. The owner setup probe still reports no published project graph generation, and the graph service took over even the site dry run requested with dependencies excluded. The standalone Cargo path remains useful for current-source compilation and browser diagnostics.

The fleet probe exported free action slots even while the worker queue declined these compiler units. The resulting orchestration-sized Cargo grant left 1 MB for local units. Switching to the repository's `SEMIO_OFFLOAD=never` mode kept the unit cache and admitted the replacement compiler with a 3.0 GiB pool. I interrupted the superseded run after this grant succeeded. The direct Cargo action on g1-m16 and the generic whole-site retry failed at the content-store upload check before worker execution. The Surface task request received HTTP 503. The font and Flow requests remained in remote preparation at the latest check.

The semio backend completed the owner-only `build-lowpoly-site` release dry run. The sanctioned descriptor and browser materialization route is `repo components describe lowpoly --profile release --facet browser`. Its dry run selects `workspace:components`, and the owning browser driver prepares support and uses a warm compiler generation to emit the source-owned descriptor and publish the browser package. The standalone component capture and the official package receipts are tracked separately.

The full release smoke now includes `io-export-visibility`. This public browser journey imports a two-object mesh, hides one object from the outline, independently reads the OBJ to check visible geometry, checks that JSON keeps both objects, and restores visibility. The runner successfully lists the new case. Browser execution awaits a bundle with the current Rust export change.

The fleet font request eventually failed with content-store HTTP 503 after about 31 minutes of preparation. Flow was cancelled after 33 minutes of preparation without a task result. The font release target is now running locally on the semio backend and is making progress through its project graph. The local-only component build has passed 500 dependency compilation announcements. These counts describe the build in progress and do not establish a successful release.

The local font target completed its project graph, admitted the build phase and stopped reporting task progress at cache preparation. I cancelled that call after the narrower direct font owner started. `SEMIO_BUILD_MODE=release repo build canvas fonts` prepared its Cargo workspace, then reproduced a routing failure because its public build slice launched `FontAssetToolBuildScript` as a new process without a Script invocation. I changed the slice to call the existing owner with the original invocation while retaining Cargo preparation. The same release-mode command is now rerunning, and `git diff --check` passes for the changed route and visibility journey. The font preparation also synchronized the framework workspace membership and lock through the existing Cargo owner.

The corrected direct `repo build canvas fonts` release invocation exited 0. The admitted compiler built and published `pack-typst-font-assets` with captured provenance. The owner-only `semio-os-infinite:fonts` task is now responsible for packing the font files with that tool. Both remaining WASM asset owners were also submitted locally in one selected run. The local asset tasks skip the remote task cache after the fleet content-store failures.

The owner-only release font pack completed with exit 0. Its declared store receipt records 8,757,156 bytes across the font asset and ownership file. The component compiler reached the shared stdio mesh exporter and reported E0432/E0433 for its missing DXF crate. The existing source already exported DXF through that crate, and the standalone stdio and Lowpoly lockfiles retained the edge. I restored the workspace dependency in the mesh export manifest. The same managed Cargo lane was reacquired warm, the hub lock was updated through the repository, and the restart is queued at host memory admission. `--keep-going` is enabled on the retry to collect any remaining compiler errors together.

The warm retry reached Cargo but refused the lock after another workspace change during admission. A new offline resolution failed on the existing yanked `spin` version in the unrelated Typst dependency chain. The workspace-only Cargo update succeeded with zero package upgrades and kept the existing locked package versions. The next local release retry requested one compiler slot so it could reenter the warm lane sooner. The Surface and Flow owner run completed graph planning and reached its admitted WASM build preparation.

The repository-managed lock refresh preserves the restored DXF edge. A subsequent locked attempt still rejected the moving workspace after the conservative lock update, so the current retry leaves Cargo's normal lock refresh enabled. The Surface and Flow run entered compilation and the Surface path reported the missing pinned wasm-bindgen 0.2.129 CLI. The repository-prescribed `workspace:deps-wasm` bootstrap is running with fleet graph exchange disabled. Binaryen 130 was already present in the tool registry. Idle superseded diagnostic copies and scratch Cargo download registries were removed while keeping the latest renderer candidate, browser results and all ticket reports.

The warm Lowpoly component was admitted and resumed compilation at about 15:27 UTC. An existing repository compiler cache contains a wasm-bindgen binary that reports the exact pinned version 0.2.129. I stopped my redundant tool bootstrap and restarted the Surface owner with the supported tool override. Flow compiled its release Rust target in 8 minutes 20 seconds and reached wasm-opt. Its publication was refused because the original Cargo fetched registry changed during consumption. The Flow owner is retrying separately with fleet graph exchange disabled.

Lowpoly’s site manifest declares Surface as its only engine. The distribution artifact-input selector already omits Flow, but the Vite config still requests the Flow browser receipt before checking the omission. The Flow-only retry was cancelled while it was planning so the remaining release owners could use that memory. The Vite correction is underway and preserves the missing-WASM stubs for other engines. The official component materializer, `repo components describe lowpoly --profile release --facet browser`, is now also queued with the semio backend selected through `SEMIO_BUILD_TOOL`. The component Cargo build is advancing through framework and stdio dependencies with no errors reported on this warm retry so far.

The Vite omission correction passed all 8 focused Bun tests, including the neutral engine cases, original Rollup oracle, selected-Flow admission inputs and the unchanged generic Wasm stub. The selected engine continues through its own receipt. Lowpoly does not use or require Flow for this static site. The Surface graph finished its plan and is waiting to grow its reservation for execution. The Lowpoly component browser materializer is reading its project slice in parallel while the managed Cargo build compiles the current stdio subgraph. The Pages checkout rechecked clean on its existing branch.

The Flow refusal is tracked in blocker g1-m11-864. The fetched-registry check is deliberately authoritative. Its current diagnostic does not identify whether the lock bytes, lock parse result, archive lookup, archive digest or aggregate differed. No receipt or registry integrity check was bypassed. The build remains on the Surface-only declaration.

The Surface-only command reached execution after its admitted graph plan, then failed while expanding task inputs with `Unknown build input project: semio-framework-io-binary-source`. The underlying binary source crate exists, and the framework image/PNG crates declare it. The prior wider Surface-and-Flow selection reached the Surface owner with the same project cache, so the current retry selects that wider graph and explicitly adds the missing input owner. Blocker g1-m11-865 records the refusal. Both the wider Surface retry and the browser component materializer are using the normal local project-slice queue.

The warm Cargo run also reported E0432/E0433 in the mesh importer. Inspection showed that both mesh import and export use the workspace DXF package in their normal code paths; both live manifests lacked the declaration at 15:55 UTC, including the previously restored export declaration. I restored the matching dependency in both manifests together and checked that both lines persisted on reread. A fresh warm Cargo request will resolve the hub lock with both edges. The keep-going compiler continues to populate the remaining independent units. The previously pinned wasm-bindgen executable also passed the repository’s registered tool route with version 0.2.129.

The repository-managed preparation updated the hub lock and both DXF edges are present. I withdrew the additional lane before admission and let the existing keep-going Cargo run close normally with its known DXF errors. The next request reacquired the same warm p68fcb lane and is queued for memory. The broader Surface plan is proceeding through the owner-checkpoint worker. The live repo command implementation currently imports a missing graph checkpoint codec; its CLI is using the retained complete implementation generation rather than reading a mixed tool implementation.

The stored-build implementation fallback ended after the checkpoint module arrived. Fleet host telemetry reported the store reachable. The g1-m07 probe refused its checkout and g1-m15 accepted the upload but declined on headroom. The subsequent unpinned Cargo request was accepted by g1-m02 and entered the worker’s memory governor. The local component browser materializer completed its graph plan and requested execution growth. The local component Cargo session got its grant and began compiling; the broader Surface plan is back in its slice worker.

The fleet action executed its admitted worker setup and exited 101 during Cargo resolution because the hub’s GIS Terrain dependency points at a missing import-formats Cargo.toml. The same referenced manifest is absent from the live checkout. An active GIS I/O relocation is leaving the authored format modules and their aggregate manifest out of sync. Blocker g1-m11-866 records this. A bounded source investigation is checking the intended owner structure. The already-running local cargo process is past dependency resolution. The wider Surface plan successfully passed the missing-project stage and is compiling its WASM dependency graph.

Inspecting the materializer task logs exposed a public CLI bug: `repo components describe ... --profile release` leaves `repo run workspace:components` on its default prototype configuration. The descriptor owner requires its explicit profile to agree with the Original build mode. The misleading prerequisite tasks therefore ran as prototype. I cancelled that invocation and started the same declared target with explicit `--configuration=release` and a matching Original environment. A focused façade correction is underway.

The GIS import and presentation packages now have real package roots and manifests wired to the authored format, panel and example modules. The neutral structure verifier passed. Cargo metadata through the repository passed for both the terrain workspace and the Hub workspace (`--offline --locked --no-deps` for the latter); the full build and dependency resolution remain separate. The fleet Cargo action was retried against the updated worktree. The wider Surface selection passed graph input expansion, then the owner refused `semio-framework-surface-paint` at 4,253 active lines against the 4,000-line package budget. A focused behavior-preserving extraction is underway. I stopped the remainder of that mixed invocation after the Surface failure because it was moving on to Flow, which Lowpoly omits.

The repository’s actual WASM source scanner now reports 3,822 active lines in the Surface Paint crate and 1,120 in paint-model. Held previews, patches, resend policy, paint value types and retouch compaction moved to the existing model package without changing the parent shell exports. The fresh Surface build is queued. The public component profile router now forwards explicit release and prototype modes to the task configuration. The actual Rust planner passed the lightweight harness and independent Commander cases (21 assertions); the locally installed native launcher has not been rebuilt and the active component build uses the explicit canonical target. See paint-source-boundary.md and components-profile-routing.md.

The explicit release-mode workspace materializer then failed in the graph on a missing XLSX rectangle-overlap manifest. The authored overlap implementation was in place. Its package manifest and the vocabulary package dependency have been restored, and the neutral structure verifier and locked offline XLSX metadata check passed. I also submitted the narrower generated `semio-hub-lowpoly-component:component` release target with its declared prerequisites, independently of the workspace-wide describe command. The broader Surface preparation has resumed in the local graph worker.

A later Surface planning snapshot refused because the shared number-input test imported an absent schema. The schema was restored against the authored input/number/numberText contract, and the focused Bun suite passed 3 tests and 29 assertions, including the independent Ajv validation. Surface planning has restarted from a fresh cut. The latest fleet probe reached g1-m18 but expired while that worker caught up to the pinned checkout. The three remaining active release jobs are local.

## Active local release jobs

- Standalone component Cargo build in the warm p68fcb lane, run `20261226T155925348Z-48129-kcoezu`. Its capture is `🗑️generated/component-fixed-io.json`.
- Generated component owner and release receipts, run `20261226T170042541Z-80339-d5cbuq`.
- Surface WASM release owner with the broader declared project selection, run `20261226T170625833Z-94438-49tfh0`.

The active runs have no release artifact result yet. The release font receipt and bytes are still present. The Pages checkout was rechecked clean; its contents have not been replaced by the diagnostic build.
