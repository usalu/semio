# GIS Plugin Verification on 2026-12-01

The existing GIS Plugin End to End ticket was already open under Running GIS. The repository MCP resolved its workspace root as `/`, so the native ticket command was used to verify the ticket state. Its reopen operation confirmed that the ticket was already open.

## Build Graph

The initial current-graph query refused the local Graph image with `Current Graph record format required`. The repository's fixed recovery route succeeded with `SEMIO_LANGUAGE=en repo capacity run --memory=768 -- repo run repo-cache-reset:cache-reset-graph`. It retired one inactive image. The subsequent current-graph query reached the normal `no sealed generation of the whole workspace` response. The GIS launch and Rust check use graph-free entry points so they can proceed before the full graph is sealed.

## Focused GIS Tests

The mutation-input check passed four tests through `repo test-file`. A first combined sweep included executable integration gates that do not import a test runner. The file runner rejected the list before executing it. The corrected sweep selected 18 files that import Bun or Vitest inside the GIS plugin and hub GIS composition. All 18 passed with zero failures and zero skips. The tool verified that the 475 files used by the sweep were unchanged in the live worktree. Live infrastructure gates use their individual project targets and prerequisites.

The five files declared by `@semio-tech/gis-js:test` also passed together through `repo tools exec bun -- test`: eight cases, zero failures. This ran the package's test inputs directly after the project target's plan was refused for insufficient memory.

The retained `gis-oracles.ts` invoked the repository's existing oracle functions. The map tile test passed 16 cases, including proxy requests to a local fixture server. The inference client passed 35 cases. The controlled proposal, map window ownership, and terrain window configuration oracles passed. The terrain contract checked six accepted cases, nine rejected cases and two independent window instances.

## Native Service and MCP Source Contracts

The graph-free oracle runner verified the GIS native service Cargo ownership and the eight GIS MCP composition modules with their independent TypeScript AST and Ajv checks. These source checks do not build or launch the native and MCP services.

## Viewer Catalog

Discovery now recognizes the GIS composition's split registration crates. The regenerated playground catalog contains both GIS viewer routes. Five focused catalog tests passed using the native Vitest fallback. `repo typecheck --no-importers` passed for both changed TypeScript files, with one diagnostic outside those files. See `catalog-viewer-discovery-summary-2026-12-01.md` for the regression reproduction and exact generation scope.

The checked-in GIS component descriptor lists four distinct app IDs, one editor and one viewer for each of Map and Terrain. This checks descriptor membership. The live role switch remains part of browser acceptance.

## Compiler Lane Typecheck

The all-errors check reported TS2339 in the compiler lane's cache-refusal notice. The inferred type of a spread environment included only the explicit lane-owner field and hid the environment's string index signature. The view now carries its existing `RepositoryCompilerStoreV1` interface at construction. The combined verification timed out inside the typecheck runner. The focused all-errors rerun passed with zero diagnostics, and all three existing compiler-lane tests passed.

## Browser and Rust

The graph-free GIS 3D React playground passed descriptor generation and started compiling the GIS and Stdio components. The Rust host composition check processed 645 units before intentional cancellation to free memory for the browser build. It reported no Rust source error before cancellation and did not verify the composition. See the accompanying browser, catalog and Rust reports for detailed observations.

Stdio is in the GIS playground's declared boot closure. The GIS component manifest explicitly depends on Stdio, the GIS composition registers its native artifact catalog, and map inference assembles Stdio drawing and value documents. The normal playground build therefore retains the dependency, including the IFC-heavy Stdio build units.

The first launch stopped after 585 compiled and 177 reused units when the live hub lockfile became stale. The workspace-only Cargo update recorded `semio-plugin-instance-original-typing` and four dependent edges. A second workspace update with `--locked` passed and locked zero packages. The warm retry initially queued for an explicit 4608 MB parent reservation behind an unrelated active graph plan. It was cancelled in the queue, then restarted through the normal graph-free launcher, which admitted the smaller reservation immediately. No browser scenario has been verified yet.

The warm catalog refresh also withheld the unrelated Remodel plugin. Its committed descriptor pair has a string manifest label while its Rust registration already declares a localized label. The checked-in pair is internally consistent, but a canonical refresh requires the component describe workflow. See `remodel-descriptor-audit-2026-12-01.md`.

The warm retry subsequently passed the locked component unit-graph step. It compiled the GIS map and terrain editor crates and the terrain viewer, and the Stdio final component appeared in live `rustc` processes. Several units emitted report-only memory-budget warnings. When free storage dropped below the compiler's soft target, the repository's idle-cache collector preserved the active Rust image. Products compaction reported `reclaim-failed`, and the host still had about 33 GiB free.

## GIS Component and Stdio Link

