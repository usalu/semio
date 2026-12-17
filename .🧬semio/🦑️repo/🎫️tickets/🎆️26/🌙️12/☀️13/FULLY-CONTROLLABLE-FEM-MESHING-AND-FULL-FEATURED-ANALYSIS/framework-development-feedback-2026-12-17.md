# Faster development feedback for FEM and the framework

## Run a public API and browser bootstrap check before the component build

The shared worktree produced two independent breakages in one iteration. Cargo could not resolve the Hub graph after a crate rename left three manifest dependencies using the old name. Both preview origins still responded, but fresh Chromium tabs failed at module import because the live renderer expected a domain-selection export that had no registered host port. No amount of additional compiler parallelism would have caught the browser failure sooner.

Add a short verification tier to the same immutable source receipt used by the build. Run offline Cargo metadata against affected workspace roots and resolve imports through the production browser entry for both editors. Add a mounted contract for the interaction store that publishes a scoped selection, displays it in the tree and releases its subscription when the shell changes. Run these probes concurrently with scoped compilation, and report manifest, module-link and mounted-command failures separately. Accept the gate when the stale crate name and missing renderer export fail before the full component link, and when a verified runtime and component pair continues to mount throughout a subsequent failing candidate build.

## Make host-boundary changes prove themselves before linking the application

For a protected import, validate the WIT declaration, guest binding, every host implementation and the intended authority owner in one repeatable check. Require an authenticated admission, a successful exact-source read, refusal on another source and after revocation, and paid retirement. Drive the same portable cases through native host code and the generated browser shim where its authority applies. Run that gate before the full component rebuild. This would have caught the missing declarations and absent relay attachment when they were introduced. The browser test proves unbound refusal today. The integrated success case is still a separate requirement.

The original host cancellation change caused both live editors to stop mounting even though the component digest and preview endpoints were unchanged. A release receipt should cover the browser runtime import graph and generated bindings as well as the guest component. Add one fresh-tab check that mounts both editors and verifies a cancellable effect is registered and retired against the current activation before promotion.

The priority is a single `repo` path that turns a source edit into a trustworthy test result, then into a browser build a developer can open. The same request should be executable on a developer machine or a fleet worker.

## Evidence from this iteration

- A managed test request lost its runner after roughly 25 minutes and never executed the selected test. Another invocation encountered insufficient space on the system drive. The native fallback had to be configured manually with build output on a separate volume.
- Builds picked up different generations of shared source. A downstream 3D check saw a mesh crate artifact that lacked the newly exported boundary helpers. The source and dependency declaration had the helpers by the time the diagnostic was examined. This makes source capture and the result's provenance part of correctness.
- At the initial benchmark, the 2D and 3D dev routes independently returned HTTP 200 for the live bridge and its receipt and served component digest `6c01362d6ba731556ea726abde6edeb03b15e4dfca36644a93e8bdf80b49c4e7`. The current-source component requires a separate build, descriptor extraction, transpilation, and verification before either route can move forward. The same routes initially rendered empty Model and Results windows despite healthy HTTP responses and loaded document data. After restoring window store publication, both editors passed mounted canvas checks. A launch readiness check should exercise the mounted model and results, including the component digest.

## Implementation order

| Priority | What to build | Acceptance check |
| --- | --- | --- |
| 1 | Give each `repo` verification request an immutable source manifest, toolchain identifier, selected targets, and a durable job receipt. Hand the same request to a local runner when the fleet lease expires. Keep retry and cancellation on the job receipt. | Run a focused check while source changes, simulate a worker loss, and obtain one verdict tied to the original manifest. A command that never ran returns a distinct status from a compilation failure. |
| 2 | Turn the existing FEM launch path into one repo-owned operation. Rebuild the component, extract the descriptor, transpile it, run a small mounted smoke test, and atomically promote the validated digest behind stable loopback URLs. Expose the serving digest, requested source digest, and build state on a status endpoint. | Edit a label or command fixture and see the expected digest change on both routes after smoke passes. Interrupt a build during transpilation and confirm that the previous verified digest keeps serving. |
| 3 | Provide a shared, immutable artifact cache with private scratch directories leased by the same runner. Include the target triple, compiler, profile, source inputs, relevant features, and flags in the cache identity. Allocate scratch on a suitable local volume, reserve space, and reclaim expired leases. | Repeat one request unchanged and confirm artifact reuse. Verify that native and WASM results cannot collide and that reclaiming a lease leaves active builds intact. |
| 4 | Turn the FEM authoring audit into an executable schema-driven capability matrix. Record each action's implementation, supported inspector edit, target scope, history behavior, and independent oracle or invariant. Use the same small fixtures for both dimensions and keep larger numerical cases in a separate suite. | Deleting an inspector binding or omitting a command implementation produces a named failing row. One row can run by itself from the repository command and emits the same logical verdict as the complete suite. |
| 5 | Introduce framework contract sentinels for short cross-crate paths. Prioritize native decode ownership, projection reservation and retirement, mounted effects, and replication exports. Generate the checks from existing declarations where possible and run them against affected dependents. | A missing constructor value or required export fails in a focused dependent check before the full FEM build starts. The failure identifies the missing contract and links to the declaring owner. |

