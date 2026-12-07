# Framework Performance Results

## Browser component staging

Instance seeding has no publication callback. It now verifies the private staged directory once, then publishes without an intervening asynchronous operation. Callers with a publication callback still verify the bytes before and after the callback. Failed verification preserves the previously installed directory and receipt.

The benchmark used the existing Windows browser package with 61,511,378 bytes and digest `8194716c4a193281af25d7d11dd24bd07a8b28f513ddd0340a2ff41ec9d19db8`. It supplied the already verified source digest to the actual staging API, which mirrors instance seeding. Each sample verified the expected digest on a fresh instance destination.

- In sequential runs, median wall time went from 132.5 ms to 91.2 ms across six samples per version.
- In an interleaved comparison against a no-op callback that retains two verifications, the direct path used 71.7 ms median CPU and the two-verification path used 120.2 ms. Median wall times were 196.9 ms and 234.9 ms. The two native builds continued during measurement, so wall time varies with contention.
- One staged verification reads and hashes 61,511,378 fewer bytes per instance publication of this package. The filesystem may serve those bytes from memory.

The focused instance suite passed nine tests with 97 assertions. The long two-server browser case was skipped at the default test level. The fixture checks an incorrect source digest and a staged mutation between the callback's pre- and post-checks. Python hashlib and Ajv independently validate the digest and lease fixtures.

Reproduce the paired benchmark from the workspace with the repo-pinned Bun and `benchmark-browser-staging.ts --control` after the fixture source package is present.

## Checkout capture

Capture now creates each private staging directory once per traversal and invalidates its directory witness before a retry. The private destination also refuses preexisting untracked leaves and replaces only leaves from the current capture attempt. The focused run passed nine tests. The 3,000-file synthetic bench measured about 19% lower mean wall time. A follow-up reduced directory-creation calls before sealing. On the synthetic 3,000-file tree with 1,200 empty branches, the separately sampled median dropped from 1092 ms to 511 ms. Thirteen focused tests passed. [Snapshot Capture Performance](snapshot-capture-performance.md)

## Provenance ordering

Native provenance precomputes each row's UTF-8 sort key and returns the canonical row order with its digest. Component sources reuse that ordering and remove a duplicate sort. On the exact 20,344-row Windows source roster, sorted input took 26.31 ms before and 11.03 ms after. Shuffled input took 180.74 ms before and 21.51 ms after. The independent Python and Noble SHA-256 checks matched the unchanged digests, including stable ties and Unicode. The ordering test and 13 component-source tests passed. [Provenance Sort Performance](provenance-sort-performance.md)

## File-scoped typecheck

The native planner now deserializes ordinary cached importer rows into typed values and saves the index only after a change. The language-neutral fixtures passed an independent SQLite JSON1 check. A managed native test and timings are pending. Full source capture and compiler admission remain outside this optimization. [Typecheck Index Performance](typecheck-index-performance.md)

## Scoped Cargo lock updates

An exact offline lock update of one named package now ignores unrelated TypeScript edit-health failures while retaining the Rust gate, workspace checks and cancellation. The earlier real command spent 120 seconds on that unrelated wait. The scoped fixtures passed two tests and 63 assertions, and SQLite independently agreed with nine new input vectors. A complete wall-clock lock update after the change remains unmeasured. [Cargo Lock Health Scope](cargo-lock-health-scope.md)

## Component snapshot authority

The managed prototype component path now plans, reads target metadata, and compiles from its authorized held source while publishing through the live workspace's owned artifact store. Prototype iteration holds an existing named snapshot or captures one before building its final plan. This addresses the source drift that cancelled a 90-minute live Sourcing attempt. The focused Bun suites passed 17 tests and 175 assertions, including the independent Ajv and TOML checks. The real managed iteration is under way. [Component Snapshot Source](component-snapshot-source.md)

## Component snapshot lock settlement

