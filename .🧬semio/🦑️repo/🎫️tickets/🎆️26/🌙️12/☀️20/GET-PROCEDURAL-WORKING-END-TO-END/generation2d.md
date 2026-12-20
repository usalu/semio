# Generation 2D

The TypeScript artifact project named inputs incorrectly referenced generation3d. They now reference generation2d, so edits to its sources invalidate dependent cached targets.

The Rust and TypeScript package tests and mount/edit browser journey tests were requested through repo; package commands reached graph planning but lacked host memory; the browser journeys also waited for capacity. All three requests were cancelled without a test result.

## Preview retirement inspection

`🧵️preview-eval/⏯️tool-run/🦀️.rs` schedules cancellation in `close_step` after marking the job released. `terminal_is_empty` and `close_demands` do not inspect either session’s cancellation cursor; `close_demands` can advertise no work after release while cancellation remains pending. The close path also clears the job identity before the fallible cancellation calls and treats every owner error other than busy as a successful release. These are source-level hazards; no host lifecycle reproduction or fix has been verified. The existing cancellation test checks the scheduling gate, not job close and retirement.

The 2D job now retains a close phase until both session cancellations have drained, publishes the next session retirement demand to the scheduler, and retains job ownership until cancellation admission succeeds. Busy owner access retries; other owner faults are surfaced. A focused Rust regression exercises pending demand for each target; full job lifecycle remains to be verified.

The close step reports the cancellation step’s exact progress rather than the cumulative turn ledger. The focused `repo test-rust` request fetched missing locked crates and is queued for cargo memory; no pass or fail is available.

A source consistency check confirms both targets are covered by the demand regression and the close path propagates the step receipt. The Rust execution remains queued for host capacity; this source check does not establish that it compiles or passes.

## Mounted geometry inspection

The editor edit and generate previews consume live flow evaluation and map evaluated drawing handles to canvas layers. The viewer preview instead renders fixed schematic widget boxes; its source explicitly says it has no live flow evaluation session. Thus viewer geometry is not implemented and the catalog-to-viewer geometry objective remains open. This inspection did not establish a safe local fix or run a mounted browser test.

The 3D viewer provides the relevant architecture: chunked cancellable command work, its own evaluation session, transient publication, and tick/resolve/cancellation routes. The 2D viewer has none of these (Noop and NoTransient). Its implementation requires that lifecycle and native/browser verification; synchronous evaluation in render would not work in guest builds without linked operators and would block repaint. No 2D viewer production change was made.

A pure `render_evaluation` entry now projects published drawing geometry and a regression exercises a canonical rectangle. It is not connected to the viewer runtime yet: session ownership, bounded tick/resolve routing, transient publication and close must be implemented before mounted geometry works. `repo test-rust` was started for the regression (session 55508), result pending.

Portable rectangle projection dropped the decoded solid fill, making fill-only drawings invisible in mounted previews. The 2D text IO projection now emits its solid color; the viewer projection regression asserts the fill as well as geometry. The test remains pending.

The neutral preview crate now contains a two-session instance owner with bounded close and immutable document-evaluation access. An unreferenced viewer flow-eval module declares the three command payloads and preliminary run hooks; retained command work, factory and decoding are not yet implemented. The neutral-owner Rust test could not reserve a compiler lane and was cancelled; the viewer test is still queued. No mounted viewer result exists.

Viewer flow work draft now implements tick dispatch, response donation and bounded receiver close, contribution invalidation, roster checks and UI scope. Pending/run hooks use document generation, canonical revision and provisional generation instead of serializing the document. Factory and root wiring are being completed in parallel. No build or mounted verification has run; the retained work remains unverified.

Viewer root now wires the neutral session owner and preview run; the retained factory and command decoder were added in parallel. The flow command work routes tick, original reply and contribution invalidation, with bounded receiver retirement and addressed roster checks. This is uncompiled and no mounted test has run. The two queued test requests were cancelled after memory/lane admission did not become available.