Track median and 95th-percentile feedback time, queue delay, first-diagnostic latency, compile time, stage time, cache-hit rate, and the time between source receipt and browser promotion. Track those phases separately so a faster compiler does not hide a stalled runner or slow stage.

The earlier analysis includes resource attribution, scaling laws, and build-lane sizing. [Development speed notes from December 15](./progress-and-dev-speed-2026-12-15.md)

## Keep interactive authoring tests independent of exporters

The locked WebAssembly dependency graph pulls the DWG document model into the FEM component through DWG Write, SEMIO Mesh Export, and FEM 2D IO. FEM 2D IO is also on the editor command and editor app paths. A normal FEM warm build compiled the DWG drawing, storage, and export crates along that route.

Split the export adapters from the FEM IO contracts and the authoring test entry points. Register each exporter in composition through the existing tool-independent interface, and keep the shipped composition and format conformance suites exercising all configured exports. A focused interaction Cargo target should depend on model, geometry, and UI interaction contracts so an unrelated exporter or reactor failure cannot block selection and command tests. Verify the change by comparing the locked dependency tree and measuring clean and incremental build times on the same host.

## Promote the browser runtime and component together

The subsequent browser smoke check exposed a second false-ready case. Both port URLs still returned HTTP 200 and the previous component digest. Their live Vite frontend had picked up channel version 26 and sent the required command marker to the staged version 25 component. The component rejected the extra byte, and both editors timed out before opening the demo. Treat the frontend runtime, bridge, descriptor and guest as one promotion unit. Pin their immutable identities together, test the pair on a candidate origin, and switch the stable URLs only after the pair mounts and completes a command in both dimensions.

The channel pin also rebuilt store and plugin crates far outside the FEM editors. Split channel policy and negotiation from reusable wire and store types where their APIs permit. A channel number change should invalidate the owners that interpret it, the generated descriptor, and the mounted contract tests. Record which unaffected model and numerical targets reuse the cache after a pin change.

The Windows host had 177 GiB free on the build volume during the rebuild, with an average disk queue of 46, about 4 MB/s of writes, and CPU utilization near 45% in the same sample. Suspending the two lower-priority native builds let the browser-serving component advance. Have the runner allocate concurrency by physical cache volume and measured queue latency, with priority for interactive dev rebuilds. Preserve build caches across preemption so native checks can resume without repeating their completed crates.

The final component still spent more than 600 CPU seconds in one Rust compiler process after both editor crates built. The prototype browser build used size optimization and thin LTO. Run a fixed comparison of the prototype profile and an interactive profile without whole-component LTO. Measure both edit-to-browser time and browser load plus analysis speed. Keep release size and optimization checks on the release lane.

The first v26 guest finished in 38 minutes and 36 seconds. Its descriptor tool had been built against v25, so it rejected the guest before reading its package description. The rebuilt tool then uncovered invalid FEM notice declarations that Rust compilation had accepted. Run the existing native composition test that constructs the authored editor and viewer roster before the WASM link, and make the tool cache key include the channel and guest contract pins. The browser stage should obtain a verified matched tool and component from one request.

The no-LTO final component experiment reached the linker but failed to decode a WIT component-type custom section during componentization. An interactive profile needs a build and componentization test before it can replace the existing profile. Retain the working ThinLTO componentization path while measuring alternatives.

## Isolate WIT metadata ownership before disabling LTO

