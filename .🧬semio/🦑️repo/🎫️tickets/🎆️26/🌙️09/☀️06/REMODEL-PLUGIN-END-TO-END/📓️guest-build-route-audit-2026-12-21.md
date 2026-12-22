# Guest build route audit — 2026-12-21

The evidence does not establish that the current final link fails on a 16 GiB host. The unoptimized dev build exceeded the component encoder limit of 1,000,000 functions; a separate final-crate-only size-optimized attempt was terminated in code generation at 8,140 MB resident, over its 2,317 MB grant and under critical pressure. The full policy prototype build was cancelled before the final component; the subsequent latest-source retry never passed admission. Neither measures current policy thin-LTO peak nor proves the DWG-cut closure fits the host. A previous 128-codegen-unit dev retry instead ran out of disk in a DWG query cache. None establishes a current final linker failure.

The declared prototype component policy is size optimization, 16 codegen units, nonincremental, thin LTO, with debug assertions and overflow checks; the complete rendered selectors and locked restart command are in 📓️component-stack-2026-12-20.md. The 32 MiB component shadow stack is an independently measured lifecycle requirement and must not be reduced as a link-memory shortcut. Use the repository producer and authenticated compiler capture, managed capacity admission and its resource protections. A full producer run on a host with enough admitted memory and disk is necessary to measure the current peak; the earlier 8,140 MB partial result makes 1,895 MB an unsubstantiated final-codegen grant. Codegen unit changes, debug profiles, or disabled admission are not demonstrated supported workarounds.

The current locked wasm32-wasip2 dependency tree after the DWG feature cut has no DWG package and 208 distinct semio-s-artifact-stdio packages. Inverse cargo tree queries show: AVI is reached from Remodel video ingest; gltf-exports-graphql comes through the generic glTF model and the direct Hub glTF registration; GIF fixture-test packages enter the GIF aggregate through image import/export; LAS unit-test packages enter the LAS aggregate, directly registered by Hub and used by Remodel IO and mesh IO; Semio drawing enters through the mesh export PNG serializer. These are graph dependencies, not evidence that every package contributes to final wasm. Removal requires auditing declarations, media formats and public contracts; do not strip them merely to force a build.

No Remodel-named .wasm was found in the Hub tree, ticket generated tree, repository .cache, dist, or target on this machine. Historical browser acceptance reported a component hash and actual Jco/Chromium descriptor and standalone lifecycle tests, but those generated intermediates were removed and their source revision predates current changes. They are not a current deployable artifact.

The repository browser component producer consumes the original compiler capture and emits the browser module and matching receipt; a bare component or independent Jco output is not an activation receipt. Historical independent staging used Jco 1.39.0 with semio:framework/pure and semio:framework/host-async mapped to the repository host shim, then the ticket real descriptor and guest probes. It is diagnostic evidence only. Full acceptance remains repo run @semio-tech/remodel-js:browser-acceptance against the activated React host and Hub catalog; run only after the current component and matching receipt exist. See 📓️browser-acceptance-2026-11-21.md for precise historical commands and probe scope.

## Final component attempt and thread policy

The 2026-12-21 02:05 serial-requested prototype build reached the actual component and the host warden cancelled its unit at 4,773 MB, above the 4,096 MB final-link ceiling, with host pressure warning and 133.3 MB/s swap. It produced no accepted component. Cargo printed `-Zthreads=1 -Zno-parallel-backend -C link-arg=--threads=1`, followed by `-Z threads=0`; the trailing flag comes from the repository `.cargo/config.toml` WASI target rustflags. A live process observation in a subsequent no-LTO attempt confirmed the same ordering in actual rustc. The Cargo error alone is not sufficient to infer the post-wrapper command.

The unit-cache compiler core can rewrite thread arguments for shared units and append its learned-peak or host-pressure thread verdict after the original argv. Its key excludes the front-end thread count; the policy otherwise leaves the authored target flags unchanged. A final-unit-specific scheduler decision applied last is the relevant owner-level place to investigate preserving the warm dependency graph. Confirm that the actual final process traverses the policy wrapper and verify its live effective arguments; an explicitly empty wrapper or a failed policy lookup can leave the target default in force. Modifying target rustflags or encoded RUSTFLAGS applies to dependencies and can invalidate their Cargo fingerprints. A serial front end is not proof of fitting the memory ceiling; the prior kill and no-LTO fallback are distinct measurements, and no policy or resource protection should be disabled to claim success.

After the default-preserving generic mesh PNG feature cut, a new full Hub `cargo tree --locked` for wasm32-wasip2 succeeded and contained zero Semio drawing packages, including the PNG serializer. This graph observation is not a finished or verified component.

The subsequent canonical optimized run `20261221T023107145Z-34215-zzlcsb` used the native scheduler, and a live process observation confirmed `lto=thin`, one frontend thread, no parallel backend and one linker thread. Its final component was killed by the warden at 4,397 MB against the 4,096 MB final-unit ceiling, with 2,830 MB host availability, warning pressure and 75.72 MB/s swap. It exited 101 after 544,409 ms; there is no fresh fingerprint diagnostic from this killed run. The old retained 02:30 fingerprint belongs to the separate no-LTO failure below, not this run. The 64-codegen-unit final-only diagnostic `20261221T024208176Z-56442-7a30mc` then failed before compilation because `🌎️hub/Cargo.lock` needed an update under `--locked`; it provides no memory or artifact result.

The declared profile schema accepts component codegen-unit counts 1, 16 or 256 and the prototype selects 16; the existing per-package codegen override facility is native-release only. An explicit final-only `cargo rustc` codegen-unit override could retain dependency Cargo outputs while keeping thin LTO, but 32 or 64 is a diagnostic outside the currently declared profile, its actual peak is unknown, and it may alter output and codegen performance. The authored component shadow stack, memory maximum, function count checks and resource ceilings remain necessary. Before the subsequent direct-dependency edits, the last locked positive graph contained 825 distinct package names: 278 framework, 117 plugin, 99 OS, 54 Remodel artifact, 199 Stdio and two Hub packages. Counts represent compilation reachability, not retained code or a size measurement. The final cdylib invokes the framework export macro, which instantiates `PluginRuntime<RemodelApps>` over Editor and Viewer and emits the reactor, job, codec and descriptor exports; thin LTO processes that final closure. A structural carve must preserve those declared surfaces, their formats and the actor WIT contract.

After the Hub direct-dependency cleanup and offline lock refresh, final-only 64 codegen units with thin LTO was actually tested in `20261221T024304759Z-57251-l2mi8u`. It exited 101 after 265,318 ms when the warden stopped its unit at 4,524 MB above the unchanged 4,096 MB final ceiling; host availability was 2,989 MB, swap 152.87 MB/s and pressure warning. Its `-Ztime-passes` showed the monomorphization graph walk rising from 219 to 1,221 MB, partition reaching 1,306 MB, LLVM IR/codegen reaching 1,587 MB and the worker join at 945 MB before the late SIGTERM. These per-rustc measurements do not identify the later warden tree peak with a specific linker subphase. No component was produced and the experiment does not establish a viable 64-unit path.