The compiled GIS WebAssembly component reached staging. Its emitted JSON and packed descriptors passed canonical and registry validation, and both checked-in descriptors were refreshed from the provenance-bound prototype output. All four Map and Terrain roles and the browser catalog route checks passed. The release variant was not separately rebuilt.

The warm browser retry exited 1 because the required Stdio module exceeded the WebAssembly one-million-function validation limit during the final `wasm-component-ld` encode step. The exact diagnostic is preserved in the browser acceptance report. Both IFC and Semio already use Stdio's definition-only/runtime-host split in the source used by the failed build. The remaining Stdio runtime and linker footprint must be reduced before browser acceptance can proceed.

## Compiler Output Measurement

The warm build logged `ENOENT` while sizing a transient `.rmeta.semio-key` sibling and later a `.d.semio-canonical` dependency-info rewrite file. The shared output counter now excludes the proven cache sidecars and temporary files while retaining actual multi-suffix compiler outputs. Its focused regression reproduced both failures on the old logic and passed with the updated logic and independent SQLite calculation. The active browser compiler predates this patch. See `unit-output-sidecar-summary-2026-12-01.md`.

## Stdio Text Ownership

The authored assembly places the HTML, CSV, TSV, plain text, JSON and XML apps in the `stdio-text` component. It retains the Markdown apps and all native artifact factories in Stdio. Generation covered all 38 artifact contributions and 180 apps. The new component declares the original artifact kinds as hosted and depends on Stdio. An independent workspace-only Cargo update with `--locked --offline` exited successfully and locked zero packages.

The linked local profile now selects three exact package identities. GIS and Stdio Text each bind the exact Stdio dependency. Stdio retains its 35 native codec rows and Stdio Text uses its authenticated hosted document targets. The focused production-encoding check accepted that closure, rejected the missing text dependency, and matched independent Node and Web Crypto SHA-256 digests. See `stdio-trust-integration.md` for file scope and follow-up checks.

## Trusted Catalog Source Proofs

The selection preflight passed all 26 tests. The graph-free source driver passed 16 codec-capture cases, 33 generation-stage cases, 25 compiled-dependency cases, the publication file fence, and the retained-browser, collaboration and publication source contracts for GIS. It exercises existing source proofs, including Ajv and Web Crypto oracles. It does not replace the live hub publication gate. Semantic TypeScript checking asked the repository graph service to regenerate unrelated stale inputs and was cancelled after it remained in `source.served` on both attempts. The five changed TypeScript sources passed syntax parsing.

## Component Link Profile

The component planner builds the selected packages in one Hub workspace pass. The new grouped regression initially selected thin LTO because the split component was absent from the lean profile lists. Both prototype and release now retain the lean row with LTO off for GIS and the Stdio pair, separately or in one pass. All 15 tests passed with 599 assertions. The prototype and release fixture cases share the neutral policy corpus, which is independently checked with Ajv and SQLite. A separate assertion reads the rendered Cargo selectors using the existing third-party TOML parser.

The combined Stdio prototype browser-facet build was restarted after this policy change. Browser acceptance still requires its validated WebAssembly outputs.

## Native Stdio Runtime Registry

The first lean pass reached 685 units and zero staged components before cancellation. It repeatedly waited for 3.7 GiB IFC4 units as the host retained its 2.46 GiB safety margin. The sealed graph traced all twelve IFC4 catalog units through the two catalog crates that supply the full native Stdio runtime roster. Production WebAssembly uses the separate selected definitions and runtime-host identity declarations.

The generator now emits the full runtime roster and its catalog dependencies for native builds. It retains artifact definitions and runtime-host identities in the component. The neutral manifest and source test failed before the split and passed all three cases with 29 assertions afterward, including independent TOML parsing. Locked Cargo resolution passed without changes. The restarted browser-facet pass `wnk63l8` sealed a 1,334-unit target graph containing neither the twelve IFC4 catalog units nor their runtime-only paths.

## Stdio Text Registration Compilation

The first Stdio Text library compiled all sixteen app registrations in one crate. The host stopped that compilation at 6,142 MB RSS with exit status 143. The generator now lets the non-sharded Stdio Text owner link the existing sixteen app dispatch crates and sixteen registration crates. It keeps the same hosted document declarations and plugin identity. The neutral ownership and grouping suite failed before the fix and passed afterward with two tests and 37 assertions, including independent SQLite and strict Ajv checks. The updated workspace passed locked Cargo resolution. The family has the same owned project and Cargo test routes as its sibling Stdio extensions.

Stdio core linked successfully in the same pass, but the batch failed before its final provenance check. The separate `components describe stdio --profile prototype --facet browser` pass `wWccZM1` exited successfully, passed the final provenance recheck and published the canonical Stdio descriptor and shared prototype browser module. The linked component is 242,982,661 bytes. Its first embedded core contains 677,106 defined functions, below the WebAssembly one-million-function validation limit. Eleven concurrent framework edits changed the live source freshness verdict after publication. The shell still has to activate the applicable source-attested artifact in its own serve instance.