The no-LTO failure was inside `wit-component` metadata decoding, not an observed missing reactor export. The error names the `actor-with-all-of-its-exports-removed:encoded world` custom section and reports a Wasm magic number where a section was expected. In the locally installed `wit-bindgen-rust` 0.57.1 source, `emit_custom_section` explicitly explains that wasm-ld concatenates same-name custom sections; the generator emits each encoded world as a complete component payload. Concatenation of two such payloads is consistent with the reported magic number, but the failed core module was deleted by the wrapper, so neither the second header nor the source and count of copies were independently verified. ThinLTO succeeds on the observed path; that does not prove which earlier stage produced duplicate contributions.

The repository currently generates the actor world once in `🔌️plugin/🧬️schema/🦀️.rs`, included by the shared `semio-plugin-abi` crate, with `pub_export_macro: true` and `disable_custom_section_link_helpers: true`. `wit-bindgen` documents that library-based generation with link helpers disabled can break and that `type_section_suffix: "..."` distinguishes separate generation sites for the same world. The suffix is a supported option when there are genuinely distinct generation sites; applying one fixed suffix to a single site cannot distinguish repeated copies of that same generated static, so it is not an established repair for this failure.

Keep the working ThinLTO prototype for interactive promotion. For a durable faster profile, first preserve the failing uncomponentized core module in a ticket-generated location and inspect its custom-section names and payload boundaries with an independent WebAssembly parser. Trace each contributing object and ensure one owned actor binding/metadata source per component; if multiple separately generated worlds are intentional, give those sites distinct `type_section_suffix` values and merge the resulting valid metadata through `wit-component`. Evaluate a coherent whole-profile `lto = false` configuration only after the duplication is fixed; changing only the final crate flag is not an evidenced compatible profile. Alternatively compare ThinLTO at lower optimization or different codegen-unit counts, preserving the existing world and measuring edit-to-browser latency, output size and runtime.

Acceptance requires each retained `component-type` payload to parse independently, successful componentization and independent validation, and an exact comparison of canonical world imports, exports and signatures against the existing actor WIT. Run the v26 descriptor/channel check and browser open, command and FEM analysis smoke tests on the candidate before promotion. Measure clean and warm builds separately on the same host. No no-LTO rebuild, ABI equivalence test or performance comparison was performed in this audit.
After the declaration corrections, the canonical warm final component build took 11 minutes 55 seconds. Descriptor extraction for the matching guest took about 124 seconds. The managed stage failed while loading a host-capacity policy rejected at /attaches. The local stage reused the installed native transpiler and pure bundle helpers. Make the native tool path available through a local runner whose imports do not initialize fleet capacity policy.

The existing native composition test is a viable correctness gate, but it compiles and links the full editor and viewer runtime. The Windows test linker peaked above 13 GiB of resident memory during this check. Move descriptor assembly and validation into a small callable target with the same production entry point so declaration mistakes fail in seconds, then keep the full composition test as an integration gate.


## Give authoring tests their own build target

The 2D native command and inspector filters initially could not execute because their integration executables also compile unrelated support, analysis, window, and mesh fixtures. Those fixtures had stale payload constructors and snapshot ownership errors. Use a focused integration target per feature family with the existing fixture helpers, and run a manifest-wide contract job separately. Generate the action roster comparison from the authored registry. Keep a direct named fixture for each required argument and for refusal, undo, and replay behavior. Compiling a fixture with the same typed payload as its owner should make stale field names a small, local diagnostic.

Introduce reusable schema-driven inspector binding where the selected geometry and an explicit case are part of the command input. Have the framework build the case picker and its seeded form from the same fields as the palette. Preserve plugin ownership of the validation rules, labels, units, and durable mutation. In the FEM implementation, every ownership boundary now needs separate registration tests. A binding contract could check the host-only action, exact seed, and durable submitting action against the same portable row.

Run candidate probes on separate origins and promote the component only after both ports mount the user flow. Treat the promotion as a single operation across both routes. A build may pass compilation and still fail description, transpilation, accessibility selectors, or the actual command, so report each phase on a durable receipt and retain the prior serving digest until the new pair passes. Local fallback should follow the same stages automatically when the fleet reports zero ready workers.


## Give independent editor changes separate link boundaries