Independent component captures now limit lock resolution to proven Cargo workspaces, including the descriptor emitter. The actual Sourcing snapshot inventory contained 192 candidate workspace roots under the previous policy. The validated Sourcing plan requires two. Uncertain plans retain full settlement. Seven focused tests passed, including an independent Python oracle. The synthetic resolver benchmark reduced 24 calls to two. The active Sourcing capture preceded this change, so actual Cargo wall-time savings still need measurement. [Scoped Snapshot Lock Settlement](scoped-snapshot-lock-settlement.md)

## Capacity startup reliability

A duplicate local declaration stopped the Repo CLI. The repair separates the graph load calculation from explicit light-request queue admission. Seeded inputs now carry the process start fields their generators emit. The focused suites passed 40 tests and 4,173 assertions, including the independent schema and decision checks. [Capacity Startup Recovery](capacity-startup-recovery.md)

## Remaining bottlenecks

The current native work continues to spend time waiting for compiler grants on the 16 GiB host. A clean admission redesign should keep grant accounting under one stable host authority, rebook live reservations when that authority changes generation, and separate measured dev-listener residency from transient compiler grants. The active reader counted the older listener reservation at its full 4,608 MB even when its previously sampled process tree used about 3,100 MB. Link steps still require measured peak admission. A source-capture speedup and smaller hashing costs do not predict the elapsed time for release linkage. The existing Hub and Sourcing acceptance jobs remain bound to their exact artifact owners and still need to finish.

Prototype browser materialization acquires a separate vendor reader and scratch copy per module. Cross-module hash reuse needs a provider that holds one immutable vendor generation and attests each scratch copy. [Vendor verification scope](vendor-verification-scope.md)

The three Sourcing extension crates each depend directly on the full curation artifact to name and serialize module catalog contributions. A schema-owned catalog contract for typology, object kinds, and geometry recipes would cut the known curation-to-ZIP-to-binary-editor dependency path while keeping mesh realization in curation. The schema and all three producer and host consumers need to move together. This refactor would change inputs for the active pinned build.

## Snapshot source-row loading

Source proof readers now project file paths directly to SHA-256 inside the existing validated parser. The verification route still keeps executable bits. Both use the same path, value, UTF-8 and duplicate checks.

Five interleaved pairs on the 177,786-file newer held roster measured median wall time 183.0→158.8 ms, CPU 209.6→182.5 ms, and Bun process peak RSS 360.5→314.8 MiB. Control loaded the sealed pre-change parser from that same cut. Earlier unpaired samples under different concurrent build load had worse optimized wall and CPU despite lower memory, so the interleaved result is the better comparison. Both paths returned the exact same row count and ingress digest.

## Framework work with the largest expected impact

1. **Reduce the descriptor emitter's compile closure.** Extract the owned compile, describe and codec validation entry points behind the existing runtime boundary. Keep fuel, wall-time, output provenance and executable receipt validation where the owner enforces them. Record the lock-resolved graph and compiled units before and after each extraction. The older interrupted emitter spent 7,025 cumulative seconds compiling 531 units, so this has direct evidence of scale. [Descriptor emitter audit](descriptor-emitter-performance-audit.md)
2. **Make exact owner plans cheap to select.** Persist a sealed owner-to-target plan with target policy, resolved dependencies and source custody as part of graph publication. Let exact dry-runs, scoped tests and warm dev commands read that artifact. Rebuild only the owner closure when its input observations change. The observed one-target dry-run scanned 3,677 implementation files and requested 4 GiB before doing useful target work. [Scoped run planning](scoped-run-planning.md)
3. **Keep one immutable build generation through serving.** Separate immutable source, native outputs and activation receipts from aliases. Publish a complete and independently verifiable roster before changing a serve lease to ready. Reuse unchanged unit and browser receipts between captures without weakening the provenance check. This removes repeated source-digest failures caused by unrelated live edits and gives the browser a stable target. [Retained cut audit](retained-cut-current-audit.md)
4. **Keep scheduling adaptive and observable.** Record the exact cause of each concurrency cap, actual process peak and remote worker eligibility. The newer descriptor received five slots when the launchers stopped imposing one, and admission still accounted for memory growth. Publish progress by capture, admission, compile, link, publication and teardown, with terminal owner receipts. Current compile-event counts alone cannot predict a rare large link or distinguish an exited test body from its enclosing process. [Compiler admission audit](compiler-admission-resource-audit.md) [Native test lifecycle audit](native-test-lifecycle-audit.md)
5. **Make shared cache maintenance reflect actual reuse and reclaimed bytes.** Registry snapshots should use producer-owned evidence and be checked again only where a stale decision could retire a live artifact. Preserve the active link and generation pin invariants. Measure soft disk sweeps and increase retry delay after verified low yields; keep hard requests eligible to preempt maintenance. Offload through a matching toolchain and transfer only exact declared inputs, with an explicit bounded native fallback. [Disk reclamation audit](disk-reclamation-performance-audit.md) [Offload availability](descriptor-offload-availability-audit.md)