Mounted viewer integration law added at `✏️s/🧑‍💻dev/🧩️composition/🧪️tests/🖼️generation2d-mounted-viewer/🦀️.rs`, registered in composition Cargo. It invokes the actual Draw extension, checks rendered demo dimensions against the shared SVG fixture (whose Ajv oracle independently validates the fixture), and closes both mounted viewer and Draw resources. Native repo test was started; result pending.

The mounted viewer law uses the existing 30×10 demo SVG fixture and the same registered Draw actor as the editor law. Its sibling TypeScript oracle now parses the initial rectangle with Saxes and checks the same path coordinates; `repo test-file` is waiting for capacity. The native test reached Cargo setup and is waiting for memory; neither result is available. `repo test-rust` refreshed composition Cargo.lock after adding the viewer dependency.

Mounted viewer test source review found no definite interface mismatch; no test change was made. Browser inventory contained no browser surface. Existing journey roles identify the demo combobox and viewer-role button; `Canvas2dHost` exposes `data-surface-id="generation2d.view.preview"`, but this establishes mount only. Geometry is painted by WasmCanvas and is not exposed as a DOM layer count, so actual visual geometry requires screenshot/pixel evidence or inspection of the scene publication.

Native run `20261220T015729327Z-96922-47u2qn` is waiting for cargo memory; TypeScript run `20261220T020218216Z-3231-oa0n2a` is preparing a source snapshot. Neither has a pass/fail result.

The canvas renderer emits a plain `<canvas>` and the host exposes `data-surface-id` only; no evaluated layer or geometry content appears in the accessibility tree. The TypeScript run sealed snapshot `02158e29f2d0` and now waits for a 2048 MB reservation.

The abandoned exact cancellation regression process chain 45795 → 45802 → 49795 was identified by its full command, terminated on request, and verified absent. The redundant TypeScript run `20261220T020218216Z-3231-oa0n2a` was cancelled (exit 130). Mounted viewer run `20261220T015729327Z-96922-47u2qn` remains queued for Cargo capacity.

Read-only compile audit: `with_original_mut` returns `Result<Option<R>, OriginalTurnFailure>`; the fault, resolve, tick and contribution branches use the expected nested option/result shapes, and `Fault`/`ValueError` conversions and referenced direct dependencies are visible. A proven retained accounting issue remains in contribution invalidation: its adapter discards the returned `RetainedCloneProgress` and the caller discards the performed-work count from `with_original_effect`; both must be charged to the original turn. Mounted viewer run `20261220T015729327Z-96922-47u2qn` remains queued for Cargo capacity.

Editor contribution invalidation now registers once in a separate turn, quotes and invalidates each retained session independently, debits the returned original work and retained progress, and preserves cursor/change state across waits. Each changed target immediately forgets its evaluated digest, so a later pending-effects poll rearms it even if the command is cancelled between session turns. A shared JSON retry fixture has Rust and Ajv TypeScript consumers; the TypeScript oracle passed (1 test, 7 assertions). Nightly parse-only checks passed for all touched Rust sources; no Rust type-check or execution has run.

## PDF test dependency and locks

The PDF export package is an explicit member of the standalone generation2d Cargo workspace. Its workspace lock already contains `lopdf 0.44.0` and includes `lopdf` in that member’s dependency row. The root and ✏️s workspaces exclude the plugin workspace; the hub and development composition locks include PDF export only as an external dependency, without its dev dependencies. No root, ✏️s, or hub lock regeneration is needed for this dev dependency. An offline failure with an already resolved lock can be addressed by fetching the locked workspace dependencies: `repo cargo --store=shared --configuration=prototype -- fetch --locked --manifest-path '✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.toml'`. No fetch or lock regeneration was started by this audit.

The neutral viewer owner and editor owner previously dropped terminal `Box<FlowEvalSession>` values without quoting or reporting their backing release. Both now keep session close and box release on separate turns, require and report `size_of::<FlowEvalSession>()` release bytes, and retain the box on a denied grant. A focused neutral-owner law covers denied and funded releases. Nightly parse-only checks passed; no native type-check or execution has completed. The old mounted viewer test run exited 130 after its capacity wait.