Both editors share one final component today. Once both editor crates had compiled, the inspector batch still spent over 16 minutes in the final component compiler while the native test lanes continued separately. Measure a plugin composition in which the 2D editor and 3D editor can rebuild and publish independently, with the shared wire contract and toolchain pinned. Compare one inspector-only edit and one shared model edit against the existing component. Record the time to the first mounted command and the total downloaded bytes in both dimensions. Keep a combined conformance run for interoperability.

For the stable development origin, resolve both editor routes through a single serving manifest. Publish that manifest with one atomic rename after the corresponding candidate digests pass their smoke checks. Keep component URLs digest-qualified and retain old artifacts for documents and worker sessions already using them. Exercise interrupted publication and simultaneous loads across a manifest change.


## Use production routing in command tests

A 2D mesh-size fixture sent the app command directly to the Model action dispatcher. The runtime correctly refused that address before command construction. The shell opens Mesh as an app Settings panel and resolves its controller binding to a command address. Test helpers now follow that production route. Give each test input a typed action or command address so an incorrect route becomes a fixture construction error. Verify panel binding, argument decoding, and mutation publication independently, then keep one mounted check that covers all three.

The native interaction cost test measured 27 host turns for Select All against a ceiling of 12. The single pick used no reserved turns. Add phase timings for selection topology reads, interaction-view preparation, rendered body invalidation, and final settlement so a failing budget identifies which phase grew. Keep the existing ceiling and measure both small and enlarged documents.

On the newly promoted component, native descriptor execution took about 127 seconds after a 35-minute 51-second build. Give the descriptor its own input fingerprint rooted in authored schemas, surface declarations, protocol versions, and the emitter toolchain. Evaluate generating the same canonical descriptor with a native declaration-only target and use a separate guest conformance check to verify identity and behavior. Metadata-identical geometry and solver edits should reuse the descriptor receipt.


## Reuse a verified native test artifact

The full 2D suites took about 13 and 14 minutes and passed 308 of 328 tests before the follow-up fixes. Running named tests from the already-linked artifact produced several targeted verdicts in seconds. A separate 3D scene test took about 25 minutes to build its feature-specific dependency graph before its single assertion ran. The 2D uniqueness mutation and original-receiving checks took about 5 minutes 30 seconds and 2 minutes 26 seconds on an already-used host. SQLite reconstruction admission took 29 minutes 46 seconds to compile its broader test target, then 0.02 seconds to execute the selected test. Separate reusable artifact verification from fixture execution in runner timing.

Have the runner report the compiled test executable, its source and feature identities, and its test roster. Allow repeated named tests to run against that exact artifact. Keep direct tests from competing with a compiler writing the same Windows executable. Use separate cache leases for independent feature graphs and adopt a development test profile with deliberately scoped debug-symbol generation. Measure the incremental improvement before changing the release profile.

## Confirm the critical path across multiple releases

Two successive warm feature builds took 35 minutes 51 seconds and 36 minutes 2 seconds. Descriptor extraction took about 127 and 126 seconds. Both stable editor pairs passed candidate smoke checks and stable rechecks. Use this repeatable baseline for architecture changes. Start with independent component link boundaries and descriptor reuse, then measure whether the time saved reaches developers through the staged release workflow. Request each smoke test’s component digest, selected command or feature, and wall time in the same receipt.

The third component cycle took 42 minutes 19 seconds, then about 136 seconds for descriptor extraction. Its final link started 13 minutes 35 seconds into the build. A native 2D editor-app-2 target took about 53 minutes to rebuild and execute two targeted assertions, both of which passed in 1.66 seconds. The exact linked window-reset and picker tests could then run in 3.29 and 0.72 seconds. This separates artifact availability, test execution, and mounted readiness as three costs to optimize.

## Record source capture for framework consumers

An incremental native build captured the earlier terminology and interaction crates, then read the updated panel on the shared worktree. The symbols were present when inspected after the failure. A new compile was still necessary. Have the build runner pin an input manifest for each compile and receipt, including crate source digests, features, lockfile, toolchain, and build profile. Materialize changed inputs in a content-addressed build cache outside the replica. Let downstream tasks compare observed receipts and resume from still-valid compiled dependencies. Pair this with a generated action-binding test that checks command declaration, retained registry, dispatcher, translation keys, and mounted route from a shared fixture before linking the full guest.