Stdio Text's separate prototype browser-facet pass `wvJLhLI` compiled the smaller host, linked all registrations, exited successfully, passed final provenance and published its canonical descriptor. Its component is 339,506,791 bytes, with 816,082 defined functions in the application core. The final compiler reached a 5,167 MB peak, above the advisory 4,096 MB component budget, and completed under the host capacity grant.

## Lazy Browser Activation

The host's lazy activation previously skipped a component when its bridge existed. The partial GIS stage had that bridge and a component receipt but lacked the source attestation. The lazy path also requested only the selected component from a driver that builds exactly the requested set. It now resolves the app-scoped catalog closure, checks the existing preparation and activation identities, builds the unprepared members and publishes each repaired or unserved member. The instance publisher updates a changed source receipt even when the artifact bytes match.

The neutral GIS/Stdio recovery test passed both cases, using the existing production closure and preparedness verdict and an independent SQLite selection oracle. The TypeScript parser and source-boundary assertions passed. See `lazy-activation-recovery.md` for the targeted runner limitations.

## Shell Acceptance Scope

The Running GIS goal requires GIS to load inside `s` and expose its artifacts. The prepared shell suite checks both GIS Map and Terrain in the picker and creates and opens both kinds in a disposable space. The isolated GIS2D and GIS3D suites cover interactions beyond shell registration. The shell and isolated suites remain unexecuted pending validated Stdio browser staging.

## Space Shell Component Link

The normal `s` prototype launcher admitted its independent Space component after storage reclamation and compiled through its final unit. No fleet worker picked up that final unit within the larger-worker wait. The memory warden cancelled the local thin-LTO Rust process at 2,376 MB RSS with 2,241 MB available on the host and swap at 244.86 MB/s. Cargo recorded exit status 143. The component did not link and the command exited 1 before final provenance recheck. The faulty run is `wb0J79l`.

Space now uses the same lean Cargo policy as the other GIS shell components, with LTO disabled for prototype and release. The extended neutral fixture reproduced thin LTO before the policy change. All 15 profile tests passed afterward with 603 assertions, including independent parsing of the actual rendered selectors. The repository wrapper queued a disproportionate memory reservation for this focused test, so the pinned Bun executable ran the suite as an authorized native fallback. The normal shell build has restarted and still needs a successful link, activation and live GIS check.

The actual Space retry unit graph `wJBYI46` confirms LTO is off, size optimization is selected and the final has 16 codegen units. The storage estimate fell from 38.5 GiB to 22.7 GiB. Storage admission passed after the prior reservation decreased. The lean final linked successfully in 194.8 seconds and peaked at 2.23 GiB. Cargo exited 0 with zero failed units. The launcher moved to browser engine preparation.

## XLSX Source Boundary in Shell Boot

The Puzzle board Cargo build completed during normal shell preparation. A subsequent component pass failed before compiler dispatch. The first launch's retained terminal tail omitted the originating error, so a warm retry recorded the complete diagnostic. Cargo source admission stopped on unit 705 of 798, `semio-s-artifact-stdio-xlsx-base-model`, with 4,128 active lines against the 4,000-line boundary. The warm shell retry exited 1 before listening. The profile, source boundary and admission safeguards stayed enabled.

The model now re-exports SpreadsheetML vocabulary from its own crate and uses the same original vocabulary source file. `repo limits` reports 3,834 of 4,000 active lines. The independent TOML check confirmed package and lock relationships, and the XML oracle matched all 13 existing vocabulary fixture cases. It did not execute the Rust implementation. All 14 affected Cargo locks, including the Hub lock, now carry the matching vocabulary edge. The next normal shell retry holds an admitted command grant. See `XLSX-BOUNDARY.md` for exact paths and evidence.

A later retry passed the model boundary and found a second failure in `semio-s-artifact-stdio-xlsx-base-mutations`, with 268,546 bytes against 262,144. The refactor retained the shared fleet's concurrent cell-address move and separated OPC diff into an independent crate. The repository's wasm source analyzer now measures the mutations closure at 28 files, 240,001 bytes and 3,544 active lines. The relevant XLSX sibling production units also fit. Both Hub and XLSX selected lock checks reported zero changes. A separate host test configuration still includes 33 files against a 32-file cap. The browser build uses the 28-file wasm closure.

## XLSX Array Mutation Text Contract