## Independent verification of copied source

When a native batch observer is absent, source verification now hashes up to four files concurrently with independent buffers. It still reports progress in order, compares the same physical hashes and file modes, detects absent and extra paths and validates the recorded links. Cancellation drains the active bounded batch. Immutable metadata reuses the already computed inventory digest.

Six interleaved pairs on an exact 2,400-file synthetic snapshot measured 912→424 ms median wall time and 616→543 ms CPU. All samples returned the same digest and empty changed/extra sets. An earlier eight-file batch dropped wall time from 336 to 134 ms and increased CPU from 463 to 557 ms in a different window. The four-file batch is the selected default. The paired fixture is reproducible with `snapshot-verify-benchmark.ts`. Live overlay proof timing after the change remains pending. [Retained overlay audit](sourcing-retained-owner-overlay-audit.md)

## Scoped dependency repair

A scoped sync now uses the exact transitive owner closure for the build and verification batch. It can restore a missing provider before verifying its consumers and reuses an existing exact generation when possible. The isolated missing-provider and already-ready cases passed separately. The live all-owner retry restored cached payloads from the fleet, and the subsequent receipt republish finished without changing the Bun lock. The package checks verified all 12 React bindings resolved to one current provider. [Dependency publication diagnosis](dependency-missing-owner-diagnostic.md)


## Retained dev retry measurements

The instrumented retry measured 81.3 seconds for the private copy and 32.0 seconds for strict output proof. These wall times exclude the earlier full source proof, post-proof symlink containment, dependency binding and Cargo preparation. Structured progress alone wrote 1,280 copy events and 696 proof events. The console also formatted human-readable updates after the elapsed threshold. Intermediate progress now publishes at most once per second. It still checks cancellation and yields every 256 entries and always reports the phase start and successful finish. Ten focused timing and real-overlay tests passed with 67 assertions. The published timings above are from the earlier uncoalesced run. The next real launch produced 104 structured copy events and 39 proof events, down from 1,280 and 696. Its copy took 107.2 s, and its strict proof took 39.0 s under different contention. This establishes lower log volume, with no measured real-run speedup from coalescing. [Overlay audit](retained-overlay-audit.md)

The exact retained source declares 1,935,347,949 bytes. The overlay holds a 20 GiB floor, so the launch needs 23,410,184,429 bytes available at admission. One retry refused before copy. Another started after a duplicate test snapshot was stopped and its space returned. Disk-admission errors now report available bytes, source bytes and the reserved floor. The two focused tests passed with 14 assertions, including the independent SQLite capacity calculation and actual denial before allocation.

Edit health also competes for local compile memory. A real TypeScript check held a 4,096 MB grant and briefly delayed native unit growth, with the host later entering critical memory pressure. A persistent TypeScript program per canonical project, with size and idle bounds and exact edit invalidation, merits measurement against the current per-selection child process. Reused observations must cover deleted files, resolver inputs and authored project boundaries. [Edit-health capacity audit](edit-health-typecheck-capacity-audit.md)