## Native recovery loan API repair

The native decoder still destructured the now-opaque `NativeRecoveryLoan` as its former public enum, blocking viewer and descriptor compilation. `finish_recovery` now calls the loan’s existing `finish` method, preserving typed value and retirement settlement. The record reservation, schema variant, and existing retirement test use its lowercase `value` and `retirement` constructors. The existing receipt regression remains the behavioral law; no compatibility API was introduced.

Rust nightly parser-only checks passed for all four changed files (runs 20261220T040342691Z-23573-99uuoe, 20261220T040342691Z-23574-1vv0a9, 20261220T040342690Z-23572-dcxgkk, 20261220T040344229Z-23575-x9271a). Parsing does not establish type correctness or execute the law; the parent is rerunning the warm native compilation.

The existing receipt law now exercises both typed branches via `finish_recovery`, retaining its assertions on exact work and separate failure custody. After the retirement-branch change, parser-only run 20261220T040409822Z-24145-b3lmsb passed; the behavioral law still needs execution.

Warm replay 20261220T040430599Z-23734-datypu exposed E0308 in the initial dispatch: the retirement control is a wrapper, whereas the loan requires the original decode control. The dispatch now explicitly reborrows `self.original`, matching both pre-existing typed settlement methods. Parser-only run 20261220T040949477Z-31561-t6w0bo passed; native type-check and law execution remain pending.


## Job receiving operation repair

Descriptor run 20261220T041014046Z-31654-fti07b reported three E0599 errors: missing `ReceiveWithWorkValue`, `ReceiveValue`, and `ReceiveObserved`. Restored typed operations with output placement accounting, routed them through the native receiving executor, and staged observed Source progress and work with callback failures retained separately. The existing observer confirms only when the enclosing outcome settles without refusal. Added a typed-placement classification test; existing language-neutral Source-refusal and receipt fixtures continue to exercise confirmation rules.

Parser-only checks passed for the two changed files, runs 20261220T051416852Z-36494-5r5158 and 20261220T051416831Z-36495-z8ep2h. These checks do not type-check or execute the tests; the parent is running warm native compilation.


## Mounted viewer law audit

Reviewed the current mounted viewer law against viewer pending effects, typed and extension settlement, Draw resource lifecycle, declaration keys, shared geometry fixture, and rectangle scene conversion. The settlement and resource close sequence mirrors the sibling mounted SVG law; the declared preview window and body keys match, and the fixture’s initial 30 × 10 rectangle maps to the five-segment rectangle path. No definite test source mismatch was found. This source review does not establish runtime success or type correctness; the native run remains pending.


## Procedural recovery API audit

Searched Procedural Rust sources, composition tests, and Hub tests, testing, and integration harness for the recent stale retirement-control namespace and uppercase opaque recovery-loan variants. The three Procedural control references use the current `semio_framework_value_native_decoding_loan` crate, and no uppercase loan variants were found. No matching references were present in the scoped Hub and composition tests. No production edits were warranted; this textual check is not a compilation.


## Viewer compile-risk audit

Reviewed the 2D viewer contribution, flow work, typed command, and factory against current framework signatures and direct Cargo dependencies. Owner access, retained effects, flow session invalidation, command-work methods, factory registration contracts, and DSL projection have matching declarations. No definite mismatch was found and no app source was edited; this read-only audit does not replace compilation of frozen cut 70a56c87cfe7.


## Hub native guest law restoration

Restored the boot deadline and idle-turn test sources to the shared retained `Guest`: open and acknowledgements retain event custody, and cleanup retires the instance and fixture host. The idle laws arm the real 2D demo and 3D Box Fillet preview before requiring eight settled turns and measuring 512 subsequent turns. They count actual turn status, retain diagnostic source counts, check no outputs and at most one page of heap growth, and preserve the unacknowledged receipt growth law.