The next shell pass admitted all 800 source units, then Cargo failed with E0004. Text printing lacked cases for `ReplaceArrayCells`, `UpdateArrayFormula` and `CreateArrayFormula`. The text codec now prints and parses the three distinct operations, with corresponding grammar and typed text and binary round-trip tests. Ajv independently validated the three neutral fixture cases. After the change, the representative wasm closure measures 29 files, 255,125 bytes and 3,690 active lines. The normal shell retry is running the actual compiler check.

## XLSX Editor Compilation

The host warden cancelled a descriptor emitter prerequisite during the first array-fixed retry. The ordinary React prototype launcher then accepted the earlier emitter through its exact, managed binary/receipt/index pin. Component source and provenance gates stayed active. Pinned run `wTwM9iq` passed all 800 source units and compiled the repaired XLSX mutation crate. The next XLSX base editor compile raised E0425 for a private array-group helper and E0599 at two clipboard refusal calls. The helper is now visible within its crate. The live app kernel already includes and re-exports `ClipboardError::Refused(Fault)`, so the stale snapshot's two clipboard errors required no editor change. The XLSX base limits check passed at 3,414 of 4,000 active test lines and 32 files. A fresh compile remains necessary.

A short subsequent pass exposed E0502 in a pinned copy of the worksheet path extraction. The live fleet had already moved the immutable length calculation before `copy_within`, so the obsolete pass was cancelled and the next retry consumed the fixed source. Current-source run `w3X5FtC` compiled the XLSX model, inferences, OPC diff, base mutations, editor, strict and transitional variants without compiler errors. It then linked Space and passed final provenance. The shell returned to preparing its unpublished Puzzle browser engine package. No live GIS acceptance has run yet.

## Puzzle Wasm Compiler Admission

The normal launcher advanced to Puzzle after the Space provenance pass. Its 768 MB command reservation was active when the memory warden cancelled a descendant `rustc` during `semio-framework-artifact-flow-flow-model`. The warden reported 2,732 MB available on the host and a 345.2 MB/s swap rate. The launcher exited before listening. The next managed retry acquired a 2,048 MB reservation and started a new Space pass because live workspace edits invalidated the previous source receipt.

The Wasm producer now observes a positive `CARGO_BUILD_JOBS` ceiling for its nested capacity request and the Cargo job count it computes. A language-neutral fixture and SQLite oracle passed one focused test with 18 assertions after failing with the old implementation. See `wasm-cargo-ceiling.md` for the targeted test and the two snapshot-dependent checks that were cancelled.

A source trace follows `CARGO_BUILD_JOBS=1` from the capacity command through the inherited tool environment, script invocation, playground repository command, task action and invocation-to-Wasm producer environment. It confirms the entry point to use if the higher reservation still fails. Live Cargo concurrency remains to be measured. A parent Cargo or Make jobserver can supply its own concurrency when inherited jobserver flags are present.

## Native Compilation Fallback

Space pass `w19kubm` selected a 512 MB local footprint fleet slot under the 2,048 MB shell reservation. Its raw Cargo log reports repeated placement refusals for `syn` and `semio_s_artifact_stdio_xlsx_base_descriptor` after the wrapper could not complete them remotely. The component scheduler has its own local requeue when the fleet pass ends. The owned launch was cancelled after the refusals and a sustained stall at 116 reused units, before that requeue, and the normal launcher was restarted with `SEMIO_OFFLOAD=never` and `CARGO_BUILD_JOBS=1`. The per-command offload setting makes the fleet slots probe return null. The host still admits local work against its live memory floor and can grant supplemental memory for the pass.

The host admitted the local fallback's 2,048 MB command after roughly six minutes. All 800 Space source units passed, and the host then admitted the component slot's additional 2,588 MB request, for 4,636 MB total. Cargo's planning capture showed `CARGO_BUILD_JOBS=1`. The per-unit admission broker still reported only 2,048 MB and made an extra request for 393 MB before admitting `proc_macro2` with its existing solo fallback. The build reached 233 units, including 232 reused. The broker's accounting and the effect on later units are under investigation.

The isolated GIS2D and GIS3D launchers do not require Puzzle and their three renderer deliveries exist on disk, but both still check the GIS and Stdio closure and may claim the same host's compile memory. Their publication files alone do not establish current-source verification.

## Component Memory Accounting

The host recorded the 2,588 MB component extension as a separate live grant. The component scheduler used that extension to dispatch the Space pass, but its Rust unit broker read only the original 2,048 MB reservation. This caused the second request for 393 MB. The broker now receives the supplementary reservation from its own component scope while that reservation remains held. Other scopes' reservations stay excluded, and a missing or invalid parent supplies no allowance. The warden already links authenticated descendant growth and parent grants separately.

The focused and existing growth suites passed seven tests with 33 assertions. A live broker socket admitted a 3,000 MiB unit against the combined 4,636 MiB without a second request. The active Space process loaded the driver before the fix and continues to progress with its original broker. A later launcher will consume the fix.