The ticket benchmark compared the current filter-based copy with a four-way prototype on a 6,000-leaf tree. Current copy took 1,644 ms and 1,241 ms in opposite execution orders. The prototype took 742 ms and 592 ms. Independent verification matched file bytes and sampled modes, relative and dangling link text, and root cache exclusion. No production copy path changed. A portable replacement must preserve private directory custody and link handling, avoid source-path races, and settle all workers under cancellation before deleting the private destination. [Clone options](retained-overlay-clone-options.md) [Overlay audit](retained-overlay-audit.md)


## MCP executable staging

The launcher stages a private executable copy for each MCP publication. The staged executable is 615 MB. Existing session teardown removes its staging tree during normal exit. An interrupted publisher can leave its system temporary files, and refreshes retain earlier copies until session teardown. Verified process and filesystem observations allowed removal of 12 abandoned single-payload directories, recovering about 7.38 GB of allocated blocks. The actual Sourcing disk admission was waiting with its original threshold, then advanced to copying after the first 1.85 GB was recovered.

The clean lifecycle owns each staged copy through the child process that can still launch or execute it, retires completed copies promptly and reclaims abandoned stages only with proven owner and child identity. Staging and quiescent cleanup should share the same ownership evidence. Current unmarked temporary paths need independent process and open-file checks before any manual deletion.


## Repeat work within retained Cargo preparation

The real retained launch ran the same schema and conversion generators in each of four Cargo selections. One observed selection reached about 600,000 ordered filesystem operations while the planner repeatedly invalidated owner inventories after recipes. The batch now stores proven recipe observations under the exact live retained bridge and ties each key to its owner manifest, package manifest, working directory, script and arguments. A reused recipe revalidates the full observation and preserves provenance without repeating execution or invalidating the inventory. The focused replay suite passed 12 tests and 69 assertions. The real retained owner was already running the previous planner, so there is no production speed measurement from this retry. [Recipe memo authority](retained-cargo-recipe-memo-authority.md) The batch now also drops the authenticated snapshot row index when it retires, before emitter and component compilation. A later replay authenticates the rows again. The replay suite passed 12 tests and 70 assertions, and a separate regression covered both successful and failed batch retirement. Heap savings have not been measured. [Retained row lifetime](retained-recipe-row-lifetime.md)

A complete cut-qualified package index is the next larger reduction. The browser component plan indexes only component packages and cannot prove that a same-name Cargo member does not exist. Reuse should preserve all owner candidates, package-name ambiguity, scoped dependency closure and generated-manifest invalidation. An index can be benchmarked against the current complete Cargo owner walk before it replaces discovery. [Retained Cargo index design](retained-cargo-selection-index-design.md)


## Resident graph plan handoffs

The system temporary plan directories contained about 1,041 MiB of graph-service slices. About 699 MiB was older than one day. The resident service sweeps its own implementation tag, and descendants can receive a slice reference before they read it. Closing the reader-lifetime gap requires a lease issued before the handoff and retired at the last reader. Then the sweeper can enforce one budget across implementation tags while retaining in-flight plans. No cache files were removed from the sampled graph handoff directories. [Resident plan reclamation audit](resident-plan-spill-reclamation-audit.md)

## Standalone Sourcing Wasm build at 09:13 CET

The standalone EAE owner completed one staged component in 3,237 seconds, with 965 compiled and 539 reused units. This run selected native execution and restored four cached units from the fleet. Its local compiler units consumed 1.26 CPU-hours and host mean CPU was 62.7 percent. The timeline recorded 3.36 GiB peak swap and roughly 268 seconds in four memory-blocked windows. The viewer, editor and Sourcing libraries each had an approximately 0.6 GiB admission estimate and reached 1.83–1.97 GiB. Global CPU cannot be used to infer available compiler concurrency under these conditions.

After the final compiled unit, the model and transpilation branches already overlapped. Transpilation took 90.13 seconds, describe took 58.59 seconds, browser materialization 16.23 seconds, and compile-to-finish tail was 112.6 seconds. The summed 236.8 stage seconds include overlapping work. A one-component build has no second component compile to overlap against. On a multi-component build, the driver supports staging of individual linked outputs during compilation when source retry, fleet and storage contracts allow. Measure overlap from the real four-component run before changing these gates.