Nightly parser-only checks passed (runs 20261220T070551523Z-72007-3fedcv and 20261220T070551523Z-72008-y1ejih). The tests were not compiled or executed; the parent is coordinating native builds.


## Mutation input visibility compiler repair

Native run 20261220T082625271Z-32981-789w0z reported six E0063 errors from `MutationLeaf` expansion: the generator omitted the recently added `shows_inputs` field. Both the live generator and sealed component snapshot 49057d1cb8cd had the omission. The authoritative derive now emits the compiler’s actual visibility flag, preserving empty/visible semantics and the compiler’s conservative refusal default; no consumers or sealed snapshots were changed.

A focused derive regression compiles neutral JSON vectors and checks the emitted field via syn’s syntax tree, including valid empty and visible schemas and malformed refusal. Ajv independently validated the three schemas’ validity classifications (run 20261220T094147676Z-90696-hahhe1); Rust 2021 parser-only check passed (20261220T094147693Z-90695-muty9y). The Rust regression and type checking have not been executed.


## Native build import preflight

Compared current native-build/admission files to sealed source cut 49057d1cb8cd: two admission/scheduler files changed and generated-owner compiler check was added. A read-only static scan followed relative imports two levels from those files (59 files) and found only the already-assigned missing scheduler capture module. A named-export scan of 54 TS files found no additional unresolved named imports at that instant. Scheduler index exports are being repaired by another owner. This bounded scan does not cover dynamic imports, deeper transitive modules, TypeScript type correctness or runtime behavior. No source was edited and no build started.


## Mounted viewer build setup preflight

The live composition package is `semio-s-composition-laws`; its manifest explicitly registers `generation2d-mounted-viewer` and directly depends on the viewer, Draw extension, framework job, plugin testkit and UI locale. Its own Cargo.lock includes the composition package and viewer dependency. Current fixture calls match the inspected Draw extension and fixture caller/lifecycle signatures, and extension uninstall uses the manifest id. No additional definite source mismatch was found.

A read-only g1-m04 sample returned the same viewer root SHA as live but reported the mounted test source missing and had an older composition manifest without that test target. Remote execution on that peer cannot validate the current target until source replication catches up. No Cargo build or test was started, and this inspection is not a typecheck or runtime verdict.


## Ready fleet mounted-viewer preflight

Read-only peer samples g1-m03 and g1-m17 both reported the mounted viewer test missing and composition manifest SHA-256 `4752b9457e68c8b9397cc9fb03855491f60367f88bbc7a161ac63be43709af06`, while live is `f842c394cca95c4c560cc7c524c8748e65f9e87556e8f112bd572cc0405d4b08`. Their composition Cargo.lock hashes were respectively `6bcf75fbc16d6094cd65dab954a7b5f1628606984dd838af3c6932289bf5e5a4` and `ee2692a0357fabd37ac910b21cce6bb98bb7d71d87edc4bdc74814e110c50d5b`; live is `1da4676410abc6ccd884a08af81c349131997360ea208b4b01bc16cd8af0903e`. Both peers matched the live rectangle fixture (`cdf9f9d715896f601a22ef621a0b4654429d3550b22b84be4ac2c160ad7616ee`) and viewer root (`fd5f9677900b81a4f71206d3ace5f533f570d44d2e8fdba09eab4a5da120f15e`). Neither sampled checkout had the current test target at the instant read.

The fleet operation catalog allows `run` with exactly one task word and `test-file` with suite-owned paths; it explicitly excludes `test-rust` (see `🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/exact-rust-authority.test.ts`). The composition project declares generic `:test` and `:test-generation2d` (example-export), but no exact mounted-viewer target. No supported exact Rust test run on a named peer was established; a dedicated declared target or the local exact `repo test-rust` route is required, after sources match. No build was started.


## Composition 2D project target