## Standalone Puzzle Producer

Space pass `wXLEQHM` completed 703 units, including 550 from cache, before its old broker blocked the 2,795 MB Stdio binary mutation unit on a redundant 747 MB request. The stalled owned process was cancelled so the next component run can consume the broker fix. Building Puzzle first keeps that engine prerequisite independent of further Space source edits. A direct run of Puzzle's child script refused to start because it requires the original parent Script invocation. The project's `@semio-tech/puzzle-plugin:wasm` target supplies that invocation through the registered `repo:script` executor.

A broad target invocation was cancelled during graph preparation in favor of the documented owner-only `repo run '@semio-tech/puzzle-plugin:wasm:prototype' --exclude-dependencies`. The owner-only run granted 2,048 MB, passed Nx authorization, entered the Wasm producer and admitted all 1,296 planned source units, covering 11,161 read files. It then started `wasm-pack` under the one-job retry settings.

The root playground checks for the Puzzle products-store artifact marker and all four published bindings. The ordinary `s` path can reuse a successful publication of the standalone target. It does not depend on a generated package under the source owner. See `puzzle-root-publication-audit.md` for the underlying delivery check.

## Live Prototype Readiness

The official `stagedComponentFacts` and `preparedComponentVerdict` read against the generated workspace catalog returned GIS `unattested/sources-missing`, Stdio `stale` with 70 changed files, Stdio Text `stale` with 25, and Space `stale` with 22. All four have a shared module directory, matching descriptor, bridge and artifact marker. The missing or stale attestations mean that those files cannot establish current-source browser readiness. The Puzzle products-store path lacked its marker and all four files. The readiness check is retained as `prototype-readiness.ts`.

## Snapshot Progress Wording

The named Puzzle task records a source digest and executes in the live workspace. `repo run` used to describe that event with the text for commands that execute from a frozen tree. The English and German notices now distinguish the modes. A neutral fixture and SQLite selector reproduced the bad digest message and passed the corrected regression. The graph-owned `s` target also uses digest mode, so switching to it would not eliminate live source drift. See `snapshot-progress-wording.md`.

The final wording passed the focused test again with nine assertions under the pinned Bun binary. The registered runner's 2,048 MB capacity request was cancelled while it waited beside the active Puzzle build.

## Puzzle Retained Export and Isolated GIS Runtime

The one-job Puzzle retry ended in compilation rather than a capacity cancellation. The current retained Puzzle2D export fails with five unresolved `store::os_store::snapshot_read` references and three missing `Send` bounds on the retained serializer job. The Puzzle products-store path still has none of its five required files. The live GIS module is unattested. Stdio, Stdio Text and Space differ from their latest receipts by 80, 35 and 32 sources, respectively.

An isolated prototype GIS3D launch using the normal React launcher acquired a 2,048 MB command reservation, staged the two-plugin session and admitted all 1,325 Cargo source units with one local compiler job. The local component pass requested another 2,631 MB against the host memory floor. It prepares the actual GIS and Stdio closure and consumes the corrected component memory broker. A dependent browser runner waits on the live launcher and starts the Terrain demo and exchange checks once port 6083 serves the playground. No browser listener or acceptance result is available yet.

Puzzle retained export now references snapshot reads through its existing OS kernel dependency. The owned serializer contract now explicitly requires `Send` so browser builds retain the same thread-safety guarantee required by artifact command work. The three serializer implementations found are Puzzle's generic owned JSON export, Drawing's owned export and the Drawing terminal test implementation. A compile-time assertion covers the Puzzle retained work. Process inspection confirmed the earlier Cargo request for the same package targets the host. A separate bounded `wasm32-unknown-unknown` check has therefore been requeued. The Wasm producer uses a separate compilation lane and cannot assume the host check warmed its target units. See `puzzle-export-send.md`.

Pass `wqr9BJo` acquired the GIS3D launch's 2,631 MB supplementary grant after about two minutes, for 4,679 MB total. It completed the second source check and began local Rust compilation. Its first progress reports recorded 59 and then 98 completed units. No component had reached staging at that point.

The next checkpoint recorded 314 completed units, including 147 reused, and an active local compiler. The launcher had not opened port 6083. The separate Puzzle Wasm check acquired its 1,536 MB orchestration grant and began compiling its first Rust units. The earlier host-only process ended without an attributable terminal report. See `puzzle-host-check-evidence.md`.

At the 13-minute native build checkpoint, local GIS and Stdio compilation had completed 467 units, including 163 reused, with one compiler active. The dependent browser runner was still waiting for the listener. The Puzzle Wasm check continued past a 48 MB growth wait into additional prerequisites. It had yet to reach the Puzzle retained crate.