The installed nightly `rust-lld -flavor wasm --help`, queried through the registered Rust tool, states `--thinlto-jobs` defaults to `--threads`, `--threads=1` disables multithreading, and section garbage collection is already enabled by default. Thus an extra `--thinlto-jobs=1` should be redundant when the linker actually receives `--threads=1`. The final rustc command carries `-C lto=thin` and no `-C linker-plugin-lto`; [the Rust compiler documentation](https://doc.rust-lang.org/stable/rustc/linker-plugin-lto.html) distinguishes the default rustc LTO path from explicitly deferred linker-plugin LTO. Do not assume the wasm-ld ThinLTO options govern this rustc-managed path. Deferring optimization to linker-plugin LTO changes the compilation boundary and is untested for this WIT component and its cached closure. No late-link flag has been shown to bring the component under the existing ceiling.

After the PNG-only typed-image boundary and offline lock refresh, a positive locked offline WASI tree contained 770 distinct package names: BMP, GIF, TIFF and DWG were absent; JPG and PNG remained. Canonical 16-codegen-unit run `20261221T025018819Z-65350-x6ar4b` still failed 101 after 260,124 ms: the warden stopped its unit at 4,401 MB against the 4,096 MB final ceiling, with 2,890 MB host availability, 91.81 MB/s swap and warning pressure. `-Ztime-passes` reported 1,205 MB after monomorphization, 1,620 MB during LLVM IR/codegen and 911 MB at worker join before the later tree-peak cancellation. It produced no accepted component; the subsequent Jco and browser probes were not run.

## Proposed split-link experiment

Pinned nightly `rustc -Z help` declares `no-link` and `link-only`: the latter consumes the `.rlink` created by the former. [Cargo's open split-link proposal](https://github.com/rust-lang/cargo/issues/9019) describes the object files plus `.rlink` handoff; Cargo does not itself expose this as a completed supported pipeline there. A repository source search found no implementation of these rustc phases. The similarly named build-script `link-only` assertion is unrelated. The 911 MB rustc observation is not the measured combined link tree, so this split is only a memory hypothesis.

A clean diagnostic belongs in the compiler/scheduler owner rather than a loose second command. For a first, tiny actual wasip2 component fixture, keep one authenticated final-unit operation and original storage/warden control; compile with the same pinned compiler, exact target flags, profile, stack override and fresh source/dependency capture plus final-only `-Z no-link`. Wait for rustc and its entire child tree to exit, then hold the generated `.rlink`, object files and referenced dependency paths under the same live custody and launch the same pinned rustc with `-Z link-only <exact.rlink>` through a distinct tracked final-unit child of that operation. Record separate process identities, start times, per-phase subtree RSS, completion, resource and cancellation evidence. Recheck source/toolchain/input identity and storage immediately before linking, reject altered or missing inputs, and propagate failure without a Cargo or browser success receipt. Compare the resulting component WIT and behavior with the ordinary unsplit fixture using the established independent component validator; test failures, cancellation, output publication, cleanup and concurrent work. Only then attempt the real target within the same 4,096 MB ceiling and normal admission. Do not mark the Cargo artifact or managed publication receipt complete merely because no-link wrote `.rlink`. The `.rlink` is nightly/version and path dependent, and the actual wasip2 componentizer compatibility and memory benefit are unverified.

The tiny scheduler split probe `20261221T025537309Z-73251-9r3qeo` completed both phases for `fn main() {}` as a wasip2 command component. An independently invoked unsplit compile with the same pinned scheduler, source, target, `bin` crate identity, size optimization, thin LTO and 16 codegen units, in a separate output directory, succeeded (`20261221T025821114Z-77068-sirxwa`). Both outputs were byte-identical: 393,558 bytes, SHA-256 `fd4093d5acff0bdff8bd019abce1d015ea403e22ede20ca9f752e83fa244ae23`. Registered Jco `wit` parsed both and showed the same `wasi:cli/run` world. This validates only the tiny command fixture, not the Remodel actor world, large-unit memory peak or managed publication.

The native admission parser returns no unit without `--crate-name`; target defaults to `host` and crate type to `lib` if absent. Its final-component serial policy detects explicit `--crate-type=cdylib` and wasm target. A bare `rustc -Zlink-only file.rlink` therefore does not identify the original final component to that parser. A controlled replay must preserve the original crate name, cdylib type and wasm target through the scheduler and verify actual warden attribution, in addition to the `.rlink` and input custody. The tiny bin probe does not establish that attribution for a cdylib.

Real `-Z no-link` run `20261221T025630445Z-74289-a8gyxv` completed exit 0 in 14 minutes 30 seconds and emitted a 4,376,341-byte `.rlink` in the ticket-local prototype build directory. This is compiler handoff, not a component or publication receipt. The link-only phase and its original final-unit warden attribution remain separately owned and unverified at this checkpoint.

The pinned LLVM `--help-hidden` exposes `--import-instr-limit` and `--inline-threshold` for optimization decisions. The pinned rustc `-C help` states that its older `-C inline-threshold` is removed and points to `-C llvm-args` instead. Neither is an authored component profile setting or a demonstrated memory bound; changing them could alter component size, function count, timing and optimization results. The remote action allowlist does not admit arbitrary `llvm-args`, and the interface-cache policy rejects `inline-threshold`. Any final-only diagnostic would require explicit owner policy and real component, WIT, behavior and memory measurements under the existing warden; these flags are not an established workaround.

## No-LTO diagnostic componentization failure

The final-crate `-C lto=off` diagnostic exited 101 in `wasm-component-ld`. Cargo short output omitted the detail, but its original fingerprint diagnostic in the component build directory retained rustc JSON. The nested cause was `failed to parse core wasm for componentization`: decoding `component-type:wit-bindgen:0.57.1:semio:framework@1.0.0:actor-with-all-of-its-exports-removed:encoded world` failed with `expected section, got wasm magic number (at offset 0x3bbf)`. It produced no accepted component.

The single in-tree producer of this world is `🔌️plugin/🧬️schema/🦀️.rs`, included by `🔌️plugin/🚪️io/🦀️.rs` as `wasip2`; its `wit_bindgen::generate!` uses `pub_export_macro: true`. The 0.57.1 generator source explicitly describes its imports-only world, its full export world, and why wasm-ld concatenating same-named sections is problematic. The observed magic at the decoding boundary is consistent with concatenation, but does not by itself identify two independent macro owners.

A read-only scan of the retained prototype WASI rlibs found the exact section name only in two builds of `semio-plugin-abi`; the failed linker command visibly includes hash `84985ec1baa9d1f2` once but explicitly omits some arguments, so it cannot prove the other hash was absent. The relevant archive member begins with LLVM bitcode magic. Retained failed final-crate objects do not contain the name. Both ABI builds embed an identical 15,295-byte imports-only component, SHA-256 `499b2c9be47006977f47ea2a76336e0fb1d5c29cff044ad3440d4ca7cb3174af`. Parsing its section lengths ends exactly at `0x3bbf`, where the componentizer reported another wasm magic: the linked section contains concatenated components. This scan does not inspect compiler-emitted bitcode materialization or the deleted linked intermediate, so it cannot establish where duplication occurred. The diagnostic applies `lto=off` only to the final crate while consuming thin-LTO-built dependencies, and a relation to that mixed mode remains unproven. A suffix on the one generate invocation would rename both copies if duplication occurs after generation, so must not be used without proving distinct producers. The canonical full thin-LTO build is an independent unresolved test.


## Production scheduler split-link integration audit

The existing compiler scheduler `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🦀️.rs` acquires the broker once in `scheduled` (1005–1027); it starts and observes one child (1029–1083), then issues one `done` (1088). The appropriate production seam is inside that acquired broker lifetime: run the bounded codegen with `-Zno-link`, reap and check it, then run `-Zlink-only` using the output `.rlink`, observing and reaping the second process under the same permit and cancellation/broker-loss guard. Keep the reservation through the transition. Emit a single successful `done` only after successful link and validation of the expected output; failed codegen must never start link. Aggregate CPU times, use maximum individual peak, and retain a common start/end; preserve metadata timing. The present `finished`, sampler, and stderr forwarder are per-child one-shot state, so create/join a fresh set for each child and ensure all forwarded diagnostics/artifact messages remain truthful.

`selected_main` expands response-file arguments for admission (1153), bounds compiler flags and retains response copies until `run_unit` returns (1161–1165). The parser currently records `--out-dir`, crate name and `-C extra-filename`, but not `-o` or explicit `--emit=link=PATH`; it recognizes only `.rs` as source. The observed full Cargo invocation uses `--out-dir …/9280f1988a040341/out`, crate `semio_hub_remodel_component`, no `-o` or extra suffix: no-link generated `semio_hub_remodel_component.rlink` there (4,376,341 bytes), then link-only generated `semio_hub_remodel_component.wasm`. The tiny explicit `-o …/p.wasm` generated `…/p.rlink`. Implement path derivation only for explicitly understood and uniquely owned output modes, with tests for both split/joined arguments and response files; reject ambiguous forms before modifying anything. Do not glob a shared directory or infer ownership from a pre-existing file. Derive and verify the actual input/output as compiler-owned paths; ensure stale intermediate cannot stand in for a failed phase. Cross-platform path limits and non-UTF8/response parsing need deliberate treatment.

The second compiler must receive the preserved intended target, crate identity and output/link configuration with the original source replaced by the owned `.rlink`; blindly appending another source or replaying all original flags risks ambiguous rustc inputs. Maintain the scheduler’s effective serial frontend/backend/linker options and exact compiler and profile; avoid passing a standalone link-only invocation through fresh unbound or untracked dispatch. `parse_unit` is based on the original owned source and verified identity; it does not recognize an `.rlink` as source. This split must not weaken owned-input verification or silently create a new unadmitted unit.

On interrupt, termination, broker loss, spawn error, phase failure or validation failure, stop/reap the active child using `admitted::run_observed`, join its forwarder and sampler, retain the broker through retirement, remove only this attempt’s owned intermediate/partial outputs and temporary response copies, return the actual non-success status, and never report success. Avoid deleting prior unrelated artifacts. Cover cancellation between phases, second spawn/link failure, stale output, response files, duplicate flags, owned identity, output ownership and success reporting with scheduler tests; separately compare split and ordinary tiny component bytes and validate real WIT, then exercise the genuine managed publication path. The historical independent split replay proves the compiler capability, not atomic production scheduling or a Hub receipt.


## Actual linked actor WIT

Registered Jco `wit` parsed the full genuine component successfully (run `20261221T031546866Z-26657-jira33`, exit 0), using the documented lightweight fallback after cancelling its pending 512 MiB managed request. The `root:component/root` world imports semio framework pure, types, capabilities, effects, ui, instance-lifetime and events version 1.0.0, plus WASI 0.2.12 interfaces; it exports `semio:framework/reactor`, `jobs`, `checkpoint`, `describe` and `codec`, all version 1.0.0. This verifies component structure, not managed Hub publication or browser behavior. Managed 4096 MiB transpile attempt `20261221T031224366Z-5047-oc1zbv` expired at the 180-second capacity deadline before starting; it has been requeued under normal admission.


## Actual Chrome guest picker and frame attempts

Registered Jco transpilation completed with exit 0 in `20261221T031739638Z-33879-p9k8i5`; staging completed in `20261221T031751832Z-34695-bth9og`. The 4 GiB managed request had timed out before launch, so the one fallback transpile used `SEMIO_HOST_CAPACITY=off` while the host warden remained enforcing. Chrome 157 was the installed browser; Playwright’s default Chromium shell was absent. The ticket-only probe was corrected to supply the real renderer stock succession callback and required ordinary instance-open purpose.

With those corrections the genuine split-linked component captured and acknowledged the editor lifetime, rendered one actual Frames patch, and acknowledged it. Initial window-scoped `importFrames` was refused because the action belongs to the app catalog. The app-scoped wildcard address was accepted past ownership preview but both picker (`20261221T032629657Z-57494-bqecrq`) and frame (`20261221T032706632Z-58948-2x2ry3`) reached the retained window projection refusal `original action window kind is foreign`, respectively after 539 and 750 turns. Neither yielded a picker request, completed command, or imported frame. Reports are `🗑️generated/browser-materialization-ecc84591/isolated-editor-picker.json` and `isolated-editor.json`; this is standalone guest evidence, not a Hub receipt.

The authored retained resolver now handles app wildcard `*` using the actual bound window kind in owned and shared view cases, while retaining literal-kind matching and downstream app/action validation. Neutral fixture cases cover wildcard and foreign kinds, with receipt-accounted Rust regression in the metadata law. Focused native execution and a rebuilt component remain pending.

The repository MCP `test-rust` attempt `20261221T033005511Z-65078-9pqwdv` failed before any compilation or test execution because the installed Cargo ingress contract is stale. A registered Cargo fallback test was queued with managed admission in `20261221T033317038Z-73213-gfi73u` and cancelled after 301 seconds without starting to avoid racing a peer’s source batch. The current neutral regression covers concrete and app-scope success, shared and unshared views, foreign concrete rejection and full-view comparison against serde_json; execution remains pending.

The ticket probe also has an unregistered-action journey that requires a real rejection, no action effect or frame, and unchanged document ops after a subsequent read. Its browser entry passed an external-import syntax build; it has not yet run against the newly rebuilt component.

After the peer source batch, the focused test was requeued as `20261221T033955421Z-88939-w8i9rg` with the existing ticket-local native target, one Cargo job and normal managed admission. It remained waiting over six minutes for the Hub and other live allocations; no compilation or test result was observed.


## Coherent LTO-mode follow-up

The full retained diagnostic linker message was rechecked: it shows one `semio-plugin-abi` archive, hash `84985ec1baa9d1f2`, and elides exactly 17 object files, not a general list of archive arguments. The other retained ABI archive, `c431607e6f09a8d0`, has the same Cargo profile and no features but different dependency fingerprints, and is absent from that visible command; each archive contains one copy of the exact imports-only custom-section name. These are consistent with successive build variants, not proof both variants were linked. The bytes after the first 15,295-byte component remain positive evidence of duplicate encoding, but the omitted objects and bitcode materialization prevent identifying its producer. A blanket type-section suffix on the single macro would rename both copies if duplication happens later and is not established as a fix.

The [Cargo profile documentation](https://doc.rust-lang.org/cargo/reference/profiles.html#lto) distinguishes `lto = false` (local ThinLTO across one crate’s codegen units when optimized and units exceed one) from `lto = "off"` (no LTO). The [rustc codegen documentation](https://doc.rust-lang.org/rustc/codegen-options/index.html#lto) distinguishes omitted `-C lto` (local thin) from explicit `-C lto=off` or `-C lto=false` (no LTO). Thus a fully coherent Cargo profile with `false` or `"off"` is materially different from the prior final-only no-LTO diagnostic that consumed linker-plugin-LTO dependencies. It would remove cross-crate ThinLTO and may reduce optimizer peak, but its WASI WIT uniqueness, function count, runtime behavior, compiler memory, full graph rebuild cost and normal producer compatibility are unmeasured; it is not shown equivalent to the declared thin-LTO component profile. The earlier coherent thin split did produce a parseable actor world, but its source graph predates the resolver fix and cannot stand in for a fresh component.


## PNG ZIP dependency cut

Removed ten unused inherited ZIP rows from PNG package manifests and the PNG workspace ZIP declaration; the source scan found no ZIP references outside those manifests, and the crate-tree generator reads external candidates from the original package manifest. PNG and deflate source and behavior are unchanged. PNG, Remodel artifact and Hub workspace lock refreshes succeeded offline in runs `20261221T035830391Z-57185-1vlsv8`, `20261221T035836932Z-57623-eqvjzt`, and `20261221T035845429Z-58052-gkjlrs`; all reported zero packages locked to newer versions. The positive locked offline WASI component tree `20261221T035906631Z-59360-d37mth` has 753 distinct package names, with no Stdio ZIP or XML packages. The previous observed graph had 770 names. PNG and `semio-s-artifact-stdio-deflate-zlib` remain reachable; positive inverse run `20261221T035925238Z-60543-3s0kvx` shows zlib → deflate → PNG → Remodel. Three workspace `repo limits` checks passed.

The full Hub lock still contains ZIP for other workspace owners. These are lockfile dependency rows, not claims that every owner is enabled in the Remodel component graph:

- `semio-hub-architect`
- `semio-hub-demonstrator`
- `semio-hub-energy`
- `semio-hub-forms`
- `semio-hub-sourcing`
- `semio-hub-stdio`
- `semio-hub-stdio-binary`
- `semio-hub-stdio-catalog`
- `semio-hub-stdio-mutation-bridge`
- `semio-hub-vcs`
- `semio-s-artifact-architect-program`
- `semio-s-artifact-architect-program-architect`
- `semio-s-artifact-architect-program-catalog`
- `semio-s-artifact-architect-program-config`
- `semio-s-artifact-architect-program-context-requirements`
- `semio-s-artifact-architect-program-inferences`
- `semio-s-artifact-architect-program-mut-any`
- `semio-s-artifact-architect-program-mutations`
- `semio-s-artifact-architect-program-panels`
- `semio-s-artifact-architect-program-presence`
- `semio-s-artifact-architect-program-program-structure`
- `semio-s-artifact-architect-program-registers`
- `semio-s-artifact-architect-program-schema`
- `semio-s-artifact-architect-program-snapshot`
- `semio-s-artifact-architect-program-tests`
- `semio-s-artifact-architect-program-tests-2`
- `semio-s-artifact-architect-program-tests-3`
- `semio-s-artifact-architect-program-tests-exchange`
- `semio-s-artifact-block-2d-io-read`
- `semio-s-artifact-block-2d-io-write`
- `semio-s-artifact-block-3d-io-read`
- `semio-s-artifact-block-3d-io-write`
- `semio-s-artifact-block-5d-io-read`
- `semio-s-artifact-block-5d-io-write`
- `semio-s-artifact-demonstrator-playground`
- `semio-s-artifact-demonstrator-playground-editor`
- `semio-s-artifact-demonstrator-playground-examples`
- `semio-s-artifact-demonstrator-playground-inferences`
- `semio-s-artifact-demonstrator-playground-schema`
- `semio-s-artifact-energy-model-export`
- `semio-s-artifact-energy-model-import`
- `semio-s-artifact-forms-forms`
- `semio-s-artifact-forms-forms-archive-codecs`
- `semio-s-artifact-forms-forms-commands`
- `semio-s-artifact-forms-forms-config`
- `semio-s-artifact-forms-forms-config-tests`
- `semio-s-artifact-forms-forms-definition`
- `semio-s-artifact-forms-forms-forms`
- `semio-s-artifact-forms-forms-inferences`
- `semio-s-artifact-forms-forms-mutations`
- `semio-s-artifact-forms-forms-questions`
- `semio-s-artifact-forms-forms-schema`
- `semio-s-artifact-forms-forms-snapshot`
- `semio-s-artifact-forms-forms-terminology-tests`
- `semio-s-artifact-forms-forms-tests`
- `semio-s-artifact-forms-forms-tests-2`
- `semio-s-artifact-forms-forms-tests-3`
- `semio-s-artifact-layout-layout-io`
- `semio-s-artifact-puzzle-5d`
- `semio-s-artifact-puzzle-5d-catalog`
- `semio-s-artifact-puzzle-5d-diff`
- `semio-s-artifact-puzzle-5d-diff-2`
- `semio-s-artifact-puzzle-5d-dispatch`
- `semio-s-artifact-puzzle-5d-document-records`
- `semio-s-artifact-puzzle-5d-host-admission-tests`
- `semio-s-artifact-puzzle-5d-interaction`
- `semio-s-artifact-puzzle-5d-kind-catalogs`
- `semio-s-artifact-puzzle-5d-mut-any`
- `semio-s-artifact-puzzle-5d-mut-any-2`
- `semio-s-artifact-puzzle-5d-mut-any-3`
- `semio-s-artifact-puzzle-5d-mut-any-4`
- `semio-s-artifact-puzzle-5d-mut-any-5`
- `semio-s-artifact-puzzle-5d-mut-any-6`
- `semio-s-artifact-puzzle-5d-mut-any-7`
- `semio-s-artifact-puzzle-5d-mut-any-8`
- `semio-s-artifact-puzzle-5d-puzzle5d`
- `semio-s-artifact-puzzle-5d-retained`
- `semio-s-artifact-puzzle-5d-schema`
- `semio-s-artifact-puzzle-5d-snapshot`
- `semio-s-artifact-puzzle-5d-store-preparation`
- `semio-s-artifact-puzzle-5d-tests`
- `semio-s-artifact-puzzle-5d-v1`
- `semio-s-artifact-sourcing-curation`
- `semio-s-artifact-sourcing-curation-domain`
- `semio-s-artifact-sourcing-curation-tests`
- `semio-s-artifact-space-home`
- `semio-s-artifact-space-home-editor`
- `semio-s-artifact-space-home-examples`
- `semio-s-artifact-space-home-inferences`
- `semio-s-artifact-space-home-kinds-conformance`
- `semio-s-artifact-space-home-operations`
- `semio-s-artifact-space-home-schema`
- `semio-s-artifact-space-home-viewer`
- `semio-s-artifact-stdio-bcf`
- `semio-s-artifact-stdio-bcf-inferences`
- `semio-s-artifact-stdio-bcf-io-registry`
- `semio-s-artifact-stdio-bcf-mutations`
- `semio-s-artifact-stdio-bcf-schema`
- `semio-s-artifact-stdio-docx-base`
- `semio-s-artifact-stdio-docx-base-diff`
- `semio-s-artifact-stdio-docx-base-edit-rules`
- `semio-s-artifact-stdio-docx-base-model`
- `semio-s-artifact-stdio-docx-base-mutations`
- `semio-s-artifact-stdio-docx-strict`
- `semio-s-artifact-stdio-docx-strict-mutations`
- `semio-s-artifact-stdio-docx-transitional`
- `semio-s-artifact-stdio-idml`
- `semio-s-artifact-stdio-pptx-base`
- `semio-s-artifact-stdio-pptx-base-model`
- `semio-s-artifact-stdio-pptx-base-mutations`
- `semio-s-artifact-stdio-pptx-base-vocabulary`
- `semio-s-artifact-stdio-pptx-strict`
- `semio-s-artifact-stdio-pptx-strict-mutations`
- `semio-s-artifact-stdio-pptx-transitional`
- `semio-s-artifact-stdio-xlsx-base`
- `semio-s-artifact-stdio-xlsx-base-inferences`
- `semio-s-artifact-stdio-xlsx-base-io`
- `semio-s-artifact-stdio-xlsx-base-model`
- `semio-s-artifact-stdio-xlsx-base-mutations`
- `semio-s-artifact-stdio-xlsx-base-opc-diff`
- `semio-s-artifact-stdio-xlsx-base-retained-calculation`
- `semio-s-artifact-stdio-xlsx-base-retained-relationship`
- `semio-s-artifact-stdio-xlsx-base-retained-store`
- `semio-s-artifact-stdio-xlsx-base-snapshot-model`
- `semio-s-artifact-stdio-xlsx-base-workbook-selection`
- `semio-s-artifact-stdio-xlsx-strict-mutations`
- `semio-s-artifact-stdio-xlsx-transitional`
- `semio-s-artifact-stdio-zip`
- `semio-s-artifact-stdio-zip-editor`
- `semio-s-artifact-stdio-zip-mutations`
- `semio-s-artifact-stdio-zip-opc`
- `semio-s-artifact-stdio-zip-opc-owner-retained`
- `semio-s-artifact-stdio-zip-opc-retained`
- `semio-s-artifact-stdio-zip-schema`
- `semio-s-artifact-stdio-zip-schema-2`
- `semio-s-artifact-vcs-vcs`
- `semio-s-artifact-vcs-vcs-editor`
- `semio-s-artifact-vcs-vcs-inferences`
- `semio-s-artifact-vcs-vcs-mutations`
- `semio-s-artifact-vcs-vcs-schema`
- `semio-s-artifact-vcs-vcs-tests`
- `semio-s-artifact-vcs-vcs-v1`
- `semio-s-artifact-vcs-vcs-viewer`


## Deflate leaf ownership audit

The bounded PNG wrappers `compress_zlib` and `decompress_zlib` are authored in the Deflate SQLite snapshot native module, not in the standalone zlib package. The existing `semio-s-artifact-stdio-deflate-snapshot` package mounts that owner and publicly re-exports these functions through `standards::v_rfc1950::subsets::any::io::binary::snapshot`. It also provides `schema::snapshot::{DeflateSnapshot, DeflateLevelHint}`, `STDIO_DEFLATE_DOCUMENT_SCHEMA`, and re-exports the existing zlib package under `standards::v_rfc1950::subsets::any::io::zlib`, including `zlib_compress`. Its manifest already depends on `semio-s-artifact-stdio-deflate-zlib`; the zlib package alone does not provide the bounded native wrappers. These are source-level findings, not a compiled proof.

The locked component inverse of the aggregate `semio-s-artifact-stdio-deflate`, run `20261221T040158080Z-68607-augh7a`, shows only PNG package owners, so changing PNG to its real snapshot/zlib owners could remove the aggregate and its unrelated descendants without changing compression behavior, subject to complete source/mirror and test verification. Directly selecting the snapshot package for a separate offline tree failed before graph output because `ar_archive_writer v0.5.1` was not cached (`20261221T040223583Z-69908-n15qdk`); exact projected graph savings are unknown. No Deflate or PNG dependency/source edits were made in this audit.

The unapplied owner-cut script `🧪️png-deflate-owner-cut.py` prepares `🗑️generated/png-deflate-owner.patch` from the current source, validating its expected 19 files and changing them only with explicit `--apply`. The exact existing bound helpers and zlib implementation remain the same. A reachability simulation on the real locked 753-package depth tree redirects PNG aggregate edges to the snapshot leaf and predicts 749 packages, removing only the Deflate aggregate, mutations, schema and tests; this is a projection, not a Cargo-produced post-change graph or a memory measurement (`20261221T040521544Z-84978-hpg1lk`). The existing `semio-s-artifact-stdio-png-tests` `canonical_native_output_preserves_owned_samples_and_metadata` uses the independent `png` 0.18.1 library and is a focused candidate when admitted. The patch remains unapplied pending the in-progress Hub and guest build checkpoints.

Stdio’s authored generated `selected_contributions()` and `selected_runtime_contributions()` still explicitly select the Deflate aggregate, and its catalog Cargo package still declares that aggregate. The prepared PNG-only patch would not alter those defaults; this is static source evidence pending a locked Stdio graph after any application.

After the peer diagnostic batch, resolver test request `20261221T041208437Z-17254-wdfgyo` again waited for managed admission and was cancelled before compilation to prioritize the parent’s Pack witness on the same native lane. The resolver regression still has no executed result.


## Coherent local LTO policy ownership

The repository profile protocol `🏗️build/🎚️mode/🦀️profile/🧬️schema/🔣️.json` declares prototype component ThinLTO by default and a list of lean exceptions; `component-lean` means `lto: "off"`, not Cargo local ThinLTO. Putting Remodel on the existing lean list would therefore not select the current `lto=false` diagnostic. If that diagnostic later passes componentization, resource and behavioral checks, a schema-first policy extension can add a distinct component-local target setting with `optLevel: s`, 16 CGUs, nonincremental and `lto: false`, and select it only for the exact WASI `semio-hub-remodel-component` prototype request. The renderer and `Settings` schema already support boolean false, and emit the authenticated `profile.prototype.lto=false` selector. Exact single-package selection is necessary because Cargo applies that profile across its selected dependency closure; mixed, workspace-wide or unknown selections must remain on existing policy or be refused.

The managed Cargo ingress obtains the exact selected `-p` package names before `--`, captures the profile policy sources and digest, issues selectors through its normal resource-controlled path and rechecks them. The remote unit profile identity represents `lto=false` by omitting the rustc flag, matching Cargo local LTO semantics. Exercise schema-first fixture rows and independent oracle checks for the exact component, foreign and mixed packages, workspace selection, mode and target; verify normal selector capture, cache identity, unit admission, cancellation and artifact receipts. `runtimeActorCargoArgumentsV1` currently reconstructs release component expectations without passing compositions; any release extension needs its exact package selection reflected there. Nothing in this audit authorizes a profile change or proves that local LTO fits, componentizes, or preserves behavior.


## Conditional prototype local-ThinLTO candidate

The ticket input `🧪️profile-local-candidate.py` builds `🗑️generated/profile-local-candidate.patch` from the exact current authored sources without modifying them. Its neutral input is `🧪️profile-local-cases.json`. The generated candidate uses the existing profile protocol and its Settings schema: a prototype-local component row retains opt-level `s`, debug 0, 16 codegen units and incremental false while selecting Cargo `lto=false`. That boolean is Cargo local ThinLTO, not explicit rustc `-C lto=false` and not the current `component-lean` row (which is `off`). Selection requires target wasm32-wasip2, the prototype mode, component role, and exactly the listed Remodel component; mixed, other-only and workspace selectors retain the existing default. The component-pass planner separates a local component into its own pass even if the primary group groups it with another component. The existing profile test owner gains a four-case language-neutral fixture, SQLite selection oracle, independent TOML parsing and mixed-pass assertions. Existing prototype-thin fixture and oracle reflect the new exception.

The generator completed on run `20261221T042233004Z-46860-1max85`. Bun successfully parsed the candidate policy, planner, and test TypeScript in memory on run `20261221T042300193Z-47763-ejbsd2`; all three JSON inputs parse. This is syntax and candidate construction evidence only: the production test has not run and no production patch has been applied. In particular, await genuine coherent local-LTO component link, WIT structure and browser evidence before deciding whether to apply and run the test owner.

The full existing profile test owner was then executed against the actual candidate functions using the ticket-only `🧪️profile-local-validate.py` and Bun preload `🧪️profile-local-preload.ts`, which replace only the five candidate source modules in memory and provide the new fixture virtually; all other imports are real workspace modules. Run `20261221T042624237Z-53803-z4k3g5` passed 7 tests, 659 assertions, including all four neutral selectors, independent SQLite/TOML oracles and mixed-pass splitting. This executes the prospective policy and tests, but does not apply the patch, run Cargo, or establish that a real compiled component or its WIT passes. Earlier preload attempts failed while constructing the harness and are superseded, with no production changes.


## Fresh coherent local-LTO component browser attempt

Parent verified the new component, SHA-256 `47ec41b75aabae998ff830698c1556ab97c0ecf9f58bb3682c850e837d556b04`, and WIT parse. Managed Jco waited past its 300-second threshold; after two calm, enforcing warden samples, one monitored fallback transpiled it successfully in `20261221T050243609Z-1939-ixrokt`, and staging passed in `20261221T050253895Z-2566-663kfi`. Managed Chrome picker timed out at its 180-second capacity limit; after two calm ~8.3 GB available samples, Chrome probes ran serially. Picker `20261221T050616392Z-25282-cldvx2` passed the earlier foreign-window projection refusal but failed after 1,015 receipts at `window kind * does not own action importFrames`; frame `20261221T050640565Z-26936-lhy8xc` failed similarly for `importFramePayload` after 1,453 receipts. Negative `20261221T050655580Z-28070-m6wwjc` rejected the unregistered action, but subsequent page read encountered the same sticky native refusal; unchanged document and no effects are not proven. Detailed reports in `🗑️generated/browser-materialization/isolated-editor*.json`. These are standalone browser diagnostics, not a Hub receipt.

The later wildcard refusal originates in `🧵️instance/🪢️members/📥️staging/📨️action-dispatch/🦀️.rs`, which always looks up a window action for the wildcard address. The preview route treats wildcard specially but the shared registry `get` merges app and window actions and is too broad for authority. Native registered definitions expose declared app actions; the non-native registry has not retained their separate provenance. A correct fix must preserve app scope in both registry modes and maintain the existing ownership and mode checks.

The picker failure above used the wrong envelope: the renderer sends `importFrames` as an app-owned command, not an action. With that command envelope and asynchronous job polling, Chrome run `20261221T051052599Z-44729-099845` passed and recorded the actual file-open effect for `importFramePayload`. With the actual concrete Frames kind and asynchronous job polling, Chrome run `20261221T051138948Z-46717-lk8jrt` passed: the subsequent document contained the fixture filename and submitted base64 payload. Both use the same verified current component, not a Hub managed receipt. The original picker action-envelope and wildcard-frame failure reports are retained as `isolated-editor-picker-action.json` and `isolated-editor-wildcard.json`; current success reports are `isolated-editor-picker.json` and `isolated-editor.json`.

After a real concrete Frames import and document check, negative run `20261221T051320506Z-53161-i2h3eg` submitted an unregistered concrete-window action. It was refused and emitted no new action effects or frames, but a subsequent document read was refused with the same sticky native invariant failure; post-refusal document equality remains unproven. The untested registry/app-action batch was reconciled and removed; the earlier window projection change remains. Renderer agent dispatch uses wildcard internally as a planning marker and passes a concrete provenance window to the action handler; an actual wildcard action envelope from renderer has not been established.

The later-call rejection after native failure is consistent with the existing neutral retained-turn fixture (`🎞️command/📥️custody/🛂️manifest/🧪️tests/🧫️fixtures/🔣️.json:88`), which explicitly expects later calls to reject, and the original source tracks native refusal until proper retirement. The actual applying route checks window ownership before source capture and `dispatch_action`, so the failing unregistered action was not dispatched. The snapshot observed before rejection cannot alone prove the failed actor's post-state, and replaying that earlier snapshot in an independent actor would not supply that proof.

An additional Chrome guest run `20261221T051513758Z-61043-ux9zot` imported the frame, verified the document, then mounted the declared `remodeling.play.frames` surface again, acknowledged its real patch, and checked that the returned nodes contain the imported image data. `isolated-editor.json` contains this evidence; the earlier document-only success is preserved as `isolated-editor-document.json`. This checks guest surface data, not a Hub UI screenshot or managed Hub receipt.


## Managed Hub package selection and Remodel acceptance

`trustedBootstrapSelectPackages` returns exactly the requested list, without auto-adding dependencies. Actual lightweight selector run `20261221T051743046Z-71730-3r3xkm` resolves `remodel` only to `semio-hub-remodel-component`; the four-package request resolves the distinct Stdio, Stdio Text, GIS and Remodel component roots. The checked-in Remodel descriptor declares no plugin dependencies or hosted kinds; the GIS descriptor declares `stdio`, and the Stdio Text descriptor declares `stdio` and hosts six kinds owned by it. The catalog preflight requires each hosted owner to have been selected earlier. A locked offline wasm32-wasip2 cargo tree of the current single Remodel root has 753 distinct package names; the four selected roots together have 1,385, with 632 additional names, including 484 additional Stdio artifact package names (runs `20261221T051805753Z-73522-5v42nd` and `20261221T051752086Z-72585-mgcqxs`). Counts are metadata graph reachability, not compiled or final linked size. The native Hub binary independently and unconditionally depends on `semio-hub-gis` (`🌎️hub/📦️packages/🦀️rust/Cargo.toml`), so selecting only Remodel does not remove GIS from that host build.

For ordinary, non-source-cut `repo dev hub`, the owner always materializes the selection and then calls `validateAndPublishTrustedStdioGisCandidate`; this requires a verified GIS component for cold-map laws, then starts an isolated candidate, issues a local credential, creates a private space and GIS artifact, and validates its exact open plan before publication. Thus `--packages remodel` cannot pass this ordinary route; adding GIS requires its declared Stdio dependency. Stdio Text is included in the documented linked trio and is required by separate retained GIS browser/rotation proofs; this audit did not establish that it is intrinsically required by every ordinary four-package publication. The selected four preserve that proven linked closure. `--source-cut` uses a different retained publication branch, so the ordinary GIS cold-map condition cannot be assumed there; Remodel-only retained publication remains untested.

The official Remodel browser journey requires authenticated, document-scoped editor and peer/viewer surfaces, archive/download comparisons and a cold reopen, in addition to the selected component. A descriptor, a selector result, or the standalone guest picker/frame evidence does not establish that full managed acceptance. This audit was read-only and did not start or stop services.


## Accounted semantic refusal and closure trace

The first negative error was positively classified by the real bridge as terminal with an accounted `semantic` receipt. The previous post-failure read correctly hit the retained native refusal; it is not evidence of post-state. Actual `guest.closeOriginal()` attempts `20261221T052343464Z-16820-pkqx06` and `20261221T052458967Z-27764-n6om9z` did not finish within the outer 50-second Chromium bound. The latter preserved the first semantic receipt in `isolated-editor-terminal-timeout.json`.

Ticket-only bridge observation sampled the real `closeActorContext` replies; no production bridge was changed. Normal control without an instance-close handshake (`20261221T052704983Z-36419-sypna0`) reached thousands of receipts with one item, four copied bytes, one work unit, incomplete and unblocked, before returning sourceClosed false. This is not a faithful normal lifecycle comparison. The terminal run `20261221T052724222Z-37111-lnpbpj` began with varying real retirement receipts, then its sampled receipt number 825,856 still reported one work unit, zero retained progress, incomplete and unblocked; the outer timeout fired, without source closure. Full sampled trace is `isolated-editor-terminal-close-trace.json`. The subsequent control sent the actual instance-close and acknowledged its accepted receipt, but `20261221T052900923Z-42519-g6sjvp` failed during retirement with a semantic prior-outcome cleanup fault before source close. No normal source-close success or post-refusal document equality is claimed.

The worker marks accounted semantic polling failures terminal and invokes the same source close; it retains actor and core unless `sourceClosed:true`. Rust `close_wit` first invokes `dispatch_cleanup_step(close_all_command_ingress_step)` while reactor turn state is nonempty, and only then `close_plugin_step`; the former retires control event/response and both ingress lanes. Failed decoded ingress preserves its operation/generation, retires the decoded owner, and returns the original failure. The aggregate WIT receipt does not identify which of those Rust owners produced the repeated work-only receipts. No Rust fix has been made without an owner-state witness.


## Ticket-only close fairness candidate

`🧪️close-fairness-candidate.py` builds `🗑️generated/close-fairness-candidate.patch` without changing production. It factors the existing guest-fault/native-refusal/succession/reserve checks into shared preparation, serializes close on the original actor source queue, invokes the same funded-job body without nested queue deadlock, and yields a task through the existing cross-platform `setTimeout(0)` fallback every 32 close turns. It does not declare a source closed or blocked based on a turn quantum; existing blocked and empty semantics remain. The worker's MessageChannel pacing is a separate generated module and is not directly in scope of this bridge.

The neutral `🧪️close-fairness.json` drives the synthetic WIT bridge regression `🧪️close-fairness.test.ts`. Run `20261221T053417482Z-54118-imsdcb` passed two tests / 18 assertions: 130 genuinely charged work-only receipts allow a timer before completion, preserve monotonically unique receipts and charged work, serialize a concurrent poll, and close correctly; a blocked first attempt returns false and a retry closes the same source. Baseline `20261221T053240999Z-50624-bs9zrd` failed the timer-before-completion assertion. The tests execute a synthetic component and the prospective generated bridge, not the real failure's stalled Rust owner. They do not prove the real component can complete source closure. Production patch and official test integration remain subject to review.

The reviewed JS candidate was promoted to the authored component-bridge source and neutral fixture plus generated-bridge tests under `🏗️materialization/🧪️tests/🧬️wit-lowering`. One source queue serves ordinary crossings and close; the common funded-job body and preparation are shared, preserving guest-fault, native-refusal, succession and reserve checks. The close loop yields every 32 turns without inventing a blocked outcome. Actual production-generated bridge WIT lowering and shard pending-custody tests passed `20261221T053721294Z-61002-82g9jv`: 11 tests, 86 assertions, including started-job behavior, semantic close fairness, concurrency serialization, blocked retry and exact source identity. Scoped `repo limits` for materialization passed. This is a fairness fix, not evidence that the actual retained Rust owner becomes terminal; current_context independently handles the real browser acknowledgement and close probe.


## Optional undo-before-retirement diagnostic

The renderer chooses remote history undo only when the matching mounted history owner and verified directory authority are current; otherwise a direct browser actor may proceed through the program funnel. The generic invocation helper resolves an app command only from declared command addresses and otherwise dispatches a window action. The current checked-in Remodel editor descriptor lists `undo` and `redo` as history actions but does not list them as app commands. The guest explicitly refuses these as window actions, while its separate app-command route reserves them; transaction undo additionally requires a transaction group identity. The isolated browser's initial asynchronous import invocation has an empty inverse group and no verified mounted remote-history authority. Therefore the exact renderer-authorized undo route and settled import history identity were not established by this audit. No guessed wire, browser run, source change, or post-undo claim was made.


## Wildcard projection reassessment

There is a real authored wildcard `ActionInvocation` producer in MCP `🌉️mcp/🏠️workspace/📨️plugin-artifact-channel/💡️inference-route-and-actions/🦀️.rs:128–178`, for framework and app-roster capabilities. Its call site `🌉️mcp/🏠️workspace/🧩️artifact-app-frames/🦀️.rs:253–265` wraps that action in `PureInvocation::Action` inside a `PureCommand`; reactor `plugin-exchange/🦀️.rs:364–377` calls the preview frame handler, and `🧷️command-routes/📥️staging/🚦️actions/🦀️.rs:738–748` selects `preview_addressed_action`. That preview expressly admits `*`. The audited MCP producer therefore demonstrates a legitimate preview wildcard, not an applying manifest-action producer. The renderer's `📨️window-invocation/🟦️.ts:30–50` constructs the concrete window kind from its actual instance; the real picker uses a separate app-command envelope.

The added neutral `metadata-tests.rs:24–48` law checks Energy view projection for owned and shared wildcard bindings and rejects foreign literal kinds in both branches; it is independent of Remodel but does not check app-catalog ownership or exercise applying admission. Its focused native run remains unexecuted. In `manifest/🦀️.rs:350–364`, window projection and internal surface refresh precede `handle_action_invocation`; the older wildcard projection change accepts any wildcard with a valid window binding before action ownership is resolved. The synthetic unregistered/wildcard action reached later terminal `window_action("*", id)` refusal, not early foreign-kind refusal. Thus it moves refusal later and the fixture does not establish app-scope authorization. Reverting only the older applying-custody wildcard handling and its fixture additions is favored unless a genuine applying wildcard producer is proven; doing so must not alter MCP pure-preview semantics. This is a read-only assessment; no production files were changed.

The requested reversion is prepared only in ticket input `🧪️wildcard-projection-revert.py` and generated diff `🗑️generated/wildcard-projection-revert.patch` (run `20261221T055557472Z-3868-aqzbrl`). It checks exact live source and JSON, restores literal kind checks in owned/shared projection, removes only the corresponding wildcard/foreign fixture block and two fixture values, and leaves concrete projection and MCP pure-preview code intact. It has not been applied or compiled. Before: an arbitrary wildcard with a real bound window proceeds to later action admission and can fail terminally. After: the wildcard fails early against the concrete bound kind; literal valid/foreign ownership remains as before.

The later stronger preflight diff supersedes the earlier weaker one: generator run `20261221T055639956Z-5377-ax39t9` retains the language-neutral fixture values and tests early applying-custody rejection of both wildcard and foreign literal for owned and aliased views, while retaining concrete success. Only the two projection source branches and the matching test block differ; the fixture JSON and preview route stay unchanged. It remains unapplied and uncompiled.


## Native worker-fault differential: source-only follow-up

The typed-ACK-corrected Frames run `20261221T054047127Z-71645-wpwd57` received and returned exact pages 0, 1, 2 (receiver 1, operation 64, generation 1, attempt 1), then the accepted close and acknowledgement, and reached a checked-out worker `Fault` rather than retired at 159 source receipts. A matched no-import control reached retired at 61 receipts. Page acknowledgement is a necessary host custody step and the corrected sequence is stronger than the original probe, but it does not by itself prove every internal typed operation/retirement source is terminal or identify a mutex state.

`runtime_close_cleanup_pump_one` drives `BatchJobSession<RuntimeCloseCleanupJob>` on the original caller, verifies the checked-out step receipt, classifies `JobOutcomeView::Fault` as `WorkerFault`, and drains the terminal session before surfacing `PriorOutcome`. `RuntimeCloseCleanupJob::advance_source` orders close-cell acquisition, result-page retirement, maintenance-source drain, maintenance-session close, app acquisition, surface-context retirement, then mounted app close. Its explicit `CleanupTurn::Fault` cases are poisoned close cell, poisoned result pages, poisoned maintenance session, poisoned app authority, or a terminal-empty contradiction. At line 457 the same mounted-app Complete/terminal-empty predicate is checked while holding the same instance and becomes an `OriginalFailure` before the later duplicate check at line 475; absent intervening mutation that later static Fault arm is not a credible leading cause. This narrows where to instrument, but there is no evidence to rank the four poison candidates or exclude framework-scheduler-produced fault detail; the last-reading label does not expose it. The bounded existing-label diagnostic described in `📓️close-worker-reason-candidate.md` is the minimum distinguishing observation and does not change receipt semantics.

Closest existing same-scheduler native entry is `semio-plugin-tests-10` test `local_interaction_registered_query_channel_continuation_ack_and_close` in `🕹️interaction/📡️live/📨️dispatch/🧪️tests/📨️dispatch/🦀️.rs:621–684`. It builds a real runtime and app cell, drives a registered typed operation, acknowledges its exact paged query tokens, verifies no pending operation, then destroys and pumps cleanup until quarantine removal. It is not a reproduction: it uses local-interaction query pages, not an Artifact lane mutation or Remodel app. The separate `📮️publication/🧪️tests/🦀️.rs:71–100,148–199` offers original typed-result page source/receiving fixtures with funded loans but does not exercise the complete runtime close scheduler. A minimal neutral discriminating extension should pair the same app, source authority, view and close scheduler with no operation versus one committed typed Artifact mutation; deliver and acknowledge each original Artifact page, prove its operation has actually settled, then begin/ack instance close and drive the same worker to retirement while asserting exact source/receipt identity and bounded fault reason. Only after that generic contrast should the actual two-by-two Remodel import be attached if it is still needed. Existing direct editor synthetic-orbit tests close an app but do not establish this scheduler/ACK behavior. No codegen, source edits, or new browser run was performed; the prior guest artifacts have since disappeared, so another real probe requires a new genuine build.