Provenance observed 9,088,194,232 body bytes across 4,849 file identities and verified every file again before committing the release. The second body read cost 34.88 seconds in the observed final recheck stage, inside the parallel tail. A durable immutable capture of the exact compiler artifacts could remove the duplicate body read on later consumers only if the capture protects file identity, bytes, and source custody through release. Retain the final independent verification for unsealed or live inputs.

The native report's critical path showed just the final 146-second linked crate even though it started 2,978 seconds into the run. The report's unit records contain a Rust extern alias whose Cargo fingerprint differs from the internal artifact identity of the observed producer, so this path is incomplete. Repair the alias joins from exact observed producer identities and identify unresolved links in telemetry. No timings in this section imply an end-to-end startup speedup.

## Browser Wasm input identity at 09:20 CET

Debug stripping already returns the original byte view when nothing changes. The transpile stage now hashes that view once, derives both identities from the same observation when identical, and keeps only digests and byte count across the asynchronous cache and compiler work. Changed byte views still receive separate SHA-256 digests and the existing post-transpile input recheck is preserved. Cache inputs are unchanged.

On the exact 306,861,605-byte linked Sourcing Wasm, seven alternating pairs returned the same raw and stripped receipt digest. Median hashing and strip time was 263.1→127.0 ms wall and 245.8→122.9 ms CPU. The measurement excludes the filesystem read, native transpilation and publication. Reduced buffer retention across asynchronous stages is a code-level improvement, with no measured process RSS delta. The in-flight retained run loaded its earlier captured source. The eight stripping and stage-key tests passed with 38 assertions. JSON fixtures cover unchanged, changed, nested and re-encoded inputs and cross-check both SHA-256 values with Python hashlib, alongside the existing WebAssembly execution oracle.

## What the actual Rust graph can share

The four CF Wasm unit graphs contain 978 units for the main component and 949 for each extension. Across all four they share 946 structural unit identities and 10,522 structural dependency edges using their exact Cargo package identity, target, platform, mode, features and profile. That establishes candidate sharing, not equivalent binary keys. Validate declared build-script environments, selected locks, toolchain, exact source rows and dependency artifact identities before reusing a compiled unit. Instrument actual Cargo-fresh, local wrapper, fleet wrapper and new compiler outcomes before measuring a production saving.

Within the main build, 155 compiled crates under the Semio artifact family took 1,853.4 seconds of local compiler CPU. The Sourcing editor and viewer consume the typed 18-dialect member roster and curation validates the kit snapshot and child identity. Extract the existing roster and create/open entrypoints to a dedicated composition-owned crate as the first incremental dependency split. Preserve all dialects and compare the resulting unit graph and bilingual browser flows. Some heavy crates labelled tests actually export production artifact definitions and codecs. Removing them as dev-only dependencies would break production.

## Exact source and artifact verification

Component plan and declaration projections now check their borrowed source authority once per synchronous projection. Both specialized routes already verify the token, selected root, invocation, control and physical custody. The common route still refuses overlapping prepared and retained authorities before dispatch. The browser root lookup uses the cut returned by its verified declaration instead of repeating the same check. Eight tests passed with 142 assertions, including a real held Cargo batch and an independent SQLite check of the expected custody calls. The focused count regression failed before the change with two calls and passes with one. No production wall-time saving has been measured.

Browser publication now compares the closed receipt with the exact digest and length roster collected by the retained artifact reader. The physical reader and its explicit before/after and final rechecks continue to hash and validate bytes during publication. Removing the duplicate receipt comparison read saves one whole module extent per publication. The real custody tests passed with 12 assertions, matching the prior independent disk verifier and rejecting both mutation and same-byte inode replacement. The in-flight dev cut uses its earlier stage implementation.

The exact linked main Wasm contains 764,668 defined functions across nested cores and 286.9 MB of core code sections; core data sections account for 18.0 MB. The artifact is already debug-stripped. Reducing the runtime closure and monomorphized browser output is more promising than adjusting debug stripping. Keep separately measured compile/link, size, transpilation, browser first interaction, and memory benchmarks for the prototype and release profiles.