## GIS3D Store Codec Source Drift

The recorded graph roots are GIS and Stdio, both `wasm32-wasip2` cdylibs using the prototype profile with LTO off and `opt-level=s`. The Cargo pass reported E0599 in the retained `semio-os-store-codec-registry` snapshot. Its `writing.rs` called `issuer_identity` on an `OriginalWorkActionIdentity`. The live codec source no longer contains that call and the file is shorter than the failing source span. No additional change to that live codec was made. Cargo kept going on independent units, reaching 506 completed, and has not yet returned an overall exit. The root launcher supports retry on detected concurrent edits. The browser runner is still waiting for the same launcher.

The recorded primary error span maps to the correct live file after resolving the package-version prefix and `../../`. The live file was modified during Cargo. The driver gates its immediate diagnostic drift check on single-package link withholding, which excludes this two-package pass. A pre-link retry improvement is under development. The active pass can still qualify for the existing post-exit retry and continued warming independent units, reaching 552 completed. See `gis-failed-span-drift-audit.md`.

A reachability query on the recorded Cargo graph confirmed both final packages require the failed Store codec. The old pass had completed at least 575 units and still had no staged components. Its owned launcher was cancelled with exit 130 and the same constrained normal GIS3D launcher started a warm retry against the live Store source. The browser runner now follows the replacement launcher PID 24327. The independent Puzzle Wasm check remains active.

The new warm-pass guard checks authenticated failed primary spans before any link for both single- and multi-package passes. It preserves the retry budget and existing partial publication behavior. The adjacent failure-churn suite passed all 40 tests and 137 assertions. The driver-level fixture did not pass. One attempt reached source drift and failed, and macOS refused disk-image creation on later attempts. See `multi-component-failed-span-retry.md`. The replacement GIS launcher has acquired its 2,048 MB reservation and started preparing generated inputs.

Warm pass `wIeHcrF` admitted all 1,325 Cargo source units and found 3,165 MiB of existing output in its shared build directory. It now requests 1,969 MB of supplemental compiler memory, compared with 2,631 MB in the previous pass. No component is staged. The corresponding Puzzle check continued through manifest, archive and geometry prerequisites after its per-unit grant wait.

The host admitted the 1,969 MB request after roughly five minutes, bringing the two live GIS reservations to 4,017 MB. The pass moved into Cargo planning with that memory held. The Puzzle Wasm process remained active and reached the UI runtime reconciliation prerequisites. No browser listener or final component result was observed at this checkpoint.

The warm pass emitted a new `compiler-artifact` record for `semio_os_store_codec_registry` with `fresh:false` and two output files, then compiled downstream Store engine crates. This verifies the replacement input passed the exact compile that previously raised E0599. It does not yet verify the final GIS or Stdio link.

The separate `wasm32-unknown-unknown` check advanced past `semio-os-io`, which declares the strengthened owned serializer trait. The check continues into dependent crates. That result verifies the trait declaration compiles for the browser target. The concrete Puzzle and Drawing implementations still require their own compiler evidence.

The warm GIS3D pass also emitted a new two-output compiler artifact for `semio_s_artifact_stdio_binary_mutations`, the unit that stalled in the earlier Space run when the broker could not see its supplemental allowance. The GIS3D pass did not report the same redundant per-unit request for that package. By this checkpoint the pass had 134 newly compiled and 565 reused units, with neither final component staged.

## Shared Compile Slot Queue

At 153 newly compiled and 567 reused units, the warm GIS3D pass paused at the Stdio XML test crate. The active unit's lane recorded an open remote-cache breaker followed by a compile-slot wait. The shared claim ledger showed two older one-slot waiters, occupied slot 0 and free slot 1. The ten-slot GIS wrapper would have been eligible for slot 1 but the queue allowed only its global head to try. The Puzzle Wasm check continued through PDF prerequisites. The queue correction is under development. The active build and other slot holders were left running. See `slot-queue-head-of-line.md` for the process and ledger evidence.

Both immediate and queued slot acquisition now preserve FIFO among the waiters eligible for each slot. Tickets carry their eligible prefix width. Malformed ticket records reserve the full prefix until they are released or reaped, and locks are still acquired atomically. The neutral fixture reproduced the original block and passed after the change. The ticket suite passed six tests and 11 assertions, and the adjacent alone, deadline, wedge and recheck suites passed 20 tests and 359 assertions. Already sealed compiler wrappers retain the old behavior. The active GIS3D pass resumed under its existing wrapper and continued into Stdio archive, value and PDF crates. See `slot-eligible-fifo.md`.

## Terrain Measures Probe