The 2D App 2 artifact subsequently ran 194 tests in about 13 minutes and reported a single failure in a test adapter that required success even for a correctly refused mutation. Keep the explicit structured refusal and unchanged-document check in the portable law. Report assertion time separately from queue, compile, and link time.

## Make mounted tests aware of virtualized rows

The 3D Section command published a count increment in 473 ms. The original smoke flow still reported a missing row because its generic wheel helper stopped before the trailing materialized window. The actual trailing spacer carries the geometry needed to bring the new row into the viewport. Targeting it made the complete 3D section lifecycle pass, including the member-reference refusal and exact Undo.

Extend the shared test harness with one virtual-row lookup that takes a panel, logical group and stable row identity. Report the group total, served offset and length, actual scroll owner and requested range when the row cannot mount. Tie readiness to the projected row and its distinct ID. A regression should append to the final group of a deliberately small viewport, mount and select the new row, then repeat after Undo. Keep the helper on the public rendering path so it exercises real window requests.

[Mounted section lifecycle](./fem-section-lifecycle-smoke.ts)

The fourth browser guest took 69 minutes 9 seconds before descriptor extraction. Its final compiler invocation spent roughly 33 minutes including the platform link. The descriptor execution itself took about 144 seconds. Record the source inputs captured by that job as well as native-lane disk and CPU contention. A separate interaction-library check already verifies many canvas tool changes while the combined guest is building.

## Measure the underlying view effect

A screenshot hash disagreed after a 3D reset even when the rendered projection and view matrices matched their initial values to floating-point tolerance. Whole-screen pixels mix the behavior under test with chrome, cursor state, and presentation details. A browser matrix should capture the geometry, command admission and exact window target, the committed configuration, and the renderer’s camera at independent points. Its failure receipt should identify which transition is missing.

The 2D and 3D camera fixes ran against the existing isolated guest after the browser renderer hot-reloaded. A short renderer lane with a mounted surface, actual guest receipt and exact mutation scenario verified the fix while the next immutable component was compiling. Keep renderer and component provenance in the same verification receipt while allowing renderer-only edits to reuse the existing guest.

## Schedule mounted browsers by cold-start capacity

Several isolated Chromium runs timed out opening the demo when started together, although both origins served the expected receipt. The same stable guest passed both dimensions’ opening lifecycle when run sequentially. Give the local runner a bounded cold-start lane and record navigation, guest instantiation, demo-open and first-action latency separately. Keep the candidate serving while validation runs and group related browser tests where they can reset their documents deterministically. Compare single- and dual-browser runs before changing the lane limit.

## Assert acknowledgement across edits from different surfaces

The typed solver edit reached the guest, committed the exact f64 and emitted the correct Results patch, yet the input displayed a previous value. Separate tests of palette admission and field editing would both miss this. Add shared renderer contract vectors that enter a numeric value, acknowledge it using a different decimal spelling, publish an external edit to the same target, and then verify the visible value and draft state. Use an exact numeric oracle for editable quantities and preserve locale-specific presentation separately. Include bounded, correlated guest trace capture by command and surface revision in the normal test path. The current unfiltered diagnostic run recorded more than 100,000 calls across a short workflow.

## Detect mismatched dependency generations before final component assembly

A staged 3D surface producer referenced writer methods added earlier in the same live development wave. The full WebAssembly invocation had already captured an older scene crate, then reached the newer dependent source and reported ten missing methods. A fresh focused check using the exact Hub target and profile passed after both sides were visible. Encode the dependency artifact's source manifest in the compile receipt and reject a mixed cut before an expensive component build continues. When a shared source edit invalidates a dependent, procure both from the same immutable manifest. Keep the failed diagnostic stream available by request ID to avoid reproducing an expensive failure merely to recover truncated output.

Resolve the owner workspace from the selected package's manifest and verify the corresponding lock before dispatch. The first restart used the root lock and then discovered the FEM component belongs to the separate Hub workspace. Native follow-up is easier when the runner can export the exact manifest directory and fixture environment for a reusable linked test binary.

## Measure the compiler critical path before raising worker counts

A sample during this iteration showed 11% CPU load on 16 logical CPUs and about 36 GiB memory free during a two-slot WASM build. Multiple centered browser checks, target cache locks, and opaque runner fallback make machine utilization a poor proxy for completed work. Have the scheduler report the time each job spent ready, queued, compiling, linking, staging and waiting for a shared artifact. Pilot a higher compiler slot count on a separate reproducible request, then retain it only when wall time and peak memory improve across native and WASM workloads. Choose writable cache leases per target and keep validated results immutable.