The [critical-path audit](native-critical-path-evidence.md) reconstructs 35 segments across 3,044.665 seconds from the completed EAE run. All 32 compile-to-compile links on that path match the captured Cargo graph independently; the wider 11,311 reconstructed owner links remain labelled inferred. The [four-pass audit](sourcing-cf-four-pass-unit-sharing.md) confirms the shared lane still assigns different Cargo target recipe directories. Its proposed scoped sharing preserves each original package selection and lock while deduplicating only fully authenticated compiler unit keys.

The canonical EAE browser receipt independently matched all 41 files and 311,575,833 bytes, including final rewritten JavaScript and bridge. Five interleaved comparisons on that artifact measured 270.0 ms median wall for the redundant byte verifier and 0.32 ms for comparing the bound digest roster. Both returned the same verdict. This excludes the underlying physical inspection and the mandatory rechecks. See `browser-receipt-verification-benchmark.ts`.

## Native admission diagnostics

During the actual CF pass, 931–1,126 MB compiler units waited while the local broker showed roughly 4.7–5.7 GB of its accounting budget. An independent host sample showed 778 MB spendable above the memory floor. The budget and physical spendable memory answer different questions. Existing pressure and admission rules remain active. The revised status surfaces the physical, Warden and swap decisions from the same broker sample, with measured headroom when available. It keeps existing progress cadence and does not add a host sample. Unselected queue entries have no physical decision to report. [Admission gate evidence](admission-gate-status.md)

The cache lookup ledger can now filter existing event and lookup rows by Cargo invocation and retry. A scoped analysis exposes lower bounds for local and fleet restores, misses and bypass causes without relying on process time windows. The wrapper retains the identifier separately and removes it from compiler and key environments. [Attempt evidence](unit-cache-attempt-evidence.md)

The active Go launcher does not use the Rust shallow cache status observer. A narrowly routed, freshness-verified portable helper is the next infrastructure change. The routing fixture identifies the valid shallow command boundary and protects deep inspection and mutation ownership. The active executable was left untouched. [Cache status follow-up](cache-status-fast-path-followup.md)

## Retained source preflight and provenance

The active corrected run spent minutes in the serial overlay preflight. The revised path validates captured directory projections in bounded batches of eight and batches held symlink checks. It keeps empty-directory and path-length checks, receipt digest verification, both symlink escape checks, and resource cancellation. The separate 1,152-directory microbenchmark measured 81–147 ms serial versus 24–34 ms bounded across two runs, with serial always first. This includes cache-order bias and does not measure a full launch. [Preflight benchmark](overlay-preflight-performance.md)

The combined regression across selected Cargo locks, registry ancestry, persisted digest authority and overlay preflight passed nine tests and 56 assertions. The persisted memo now supplies no first physical source claim. Same-session claim reuse remains and final transfers separately recheck actual bytes. Future warm-path performance work needs an authenticated immutable source or a measured producer-private store. The present real warm-path cost is unmeasured. [Provenance verification](provenance-recheck-followup.md)

The old owner emitted 7,088 source-admission progress records for 3,544 memo-recalled units in a fixed log sample. In an isolated loop the no-op publisher took 6.8 ms and synchronous JSON output took 178 ms, excluding live transport and backpressure. Progress ordering, subscriber failure and cancellation are observable. The evidence did not support changing that contract. [Progress audit](source-admission-progress-audit.md)

The retained Hub requested compiler grant growth from 2,560 to 3,172 to 3,593 MB for the TXT artifact runtime. The crate's name ends in tests, but it compiles production editor/viewer dispatch, codecs and contribution registration. A clean split would leave protocol declarations and codecs independently reusable, build editor and viewer owners separately, and compile the composed dispatcher only for consumers that need both. Establish ownership and cycle boundaries, then measure same-cut release peak and admission delay with behavioral parity. These grant requests are independent of measured peak and do not yet identify which generic instantiations dominate. [TXT build audit](txt-runtime-compile-split-audit.md)