`@semio-tech/s-composition-laws-rs:test-generation2d` now selects the supported `generation2d` family. Its law inventory contains exactly the existing example-export law and the mounted-viewer law, so the normal entry point runs each as its own exact Cargo test. The ownership inventory now permits no `previousPath` for newly authored laws; existing relocation checks still run when that field is present. The example-export source digest had already drifted from its inventory value; the current law and matching sealed-cut bytes were inspected before refreshing that digest.

The new selection regression first failed on the omitted viewer law and then passed (run 20261220T102238363Z-34463-wni4x7). The actual 2D ownership preflight, including independently parsed Bun and @iarna TOML and source digest/target checks, passed and listed both exact laws (20261220T102234737Z-34388-cac7ib). No native Cargo test was started.


## Browser viewer geometry source audit

The bilingual examples matrix selects Demo, switches by the stable viewer role id, retries the `demo-rectangle` verifier, and returns to the editor. The authored Demo places a black one-unit stroke at x=0, y=0, height 10, with its width wired to the slider’s value 30; the raw slider label is `Width` in the document. Viewer render reads the instance’s published evaluation, projects it under surface `generation2d.view.preview`, and declares camera (0,0,1). `Canvas2dHost` exposes that surface id and `JsonLayersCanvasSession` uses an actual 2D context, translating the origin to the center and scaling by device pixel ratio. The verifier’s four edge comparisons are consistent with that transform and the shared 30×10 fixture. Existing synthetic Chromium oracle evidence is documented in verification.md. No source-level mismatch was established; this audit cannot establish that the real async route publishes in time, that role switching succeeds, or that pixels appear in either locale. The browser remains unrun.


## Mounted fixture effect custody

The mounted viewer law uses `new_app_with_registry` and `INTERACTIVE_COMPONENT`, not the changed `PluginRuntime::new` API. A source audit found its host driver discarded `InvocationResult.requested_effects` from both action and command dispatch; those returned effects now enter the same queue as pending and typed-operation effects. The law inventory digest was refreshed for the changed source.

Rust parser-only run 20261220T102639298Z-39500-ibya29, the two-parser ownership preflight 20261220T102639295Z-39502-0ykrb3, and the 2D target selection regression 20261220T102639295Z-39501-3itg4g passed. The native law still requires compilation and execution.


## Mounted test target restored after live drift

Managed native run 20261220T103319638Z-45589-zjia8q failed because Cargo could not find `generation2d-mounted-viewer`. The live composition manifest had again lost both its explicit `[[test]]` entry and direct viewer dev dependency; the test source and 2D inventory were still present. Reintroduced only the missing declarations after rereading the manifest.

Actual managed `repo cargo --store=shared --configuration=prototype -- metadata --locked --no-deps --format-version 1 --manifest-path .../composition/Cargo.toml` passed in run 20261220T103446597Z-47858-cqndjj; parsed metadata confirmed both intended targets and the viewer dev dependency (20261220T103453411Z-48014-hrexwp). The dual-parser ownership preflight and 2D selection test passed in 20261220T103504223Z-48205-ayrt55 and 20261220T103504244Z-48206-e7zrjt. The native tests themselves have not run.


## Latest mounted preflight

The live composition Cargo manifest still registers generation2d-mounted-viewer and generation2d-example-export, and its direct viewer, Draw, job and locale dependencies are present in its workspace lock. The geometry fixture still supplies the expected 30 by 10 dimensions. The mounted law retains requested effects and its current dispatch, operation settlement, extension invocation, render and close calls match the corresponding live public fixture signatures. No definite new mismatch was established by this source-only review; no compilation or runtime execution was performed.


## Current emitter and native test entry preflight

Emitter run 20261220T150109116Z-78485-8sbb7d remains running against frozen source 2b80427eb1ab; its output had no compiler errors at inspection. The frozen Flow eval-session provider SHA ce30f8a9fcd65dfa3d359becae9d89eddfa6fa142d82232a367a907febd9fc74 lacks tick_cold_with_paint_change while its 2D preview caller SHA 8fd3f4bc09bb6e67956f9744ab278063bac7945761bd2dfae1d45059eca36aa9 invokes it. The restored live provider SHA 6a9fbfecccc5c30d1cfa59d368549d6c57d6ee1fd7970356f07a6b371cfcf468 contains the method; the frozen cut cannot incorporate it and will fail at that caller if reached. Projection macro is present in both cut and live.