The newer Terrain refresh separates the body request from section refresh. The existing diagnostic demonstrates body rendering but leaves the earlier Measures section trap unresolved. `ScopedWindowView::drop` still returns the aliases through the same `OrderedMap` assertions. The mounted regression `window_sections_project_while_the_host_utility_register_is_populated` exercises two windows and a populated host utility register. The existing browser probe has variants that remove the register or roster from the Measures request. These checks require a fresh runnable component, and neither has produced a new result in this pass.

## Map Snapshot Output

The active GIS3D warm pass emitted new two-output Cargo artifact records for the Map demo asset, snapshot records and snapshot schema. At the 82.1-minute checkpoint it had compiled 369 units and reused 572. Neither launch component had staged. The browser-target Puzzle check had passed earlier Drawing dependencies and continued into Puzzle 3D I/O. Both compiler handles were active and GIS3D had yet to accept a browser connection.

## Map Editor Wasm Compilation

The active GIS3D warm pass emitted new two-output Cargo artifact records for the Map mutations, tile coordinates, inferences, windows, artifact runtime and 2D editor. The `wIeHcrF` Cargo pass targets `wasm32-wasip2`, so these records prove compilation of those crates for the launch component. At 96.6 minutes it had compiled 467 units and reused 572. Both component links and live browser rendering were still pending.

## Puzzle Browser Target Check

The repository Cargo check for `semio-s-artifact-puzzle-2d-retained --lib --target wasm32-unknown-unknown` compiled the retained crate and exited successfully after 121 minutes, with 1,288 tracked units and no Rust compile errors. This verifies the actual affected crate against the browser target after correcting its snapshot read import and strengthening the owned serializer job Send contract. The canonical `@semio-tech/puzzle-plugin:wasm:prototype` producer was then started with one Cargo job. It initially queued for a 2,048 MB reservation. Normal shell startup still requires its published browser package. The GIS3D component pass continued independently.

The producer cleared memory admission after about six minutes. Its graph slice returned after checking both owners, and Nx invoked the actual `wasm:build` stage. Package publication is still pending. The GIS3D warm pass reached Terrain inference compilation in parallel.

Cargo subsequently emitted fresh two-output Terrain compiler artifacts for its descriptor, inference, operations and schema crates in the same `wasm32-wasip2` pass. The canonical Puzzle producer admitted all 1,296 Cargo source units and entered the local `wasm-pack` compiler. Neither build had published its final artifact at this checkpoint.

## Puzzle Source Verification

During compilation, the watcher reported two deferred digest mismatches in OS Store Rust files. The Wasm producer permits these notices only when the retained witness contains the admitted bytes. Its final proof checks consumed-source checksums in Cargo dep-info before publication. A mismatch or missing proof raises a concurrent-edit failure and requires readmission. The current build continued compiling and the proof was still pending. No package was published at this checkpoint.

## Launch Component Unit Coverage

Matched live Cargo artifact records against each root dependency closure in the actual `wIeHcrF` unit graph. At around 20:02 UTC, 14 of 782 GIS and 95 of 1,103 Stdio reachable `wasm32-wasip2` build units had yet to emit matching artifact records. The match used package ID, target name and kind, Cargo feature list, and target directory. These counts exclude host build units and packaging and do not estimate link time. Neither component had staged.

## XLSX Wasm Symbols

The active `wIeHcrF` compiler emitted E0432 for the obsolete `validate_cell_edit_worksheet_root` re-export in XLSX base mutations and E0425 for the omitted `XlsxWorksheetAuthority` and `validate_cell_edit_worksheet_location` sibling exports used by canonical edit. The current source still exhibited all three errors. The boundary repair is underway. The existing Cargo pass continued compiling independent units after those diagnostics, and no component had staged. Puzzle compilation remained active in parallel.

## Linked GIS Component

The `wIeHcrF` pass emitted matching artifacts for all 782 reachable GIS `wasm32-wasip2` build units, including the final component. At 180.1 minutes its launcher reported one of two components staged and a stage activity still running. In the Stdio branch, the earlier XLSX and model-member errors left 11 target units without outputs. The shared source now contains the XLSX boundary repair and the checked model-member APIs, so a fresh pass must validate them. No browser listener was observed. Puzzle also moved past its admission wait and began opening the graph store for its failed-run input comparison.

## Fresh Source Retries

The `wIeHcrF` execution report classified Stdio’s failed pass as a changed XLSX mutation input. The original GIS3D launcher refreshed its catalog and re-entered component preparation with current sources. The failed run emitted a 182,603,644-byte GIS component, but no browser listener. The Puzzle graph service returned the post-failure plan and the producer exited 1 without a rerun. A new canonical warm producer started with the live document-media lifecycle fix, one Cargo job and a 2,048 MB reservation. No browser package has published yet.