The full FEM authoring candidate currently rebuilt unrelated Hub dependency crates after the exact FEM producer checked successfully. Measure that fan-out and build a lean authoring fixture component using the same real guest ABI, FEM dispatch and renderer. Run the fixture for field, lane, and projection changes. Keep the integrated Hub component as the promotion gate. Include the same portable capability cases in both levels so the quick path detects interaction regressions while the integration build is still linking.

## Test viewport commands from semantic targets

The 2D numeric transform commands passed independent endpoint checks for translation, rotation, scaling and history. The canvas scale row still failed despite a screenshot effect and new history entries. A matrix that identifies handles by screenshot differences can measure an unrelated effect. Give the test harness a typed query for the mounted handle, its view-scoped geometry and device point. Use a real pointer sequence and check the returned gesture identity, committed node coordinates, and exactly one history entry. Reuse the same neutral values for command and pointer tests and keep screenshots as supplementary evidence.

## Share one capability contract across the editor

Declare each authorable entity and operation once with its domain field types, exact argument bounds, lifecycle effects and owning scope. Generate or check command arguments, widgets, translated labels, utilities and Inspector projections against this declaration. Have a portable matrix assert create, edit, delete, same-ID Undo and Redo, plus the first visible acknowledgement for every declared surface. The seventh FEM candidate fixed seven count controls whose rendered range had drifted from their persisted representation. The same contract would expose missing Tool registrations and uneditable features before a full browser build.

## Window editable collections using the actual surface budget

Give retained UI panels a reusable indexed viewport that can budget each materialized form subtree against the real node and item counts after fixed controls are accounted for. Exercise keyboard reachability, mutation at the last logical row, and restoration from History on fixtures larger than the first viewport. Report actual resource counters with the surface and owning revision when a projection is refused. The FEM Mesh panel exceeded its 128-node grant because estimates omitted controls from the rendered tree. Counting actual rows protects small models today. Indexed windows are required for growing collections.

## Give explicit tool starts the same authority as automatic runs

Bind the original artifact, base revision, snapshot-read custody and cancellation identity at admission. Expose a shared handle that an explicit Tool and automatic reconciliation can use to observe one admitted worker with the same result lineage. This removes duplicate expensive work and lets test harnesses validate both entry points against the same solver and cancellation outcomes. [FEM ToolRun audit](./fem-tool-run-authority-follow-up.md)

## Gate launcher changes before all commands depend on them

Run the shipped-policy schema test and verify the live import closure as independent read-only checks on every policy or runner surface edit. Report the exact removed property or missing export and the stored generation currently executing. The live launcher initially rejected the stale `hostCapacity.attaches` field. The policy test independently reproduced the failure, and both checks passed after the property was removed. The next live seal then reported two missing disk-watermark exports. A narrow, fast check with a stable-generation fallback would show both when their source changes, before they block normal tool startup.

## Check that development previews mount on every shared frontend change

Probe each preview in fresh Chromium contexts and report the first fatal module error before waiting for a model viewport. Check both package and aggregate entry points against their current source exports. In this iteration HTTP returned 200 while stale actor exports and a missing router acquisition method prevented the editor from starting. A real mount probe reproduced the problem in under four seconds and verified both previews after repair. Keep a second capability smoke that performs a visible edit after mount.

## Keep recoverable source revisions in the shared replica

During the FEM check, the shared tree lost source files for a planar topology validator, three window reset modules, and the World3d mesh record owner while active consumers still referenced them. The topology and window reset sources could be recovered from earlier tool output. The mesh record owner was only partially visible there. A replay of an older Cargo check also found direct fingerprint matches while its transitive Rust metadata had been replaced.

Have the replica retain the actual bytes of every observed file revision, including new files before they reach the archivist. Record removals against a source generation and make exact recovery a normal repo operation. Pin builds to matching source and transitive artifact receipts and retain those artifacts until the dependent job lease ends. Test this by removing an unarchived source file during a check in a disposable replica. The check should continue against its sealed source and a separate inspection should recover the precise removed bytes. Then rebuild a shared dependency and verify that the older job can still read its matching transitive metadata.