Composition Cargo manifest still registers the mounted viewer and example export tests, and its neutral inventory records the matching mounted viewer source hash. However the live :test-generation2d project target has reverted to the single example-export target, omitting mounted viewer. The earlier authored family selection was --test generation2d; restoration requires coordination. Hub manifest still declares boot_deadline, close_ladder and idle_turns and the native guest uses the interactive runtime, pending-event poll and current render call. The candidate exact Hub command remains repo --tool=semio run @semio-tech/procedural-plugin:test --source=snapshot -- --test boot_deadline --test close_ladder --test idle_turns, subject to prior unverified forwarding and custody caveats. No production changes or builds were made in this preflight.


The coordinator authorized restoring the single target selector. The existing metadata law reproduced the missing mounted viewer (20261220T151640539Z-946-nnwn6d), then passed after the project target was returned to --test generation2d (20261220T151651028Z-1288-c60doc; 1 test, 3 assertions). No native build was started.


The selector is expanded by composition TestScript, not passed to stock Cargo as a wildcard: it filters the law inventory by inTargetFamily, removes the family selector from common args, and runAdmittedExactCargoLawsV1 constructs one exact Cargo target per group. Executing the actual selection and argument builder without compiling (20261220T151742513Z-3278-c03nf9) produced --test generation2d-mounted-viewer and --test generation2d-example-export, each with its named exact law.


## 2D journey selection audit

Live 2D suite, matrix, examples verifier and mount/edit/export source matched frozen cut 2b80427eb1ab. The examples journey still verifies actual 30×10 canvas edges, viewer role and editor return with Width=30; the common runner declares English and German tests. No separate author/guest mode matrix is declared. Viewer FlowEvalResolve still routes through the original reply decoder and the fault work settles the window. No live browser execution was established.

An isolated Draw extension change selected only export and a Flow eval-session change selected no 2D journey (20261220T152124368Z-10571-v48lif). Added the two actual source-owner prefixes to examples touches, retaining concurrent suite edits. Real selector now returns examples plus export for Draw and examples for Flow (20261220T152201039Z-11529-s1ryg4). Repo suite parser and independent Ajv 2020 schema validation passed (20261220T152215438Z-11892-j1ppkn). The Generation3D agent owns the shared neutral selector regression.


## Restored shared rectangle law

Live mounted SVG test lost the Saxes-backed initial rectangle case; recovered the exact law and import from replica lost record 1797671312857-bce8da65f451 after verifying the remainder matched live. The neutral fixture still declares initial width 30 and height 10. Before repair the exact test filter matched zero cases (20261220T161556259Z-85858-grkxqr); afterward the standalone suite passed 4 tests and 9 assertions (20261220T161610315Z-86148-vhtovm). This is fixture geometry validation, not live browser evidence.


## Latest replica restoration

The mounted viewer Cargo target and dev dependency, its inventory row, example-export source digest and the optional previous-path ownership guard were lost in live replica state. Reintroduced only those known hunks. The two inventory hashes matched live source bytes and replica lost record 1797126675028-56ddd328512d. The prior 2D ownership preflight failed on the stale example digest (20261220T164731347Z-21255-osm206); after restoration it passed (20261220T164939383Z-23800-cosoqm). The family selection law passed (20261220T164939283Z-23803-p5gzi1), and an independent TOML/lock inspection confirmed target, direct dependency and lock owner (20261220T164939303Z-23802-jt30r0).

The Flow cold paint-change native regression was also absent and was restored exactly from replica lost record 1797750822023-d5fa2129b246. Rust parser-only check passed 20261220T164939316Z-23801-cyd5eh; the native law remains unexecuted. Viewer command routes, Flow method and the Saxes rectangle law remained present at the preflight.