No successful unit record for the corrected XLSX base-mutations boundary was found in the scoped local cache lanes. Prior successful records predated the repair and used different source identities. The fresh `wfp2G1b` run admitted the crate’s sources but was still waiting for the host’s supplemental compiler grant, so those earlier artifacts do not establish that the current repair compiles.

The current `wfp2G1b` run emitted a new `semio_s_artifact_stdio_xlsx_base_mutations` library for the `wasm32-wasip2` prototype target, verifying the earlier boundary repair in the actual Stdio compiler graph. The component launcher has yet to publish Stdio.

The fresh `wfp2G1b` component pass emitted a newly compiled `semio_s_artifact_stdio_semio_model_member` library for the `wasm32-wasip2` prototype target (Cargo `fresh: false`). The earlier missing API diagnostics did not recur at this checkpoint, verifying the shared member-open API fix in the actual Stdio build graph. Complete Stdio linking and publication are pending.

## Stdio Linked in the Fresh Pass

The `wfp2G1b` pass emitted a newly compiled 239,518,848-byte `semio_hub_stdio_component.wasm` and began artifact capture under the real playground launcher. The final GIS unit was waiting for a 3,763 MB compiler admission. Neither component’s final launcher publication nor browser availability was established at this checkpoint. The focused Wasm source-proof and capture-cleanup regression suite also passed 12 tests with 145 assertions.

The same launcher then reported one of two components staged, with the Stdio artifact present and GIS the only Cargo root without an emitted component. GIS link admission remains pending at about 3,763 MB plus the host safety margin.

## Both Components Staged

The active `wfp2G1b` build emitted a newly compiled 182,630,454-byte GIS component. The launcher reported two of two components staged with one final activity running and no Cargo error diagnostics. The loopback server and Playwright acceptance had yet to start. The Puzzle producer remained in the post-failure graph replan.

## Transfer Detected a Concurrent XLSX Edit

Both `wfp2G1b` components linked, staged, produced descriptors and transpiled. During provenance transfer, the launcher rejected a changed physical source file in the XLSX base diff crate. The authoritative report recorded 880 compiled units, two staged components, twelve stage runs, 18,895 provenance files and one failure. The original process automatically re-entered source admission; it had yet to open the browser listener. The rejected transfer is separate from the corrected XLSX mutation and model-member compiler errors.

## Normal Shell Launch

After the transfer failure, the GIS3D launcher entered automatic source re-admission, then terminated with exit 1 during Cargo-owner preparation because the graph admission memo could not import `createPackedRowListBuilderV1`. Its browser runner also exited 1. The next standalone Puzzle retry hit the same missing export and was terminal before Cargo. A concurrent edit restored the implementation and declaration; the fresh Bun named import, independent SQLite sort oracle and existing admission-memo consumer tests passed.

The active run now uses the normal `dev playground s react prototype` root entry point with the already verified emitter pin, one Cargo job, a 2,048 MB launcher reservation and local execution. It owns Space readiness and the canonical Puzzle Wasm producer when required. An independent Playwright runner is waiting for HTTP 6070 and will exercise first activation, a warm rerun and private Space Index creation. No standalone Puzzle retry is running in parallel.

The active normal-shell Space build (`wXhYswb`) admitted 801 source units. The host grew the memory grant to 6,546 MB for the final implementation library. That library compiled successfully after a measured 3,691 MB peak. Cargo had emitted outputs for 675 of the 676 reachable `wasm32-wasip2` build units at that checkpoint, with only the final component root pending and no reported errors.

The normal-shell build linked a new 153,189,205-byte Space component and emitted outputs for all 676 reachable `wasm32-wasip2` build units. The launcher reported one of one components staged and a browser preparation stage still active. Final publication, Puzzle preparation and the browser listener remained pending.

The normal-shell Space driver completed compilation, staging and provenance work with zero internal failures (11 stage runs and 5,284 provenance files). The surrounding launcher then rejected a length change in the admitted `🌎️hub/Cargo.toml` and automatically refreshed source and session inputs. The same normal launcher remained live. Puzzle and HTTP readiness were still pending.

In the fresh Space retry `wvAYi9Y`, Cargo reported an unresolved `crate::schema::snapshot::validate_xml_boundary_parts` in the Stdio XML schema diff consumer. The compiler source span is the base `schema/🔺️diff/🦀️.rs` at line 22. The active launcher was still live after the diagnostic. Current source and the actual declaration boundary are being checked before any repair or retry.

The live XML snapshot crate now explicitly re-exports `validate_xml_boundary_parts`. The source-bound fixture failed before the edit and passed afterward, and an independent pinned Rust linkage check compiled the exact signature, snapshot re-export, schema glob and consumer import with stub model types. The original launcher had already started a warm in-lane pass at approximately 00:49Z, before the export edit at 00:51:23Z. The linkage check does not establish a successful Space component build with the corrected sources.
