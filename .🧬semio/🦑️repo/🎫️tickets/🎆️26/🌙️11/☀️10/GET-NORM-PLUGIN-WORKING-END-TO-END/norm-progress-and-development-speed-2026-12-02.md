# Norm progress and development speed

December 2, 2026 at 14:57 CET.

## What works now

| Check | Observed result |
| --- | --- |
| Norm TypeScript and schema suite | 12,120 tests passed across 23 Bun suites. The retained route contract classified 75 routes across 15 editors. The separate Rust and schema twin comparison found 8,329 identical projections. |
| Main Norm Rust workspace | 872 passed, zero failed across 95 target results on `76335959e849`. |
| Signed prototype publication | All five components published from `f507fcab4142` in 43 stages with zero failures. Play served the five verified component bundles. |
| Play routes | All 15 passed three archive acknowledgements, example switching and return, and actual geometry paint. Panes passed 12 of 15 on that prototype. |
| Remaining pane failure | DIN 4108, DIN V 18599 and EN 1993 stalled while closing a local query. The physical retirement regression for that defect passed with both one-short grants refused and the 6,144-byte release settled once at the exact grant. The prototype was captured before that fix. |
| DIN V 18599 compliance | All 37 checks passed on `105167f69259`, including the two compliant residential examples. |

## What remains and when

The completion gate is a fresh, signed five-component release, a Play run that loads those exact bytes and passes the routes and panes for all 15 standards, and a comparison of the semantic descriptor pairs against prototype. The release has a grant and is preparing its source and compiler inputs. A native test of the window initialization and cancellation paths is queued. The EN 1992 compliance and VDI 3805 typed curve-edit checks also have separate queued native runs. The current native result already proves LocalQuery retirement. It exposed a separate fixture that targeted a formerly large export field. The next run targets an actual partial download-field initialization with an exact one-byte transfer and repeats the underfunded cancellation checks.

Allow roughly **two to five more hours from this checkpoint** if compiler capacity stays available and the candidate passes. This is a planning estimate. A previous cold five-component pass spent nearly four hours in Cargo, and complete warm runs reused their component artifacts. The current build can reuse prior work, but the latest checkout also contains framework changes. The first useful checkpoint is the first staged release component. When all five are staged, the signed Play replay will give the decisive verdict on the three formerly failing panes. If a pane or the profile comparison fails, the specific failure determines the new estimate.

## Problems found and fixed

- The EN 1998 sparse wire schema described six numbers as text. The schema and generated bindings now agree with the Rust producer. EN 1992 and EN 1998 bilingual choice mappings and EN 1990 bridge SLS Rust/TypeScript parity were corrected and checked independently.
- LocalQuery cleanup omitted the parent's depth and left an unsent terminal reply. A separate reader buffer release happened after the receipt had reported completion. The app now consumes the terminal reply, and the reader releases its frame storage during a paid turn. The renderer also retires a late patch whose captured owner has closed or been replaced.
- Native window construction omitted the initial empty values of two boxed media fields. The omission reproduced as a variable crash before the initialization fix. The field inventory now covers all 20 fields, and the native test got through normal opening and closing before finding the stale partial-field fixture.
- Snapshot and build routing could follow a live manifest, lose the machine-state directory, or use stale external test dependencies. Repo now captures the selected nested source, binds the manifest inside that checkout, and preserves the exact native execution and dependency ownership. Publication captures one source tree and verifies the signed roster.
- The compiler image briefly went to zero writable space even though its APFS container had room. The storage gate now reconciles available space before an admission wait, and staging uses a linked copy when supported. The recovered prototype published successfully.
- Debug structural preview exceeded its 250 ms budget. The repaired cache validates changes locally and rejects unsealed fragments. The original timing probe passed at 29.121 ms p95.

## Agents, CPU, memory, and storage

The work used three Terra High execution agents and two Terra Low audit agents. The High agents hit their usage limit until December 8, and the audit turns finished. The main agent continued with the repo and native tools. The fleet did execute compiler units, but its cache later reported an outage. One unit spent 301 seconds outside local compilation while the next hit the same outage. The new attempts disable remote execution and remote unit-cache access while retaining the local cache. The last direct native compile ran 582 units, including 130 local hits, and reached both tests in about 13 minutes of Cargo time.

The Mac has 10 cores and 16 GB of RAM. At the checkpoint, it had about 3.2 GB available, raised memory pressure, and a Repo safety floor of 2 GiB. A separate fleet-managed build was using about 4 GB. The active release reserved 2,304 MB and one compiler lane. The native tests and release have run concurrently when admitted. The checks that currently cannot fit stay queued. Extra rustc jobs would compete for physical memory under these conditions. Earlier overlapping runs were killed by the memory warden. The host had 34 GiB free and the Rust image 28 GiB free at this checkpoint.

## Long-term improvements, in priority order

1. **Use one reusable source snapshot and build each changed component from its own dependency closure.** Keep one held workspace image for consistency. Derive a component's build key from its manifest, consumed lockfile entries, source tree, toolchain, generated inputs and dependent library interfaces. Keep the signature bound to the exact linked output. This lets a Rust or UI fix rebuild its actual consumers while unrelated edits in the 175,000-file checkout leave their caches warm. Measure source preparation time, cache reuse after an unrelated edit, and time to the first signed component.
2. **Make focused native tests the fastest supported Repo path.** A test should select the exact package, target and filter, borrow the same admitted source and native caller authority as the corresponding build, and report test results separately from placement or compilation errors. Cache the sealed input closure, keep per-target compiler admission, and run broad workspaces after focused lanes. Verify it by running the same test locally and on the fleet and checking that it uses the same source digest and produces the same verdict.
3. **Fail over immediately when the content route is down, and make placement memory-aware.** Share the cache breaker per endpoint across compilers. When a remote worker needs that unavailable endpoint, use the local cache and begin an admitted local compile without a fresh upload timeout for each unit. Keep one bounded recovery probe so healthy capacity can return. Schedule from measured rustc memory peaks and host pressure. Track time spent in placement, upload, compile and fallback separately from Cargo's total wall time. The existing per-unit telemetry gives a starting baseline.
4. **Separate compilation, linking and publication into reusable stages.** Keep the descriptor reader, transpiler, optimized guest, signed browser bundle and committed descriptors independently identified. Compile guest units across compatible workers and transfer reusable artifacts. Stream linked components to publication as their receipts settle. Keep the release and prototype model comparison as a direct check over automatically retained pairs. Measure incremental release time and time lost after a cancelled run.
5. **Replace manually duplicated initialization inventories with one typed declaration or an exhaustive conformance check.** The direct constructor and bounded staged constructor should share the declared empty fields, while custom owned fields provide their explicit quote and placement. Keep language-neutral fixtures for cancellation, short and exact grants, and physical release parity. A small isolated check should detect an omitted field before the full native window workspace needs to compile.
6. **Keep one real browser contract across the standards and use it at the right stage.** Run affected routes quickly against signed prototype bytes while changes are in flight. Run the full 15-standard archive, render, role-switch and close suite against the released artifacts before shipping. Keep logs keyed by artifact and source digest so another agent can tell immediately which failure needs a rerun.

The first three changes address the largest observed delays. The corresponding success measure is the elapsed time from a small source edit to its focused test and first signed relevant artifact, with cold, warm and fleet-outage timings reported separately.

[Verification detail and exact source snapshots](norm-integration-2026-12-01.md)

## 16:02 CET checkpoint

The two native window regressions passed on `edaedd6f3272`. The repaired EN 1992 compliance run captured `b65626b45841`, and the four Norm schema-sync tests passed. Two Terra High agents were admitted for the EN 1992 oracle and remedy repairs. Further agents are tracing the profile comparison and the application of combined remedy edits. The release continued through more than 900 compiler units. None of its five components had staged at this checkpoint, so the signed browser replay remains pending. [EN 1992 compliance detail](norm-en1992-compliance-2026-12-02.md)

## 16:26 CET checkpoint

The joint remedy controller and preview now resolve the entire group and emit one undoable edit. Shapely independently matched the closed-form interaction utilization for the original document, each isolated change and the combined change. A browser probe now checks the actual EN 1992 Apply action, the new utilization and one Undo. The profile comparison also has passing reader-lifetime regressions for both caller profiles. The current guest build predates the remedy controller repair, so the refreshed build is queued behind the verified baseline and repaired native tests. [EN 1992 compliance detail](norm-en1992-compliance-2026-12-02.md) [Profile comparison details](PROFILE-COMPARISON.md)

The fleet accepted the focused joint-remedy test while the release and the native VDI 3805 and EN 1992 builds continued locally. The fresh test-file snapshot copied 176,030 files in 171.46 seconds. The repaired compliance run reused a checkout and copied 39 in 5.3 seconds. This is a concrete baseline for measuring the value of reusing a held source snapshot across focused tests.

## 17:20 CET checkpoint

The VDI 3805 curve edit and Undo passed in native Rust. The EN 1992 rerun passed 44 of 46 tests. Both remaining failures have source fixes. The corrected Python stress oracle passed on both reference snapshots, and the independent fire-rating metadata checks passed. The native metadata and one-action remedy checks are still running. The fleet timed out on the edit-rules suite, and its normal Repo fallback entered local Cargo compilation. The previous narrow caller failure remains unverified for its original route. [EN 1992 evidence](norm-en1992-compliance-2026-12-02.md) [Caller investigation](test-file-child-witness-2026-12-02.md)

The guest build passed two hours without a staged component. The earlier finish estimate depends on reuse in the refreshed publication. The remaining milestone order is signed publication, browser and descriptor verification, then a refresh with the final EN 1992 changes and the actual Apply and Undo probe. A second cold build can extend verification past 20:00 CET.

## 18:40 CET checkpoint

The current sealed EN 1992 binary passed both metadata cases and the one-action anchor test. The additional atomic-write and preview fixture is queued in its owning live-core crate. Repo's source-file route selected a neighboring crate. The explicit guarded Cargo route uses the actual owner. SQLite independently reproduced the neutral fixture and rolled back missing or duplicate writes. [Native EN 1992 evidence](norm-en1992-compliance-2026-12-02.md) [Rust test ownership findings](rust-test-file-ownership.md)

The initial release reached 1,797 compiled units. Repo waited for memory to link the Energy guest, whose predicted need was 6 GiB. The broker admitted the link when pressure cleared. At this checkpoint it had used about 13 minutes of CPU, and a fleet-owned sidecar build was still using about 4 GiB. The release remains local. The maintenance recommendation for this stage is to record predicted and actual link memory per guest, and schedule links against physical room independently of the lighter compiler actions.

The Energy guest staged at 205.3 minutes of guest build time. The release checker had 1 of 5 components staged and the release product store had zero published model heads. The four remaining links and their publication still determine the schedule. The refresh is prepared to use two compiler slots when Repo can admit them.

## 19:05 CET checkpoint

The owning live-core crate passed the atomic-write and preview fixture on `1f153fc435af`. The current native and schema acceptance checks have passed. Energy is staged, and Materials is actively linking. Three guests follow Materials. The current link pace puts full end-to-end verification past 20:00 CET, with the refresh's cache reuse governing the finish time.

Materials became the second staged guest at 236.8 minutes of guest build time. An admitted comparison preflight opened the real retained Energy prototype and reached the release lookup. The comparison now requests the native launcher's required reservation, with the full five-pair run queued behind publication.

Eurocode staged at 273.8 minutes and the core guest staged at 306.3 minutes. Eurocode Structural is the remaining link. The dedicated native fixture, sealed one-action anchor test, metadata checks and schema checks are complete.

## 21:30 CET checkpoint

The initial release staged all five guests and completed 23 build and browser-materialization stages. Its six-hour command deadline fired during Materials WebAssembly optimization, before model publication. The release driver now uses the selected components' estimated work when the caller provides no explicit budget. The five-component plan budgets 410 minutes. The shared regression suite passed 7 tests with 59 assertions on `0a4a57ae11ca`. [Release budgeting](RELEASE-BUDGET.md) [Retained-stage recovery](release-recovery-cache-2026-12-02.md)

Repo admitted the repeat build at 3,072 MiB. The launcher requested two compilation slots. It captured `d2a0f9494957941ea835c06738ff7acefc87d6891526a2aa4ca16c4eb072f322` after retrying a concurrent edit. The repeat build has entered Cargo. The finish estimate depends on measured reuse and on publication, the 15-route browser sweep, Apply and Undo, and the five profile comparisons.

A read-only audit found 117 cache misses and zero hits in the first host descriptor-tool lookup sample. Some unchanged registry crates had different code-generation arguments from the closest historical entries. Guest cache reuse is still unmeasured. The retained initial release matches only three of the nine files checked for the current release and stopped before the compiler provenance recheck. Its raw guests cannot establish acceptance for the repaired checkout.

Repo now fails focused Cargo invocations that explicitly report zero passed and zero failed tests. The neutral regression passed with 11 assertions and unchanged inputs. The Norm joint-edit test itself passed in the owning live-core crate. Resolving transitive, configuration-specific Rust module ownership remains an infrastructure improvement. [Test ownership findings](rust-test-file-ownership.md)

## 21:46 CET checkpoint

The host descriptor tool built and staged, and guest release `wYnYoor` started with five targets in one Cargo pass. A preflight checked the EN 1992 browser selectors and tightened its post-Apply assertion to require a recognized in-limit verdict. The fixture cites an unverified national-annex value, so the browser records the actual status alongside utilization and Undo. The profile-comparison preflight confirmed that it compares semantic digests. If the retained prototype and refreshed release differ, refresh the affected prototype from the same cut before attributing the difference to build profile.

The guest broker granted one local slot (`-j1`) and zero remote slots. Its decision sizes each slot from the largest eligible compiler units. Over the first 306 samples, one `rustc` ran at once, aggregate CPU averaged 36%, and host memory availability fell to 2,776 MiB. By 9.5 minutes the pass reported 397 compiled units and 26 reused. With the current grant and cache reuse, an overnight finish is plausible if the five links take as long as the initial attempt. Measure the first link and optimizer stage before narrowing the estimate. Per-unit memory scheduling would let several small units use spare cores while reserving the larger grants for the links.

## 22:04 CET checkpoint

At about 18 minutes, the retry reported 613 compiled units and 54 reused. The initial attempt reached a similar total at this point. If the retry follows the initial link and optimization pace and the verification gates pass, the current planning window is 04:00–05:00 CET on December 3. The tool has 410 minutes of release budget, and there is no evidence yet for any stage-cache hit. An audit found 11 changed files in foundational framework value modules, including read and retirement code. Their effect on dependent units is plausible. Exact older unit-cache lookup records rotated out, so the audit could not establish a cache-key defect.

## 22:53 CET checkpoint

The refreshed guest build had 1,155 compiled units and 54 reused after 67.6 minutes. At the same elapsed time the initial pass reported 1,230 units. Linking and optimization still govern the overnight estimate. Repo reported about 4.7 GiB of available host memory, with swap in use and other admitted jobs also using the machine.

## 23:17 CET checkpoint

The storage planner split the five targets into a three-target batch and a two-target batch. Energy's final guest crate entered `rustc` in the first batch. That changes task order relative to the initial run and makes overall unit counts a poor predictor of the remaining time. No guest had staged yet. The next measurement is the first staged guest and its browser optimizer outcome.

Energy staged at 100.6 minutes, compared with 205.3 minutes in the initial run. The split has moved its link earlier. The four remaining guests, the second batch's reuse, and optimizer and verification timings determine how much of that gain carries to completion.

## 00:10 CET checkpoint, December 3

Eurocode staged as the second guest at 143.1 minutes. Its final link peaked at 7,739 MiB in Repo's measurement, above the 4,096 MiB budget for a 16 GiB worker, which provides a concrete target for reducing release link memory. The Rust volume had 2.8 GiB available. Repo's targeted dry-run collectors found 3,000 compiler-held units and 163 MiB of superseded runs. The apply path holds component runs while a compiler is active. The run is still progressing under Repo's leases.

## 00:51 CET checkpoint, December 3

At about 181 minutes the refreshed release had staged Energy and Eurocode. Several writers were waiting for 4.0 GiB of free space on the 55 GiB Rust volume, which had 2.2 GiB available. The read-only audit found no eligible live reclamation with sufficient space. Resizing requires exclusive custody of the volume. The run's own lease kept the compiler profile out of collection, so I pinned the source cut and canceled the stalled run. Free space recovered to 16 GiB and then 19 GiB during settlement. Repo had published no release cohort for the five-guest replay.

The storage planner had counted 9,951 MiB of existing artifacts against the first batch without establishing which outputs Cargo could reuse. It now estimates the batch without that credit, and historical data on newly written bytes can increase the estimate. The focused gate suite passed 16 tests and 448 assertions. An independent byte check found all nine required Norm inputs still match the pinned `d2a0f9494957` cut. A retry route for explicit retained snapshots is in progress. The prior 04:00–05:00 CET estimate is superseded by this storage interruption. The new estimate depends on exact-cut cache reuse and the remeasured storage plan. [Storage admission findings](storage-admission-credit.md) [Release recovery](release-recovery-cache-2026-12-02.md)

## 00:55 CET checkpoint, December 3

`components describe` accepts an explicit managed snapshot root and still writes descriptors through the ordinary publication path. The focused live-tree tests passed with 16 tests and 96 assertions. Two managed tests were invalidated by a stale journal-backed snapshot. The admitted retry itself logged the expected full digest `d2a0f9494957941ea835c06738ff7acefc87d6891526a2aa4ca16c4eb072f322`, proving the exact-cut request reached the production command. Browser replay and profile comparison will follow successful publication. [Retained snapshot command and test evidence](retained-snapshot-describe.md)

## 01:06 CET checkpoint, December 3

The exact-cut release is running as `wyn8W9k`. Storage settlement recovered about 29 GiB of physical headroom on the Rust image. Repo admitted one local compiler slot. At 8.6 minutes it reported 414 compiled units and no recorded reuse. The initial six-hour pace would put verification in the morning. The current run's actual linking and optimization timings are still needed to narrow that window.

The parser and driver tests also passed with 16 tests and 96 assertions on a freshly listed snapshot, `0370c4e2db93`, through the local lightweight fallback. All six relevant files matched the live bytes. The managed runner's fleet and capacity wait was canceled after the fallback completed. A read-only audit found that the journal shortcut synchronously refreshes named test files, while source and fixture dependencies can be resolved later from the captured tree. Some dependencies come from dynamic file reads, so moving the existing static walk earlier would leave gaps. [Freshness finding](test-snapshot-closure.md)

## 01:48 CET checkpoint, December 3

At 51.6 minutes the pinned release reported 1,204 compiled units, zero reused, and no staged guest. The Rust image had 23 GiB available. The host had about 2.8 GiB of available memory and Repo reported compressed-memory pressure. If links, optimization and verification follow the first run's timings, the current planning window is 07:00–08:00 CET. The initial result counts do not measure link work, which dominates the remaining schedule.

A read-only comparison found all five current prototype head receipts match the SHA-256 of their retained semantic Pack files and the committed Pack files in `d2a0f9494957`. The digest prefixes are `ebabca46ff61` for Norm, `d57f3d731193` for Energy, `93d3ea2f60be` for Eurocode, `4da2ec9f8032` for Structural and `db86b0807c38` for Materials. This is a preflight on the prototype side. The release still has to emit, publish and pass the retained profile comparison.

## 02:48 CET status, December 3

### Progress

The focused checks for the runtime, schema and editing fixes have passed. The larger baselines recorded 12,120 TypeScript tests and 872 Rust tests passing on their respective snapshots. The earlier prototype passed all 15 Play routes and 12 panes. The three pane stalls led to LocalQuery retirement and renderer fixes, which have focused regression evidence and still need the finished release browser replay. The current pinned release reported 1,774 compiled units and no reuse or staged guest at 112 minutes. The earlier complete compilation reported 1,802 units, with the five expensive final links near the end.

### Finish and forecast

The remaining gates are publication for all five components, the 15 Play routes and panes on the published artifacts, EN 1992 Apply and Undo in Chromium, and five prototype versus release descriptor comparisons. The working forecast remains **07:00–08:00 CET, December 3**, conditional on link admission, optimization and the checks passing. The new build reached 1,719 units about 54 minutes earlier than the first release, but many of the remaining units carry most of the time and memory cost. An earlier Eurocode link peaked at 7,739 MiB. The comparison preflight found the five current prototype Pack digests already equal the committed Packs on the retained cut.

### Problems fixed

The feature repairs cover the three local-query stalls, native media-field initialization and cancellation, late renderer patches, EN 1992 joint edits and metadata, and Rust and TypeScript schema and calculation parity. The first release timed out in browser optimization even though all five guests had linked. The release driver now applies a selected-component budget of 410 minutes. A second run stopped after two guests when its 4 GiB writer floor exceeded the 2.2 GiB available. The admission fix no longer treats unrelated cache files as reusable output. The source cut was pinned and the production retry preserves the normal descriptor publication path. Repo also now rejects focused Cargo runs that report zero executed tests. The remaining ownership and freshness work is documented separately. [Test ownership](rust-test-file-ownership.md) [Snapshot freshness](test-snapshot-closure.md)

### Resources in use

Terra High execution and Terra Low audit agents covered independent repairs, standards checks and preflights. The active release uses the native fallback with one local compiler slot. An earlier request for two slots received one because of worst-case memory. This run uses the one-slot request, and the fleet is outside its critical path after the cache outage. The Mac has 10 cores and 16 GiB RAM. Its load average was 9.42, Repo reported 3,447 MiB available and 4,394 MiB of swap in use, and one other admitted planning job was using about 5.4 GiB. The compiler image had 13 GiB free. A parallel release would compete for the same memory and cache; audits and light tests ran concurrently when admissible.

### Development speed priorities

Reuse compiler outputs by verified dependency closure and preserve settled artifacts across interrupted runs. Give each guest its own authenticated compile, link, optimize and publication stages so an unrelated failure leaves completed work intact. Schedule small units by measured memory and reserve large grants for links. Fix exact Rust test ownership and make focused captures refresh actually consumed sources and fixtures before execution. Keep one bounded fleet health probe and fail over promptly when the content route is down. Measure edit-to-focused-test and edit-to-first-published-guest latency in cold, warm and fleet-outage scenarios. The earlier priority list in this report includes the design and acceptance measures for each change.

## First pinned guest staged

In `wyn8W9k`, Energy staged at 142.1 minutes, 63.2 minutes earlier than in the first full release attempt. The other four guests and the post-link gates are still running or pending. A staged guest confirms its compiler output is available to the release pipeline.

## 03:36 CET recovery, December 3

By 159.1 minutes, `wyn8W9k` had compiled 1,798 units and staged Energy. The command then disappeared without an exit marker. The previous tool session ID was missing, no release process or capacity grant remained, and the build log stopped during the next guest. The cause remains unconfirmed. The same pinned cut remains available, and the replacement release was launched as an independent local process with an exit marker and persistent logs. Reuse and a new finish estimate depend on the actual retry results.

## Compiler-cache retention finding

The independent local run `w1E6wkC` was admitted and confirmed the expected source digest. It reported 809 compiled units and no reuse at 31.1 minutes. The exact dependency-cache key for `syn` was published during the preceding build, retired as unreachable before its consumer published, and missed on the next attempt. This occurred before the entry cap was reached. Repo now lets otherwise-unreachable local entries age for 24 hours after publication before semantic retirement. Stale input handling and physical reserve and capacity limits retain their own rules. The two focused live-tree tests passed with 17 assertions. The already-running release was launched before this change. [Unit-cache evidence](unit-cache-retention.md)

## 06:04 CET storage recovery, December 3

`w1E6wkC` reached 1,787 compiled units and 10 reused before the Energy link. Repo stopped it at about 139.6 minutes when the native reserve check found 2,007 MiB free against 2,048 MiB required. The sweep exited 1. After compiler custody ended, Repo's scoped collector retired 1,733 unheld cached build units and reported 14.4 GiB reclaimed. The Rust volume showed 17–20 GiB of physical headroom after collection. The mount receipt confirms that the image is already larger than the current 32 GiB growth cap, which rules out the normal resize path under this policy.

The next sweep builds and publishes one guest per invocation from the same retained source cut, starting with Energy. It checks each successful invocation's attested digest and reuses an existing release head only if its paired browser receipt attests the retained source. The complete Play and profile checks still run together after the cohort is ready. This replaces the earlier morning estimate, which assumed the all-at-once build could finish without another storage interruption.

The first single-guest invocation exposed a live catalog error before compilation. One `assets-build` input pattern was out of lexical order. The authored taxonomy now preserves all ten patterns in the required order. The normal catalog loader accepted it. The focused taxonomy test passed, and the independent SQLite verification found no order or duplicate errors across 39 contracts and 872 input patterns. The detached single-guest retry is queued first for Energy, still targeting `d2a0f9494957`. [Taxonomy verification](taxonomy-assets-order.md)

## Single-guest storage evidence, December 3

The production driver accepted the corrected taxonomy, reattested the pinned digest, and reached 366 compiler units in Energy-only `wUCsOFf`. Rust and Cargo then received OS `ENOSPC` on archives, metadata, bytecode and timestamp writes. Post-failure host and mounted-image availability was about 14 GiB and cannot establish the exact limit at the moment of failure. Subsequent simultaneous measurements showed both volumes with the same available-byte count. The older 55 GiB image's in-place canary reclaim had already failed. The cache's registered storage relayout is being tried under exclusive custody. Repo pruned two unheld checkout snapshots and kept the pinned source. A bounded fleet probe reached the remote service, but it denied this machine authorization. No remote build was launched.

The audit then found that every failed path was on a separate Cargo lane mount. The shard ledger records `p20fb6e` at 16 GiB before the failure, then a completed resize to 25 GiB at 06:17 CET. The lane now has 9.0 GiB free, with 16 GiB free on the host. This is measured storage added to the filesystem that received `ENOSPC`. The next Energy invocation is queued on the grown lane, still using the same pinned source and the single-guest publication path.

Energy was admitted as `wF4pYR8` and reported the exact pinned digest. The storage driver now samples the least available space across the host and the actual build, target, run and stage mounts. Its parent-volume correction applies to the parent device alone. The focused live-tree suite passed 18 tests with 463 assertions, including a Python comparison for separate lane headroom. The admitted Energy process started before this admission change. [Storage admission evidence](storage-admission-credit.md)

## First release model, December 3

`wF4pYR8` compiled 406 units, reused 366, linked Energy and sealed compiler provenance. It published model head `a204fc32daa854ba7b8ead28`. The retained file was independently hashed and matches the receipt's 132,388,037-byte component and SHA-256 `659047fc561e89fc83025a102662bd2424a745c1b8d4bf88858f9a051149b466`. Browser publication stopped because the clean release directory lacked the canonical Preview 2 shim artifact. The registered release browser-support command exited 0 and published the shim and shard with the normal artifact owner. The serial sweep was restarted after that setup, and the actual Energy prototype–release comparison is running separately against the published model.

Browser-facet describe now initializes canonical support before opening the compiler and product-store scopes. The focused live-tree suite passed 9 tests and 79 assertions. The production retry also logged canonical support publication and entered guest run `w7cagul`, with 705 compiled units and 66 reused at 24.6 minutes. [Browser-support evidence](browser-support-initialization.md)

The authenticated comparison rejected the prototype Energy model on its file roster. The current model producer and reader require `🧾️sources.json`, which all five older retained prototype heads lack. Their semantic hashes match the pinned committed packs, but this does not establish source custody. The prototype model heads need to be rebuilt with the current producer before comparing profiles. The release browser path can continue independently. [Prototype roster evidence](energy-prototype-roster.md)

## First complete release publication, December 3

Energy passed the ordinary model and browser publication stages from `d2a0f9494957` in `w7cagul`, and the admission wrapper recorded success. The pass had 706 compiled units, 66 reused, five local stage-cache hits at staging, and sealed compiler provenance. The serial sweep advanced to Eurocode Materials. The published Energy browser artifact is eligible for resume because its paired model and source receipt match the pinned cut. The remaining four guest builds set the schedule for Play. All five prototype model heads still need current source receipts for the profile comparison.

Materials `wp3AS87` reused 724 compiler units and reached its final link. The broker expected about 6,610 MiB. The host memory warden sent SIGTERM during critical swap pressure when the process tree reached 3,915 MiB under a 2,887 MiB grant. No Materials model was published. The resumed sweep recognized Energy's current retained source receipt and queued Materials first with 4,096 MiB of retained command memory and one compiler slot. This does not increase machine memory, so actual final-link admission remains the barrier.

The larger reservation was granted and Materials `wcrOuJ1` reached its final link with 944 units reused and no new completed compiler units at 15.6 minutes. The earlier broker had treated an idle queue as permission to bypass measured memory room for a managed Wasm final. The corrected broker checks both the physical headroom and the grant after driver overhead. It now distinguishes those shortage reasons at its bounded queue deadline. The focused suite passed 9 tests and 44 assertions and the Rust refusal decoder parsed successfully. This was not a Rust compile or an end-to-end admission test. The active Materials invocation began before that broker change. [Wasm memory admission evidence](wasm-admission-diagnosis.md)

## Large-core optimization, December 3

Materials linked after the retry with 944 units reused and a 5,767 MiB measured link peak. Its single-threaded Binaryen `-Oz` stage ran past 9,830 MiB and the warden stopped it at 9,848 MiB. No Materials model or browser head settled. The retained Materials main core was 226,991,852 bytes. An admitted Binaryen 130 run removed debug and producer metadata with the existing feature flags and default validation. It exited 0 in 22.642 seconds at 3,485,581,312 bytes peak RSS and wrote 214,850,526 bytes.

The release now applies the earlier `-Oz` passes to cores up to 128 MiB and uses the validated metadata pass above that limit. The supported Energy core is about 126 MiB. The retained Materials, Eurocode, Structural and Norm core samples range from 216 MiB to 290 MiB. Sync, async, local and fleet paths select the same actual argument set, which is included in the stage cache key. The focused suite passed 2 tests and 20 assertions with Ajv, SQLite, Binaryen and an independent WebAssembly validation. The resumed production sweep keeps Energy and starts with Materials.

V8 independently validated the 214,850,526-byte output of the real Materials benchmark. This validates the Wasm module format and instructions. The production descriptor probe and Play tests remain the runtime checks. The retry has a live command waiting for its 4,096 MiB reservation. Repo also began moving the Rust cache into smaller mounted shards, which changes what reuse the next run can observe. [Optimizer policy and measurements](wasm-release-optimizer.md)

After the relayout, Materials `wcbYWkp` stopped before running Cargo. The admission trace requested 7,068 MiB for compiler output and reserve. The host and compiler write mount had about 24 GiB free, while the separate component-stage shard had 2,946 MiB. The first per-mount correction took the minimum across both writer types, incorrectly charging the full Cargo forecast to the stage shard. A follow-up is distinguishing compiler and stage writers. The optimizer policy has bench and test evidence, but this invocation never reached it.

The role-scoped correction passed 2 focused tests and 16 assertions, including a separate run-root and stage-cache device in the neutral fixture and SQLite comparison. Cargo checks the mount it writes. Raw staging checks its own destination and copy forecast, and active stage writers retain a distinct capacity floor. Materials `wdKYvcn` was admitted at 4,096 MiB and attested the exact cut. Repo storage settlement left about 45 GiB free on the host and moved the current component path back onto the Rust home image. The former build-run directories are no longer at their original paths. The verified Energy publication remains on the separate products volume. [Writer-scope tests](storage-write-scopes.md)

`wdKYvcn` completed the Materials Cargo pass and linked successfully under the revised memory rule. The stage callback then threw `ReferenceError: requireWriteHeadroom is not defined`. The first writer-scope tests checked capacity arithmetic without exercising that callback. The TypeScript syntax check also missed the misplaced lexical binding. The production staging error is being corrected and checked through the stage path before retrying the published cohort.

The fix binds the stage storage guard in the outer scheduler and supplies it from the owned writer scope. A fake-Cargo regression under the framework's test invocation exercised the real driver and both staging and describe. It passed four assertions. The temporary-image harness reported lock-order warnings, and the separate managed jobs run was stopped while waiting for capacity after capturing its source, so no complete jobs-suite result is claimed. The detached sweep is resuming at Materials with the same retained cut and 4,096 MiB memory request. [Stage binding and functional regression](stage-storage-binding.md)

The next real Materials attempt, `wDvxgoP`, exited 75 before staging. The host gate had lowered the actual charge for the 4,096 MiB parent reservation while leaving its nominal size intact. After a 3,258 MiB Cargo growth reservation was admitted, the parent needed to restore its charge and queued behind the child. Cargo could release the child only after the parent continued. The gate broke that dependency by preempting the command. A lasting correction needs to restore and protect the owning reservation before admitting supplemental growth, with checked custody and cancellation for both reservations. [Host growth diagnosis](host-growth-self-dependency.md)

The four remaining Norm guests now select the established size-optimized Cargo component profile with LTO disabled. Energy was already published and retains its previous release policy. A mixed selection with Energy also retains the previous policy. The neutral regression reproduced the old policy, then passed against SQLite composition selection and parsed Cargo settings. The complete profile suite passed 18 tests and 818 assertions. A new detached release sweep started at 12:39 CET, with one compiler slot and the same 4,096 MiB request, and the gate correction is being developed in parallel. The lower-memory profile has yet to produce a measured peak or complete Materials publication. The release finish time remains open.

The browser graph now finishes each guest's own model before launching its optimizer. The model still waits for the compiler provenance seal. The neutral schedule and SQLite tests passed two cases with five assertions. Failure persistence has not yet been observed in a full scheduler run. The browser-only retry would still need an owner-backed input port for retained model bytes, including independent compiler scratch and vendor custody.

For prototype refresh, the existing model facet runs describe and model publication without browser support, transpilation or optimization. Prototype and release have different debug-assertion and overflow-check settings, so cross-profile target compiler reuse is uncertain despite shared lean link settings. Profile comparison can now hold the same managed checkout as the build and require current source evidence on both retained model generations. The three comparison tests passed, including SQLite agreement with the neutral current, stale and unattested cases. The ticket verification script passes the pinned checkout to subsequent comparison invocations.

The supplemental growth fix reuses authenticated custody already implemented by the capacity owner. The parent restores its full charge before a child can reserve memory and retains that charge until the last child closes. The growth suite passed 11 tests and 45 assertions, including two overlapping grants and cancellation while the child is queued. Existing elasticity, rebuild and warden suites passed 23 tests and 286 assertions. The independent warden-reader regression also passed. The active Materials process loaded the earlier capacity code before this change and proceeded into active compilation. The corrected custody applies to later invocations. [Capacity lifecycle and results](host-growth-self-dependency.md)

The new Materials generation, `weeHdhv`, reached final-link admission at 45 minutes of build time with 946 compiled units and 57 reused units. A running target compilation showed `opt-level=s`, `lto=off`, `embed-bitcode=no` and 16 codegen units. A separate Repo graph-planning invocation was still active and its resident tree measured about 4.8 GiB. Its own heap census recorded 5,689 MiB after collection and over 20 million managed objects while preparing the source inventory. The active closure named one task. This is a concrete case for persisting an indexed dependency graph and admitting only the selected closure, and for recording planner memory separately from compiler memory. Neither the lean link peak nor the new staging behavior is measured yet.

Materials `weeHdhv` linked under the lean policy, completed 11 stage runs and published both model and browser artifacts from the exact pinned checkout at about 13:43 CET. The build summary reported 947 compiled units, 57 reused units, six stage cache misses and zero failures in 3,480 seconds of build time. Its sampled rustc resident sum peaked at 1.92 GiB. That sampling measure differs from the earlier thin-LTO unit's full process peak. The production run passed the storage callback, descriptor generation, optimizer and browser publication. Energy and Materials have published. Eurocode, Norm core, Structural, the browser suite and refreshed prototype comparison remain.

An independent read of the active browser deliveries confirmed a current source verdict for Energy (`659047fc561e89fc83025a102662bd2424a745c1b8d4bf88858f9a051149b466`) and Materials (`846e99e2dbe9da71da819571bf3737375b3ec736cd0da2c6acc0dde295ce0e02`). The graph-planning audit identifies the two whole-inventory fallbacks, the import receipt's retention costs and a cold, warm and unrelated-edit performance gate that also compares against full-graph correctness. [Graph planning audit](graph-planning-audit.md)

## 14:07 CET status, December 3

### Progress

Energy and Materials are published. Eurocode admitted its 4,096 MiB parent after waiting about 19 minutes and logged a successful restoration of that parent before queueing 268 MiB of supplemental growth. This is the first production invocation to load the parent-custody fix. Its compile is still waiting for that child grant. Norm core and Structural have yet to start.

### Finish and forecast

After three more guest publications, the remaining checks are all 15 Play routes and panes, the EN 1992 Apply and Undo flow, and five descriptor comparisons from refreshed prototype models. The morning forecast was missed after the packaging and admission failures. Several more hours is plausible if the remaining links, publication and browser replay proceed at the demonstrated pace. The current memory queue and unmeasured prototype rebuild keep the clock time uncertain.

### Problems fixed and what to watch

The latest production Materials run validates the lower-memory link, corrected stage callback and large-core browser optimizer together. Exact stage reuse and peak RSS remain to be measured for the other three guests. The full model integrity and browser verification use the same pinned checkout. The latest infrastructure test also exercises overlapping and canceled growth reservations. The current Eurocode invocation demonstrates restoration before queueing, with actual child admission and final link still outstanding.

### Resources

One local compiler lane is reserved on the 10-core, 16 GiB Mac. Repo showed about 5.2 GiB available before the 2 GiB safety floor and outstanding reservations. A separate Repo graph-planning process was active at 2.1 GiB resident, and the supplemental memory had no safe headroom. Multiple Terra agents worked on independent code, verification and read-only audits. The fleet cache identity is unauthorized, with local-only cache and execution used for the known release sweep.

### Development speed

Persist and incrementally invalidate the dependency index used by focused test admission. Save every settled release stage through a checked restart path. Schedule from measured memory by phase, including graph planning, and keep only a bounded fleet recovery probe. Use edit-to-focused-test and edit-to-first-published-guest latency as the primary benchmarks, with cold, warm and unrelated-edit cases and full-graph correctness checks. [Graph planning audit](graph-planning-audit.md)

The supplemental grant subsequently admitted and Eurocode entered real compiler work. Most sampled common units are rebuilding. Materials and Eurocode reported matching keys for sampled units, with the same keys hitting for Materials and missing immediately before publication from Eurocode. A host CAS admission collection between the runs evicted 911 entries and about 1.98 GB, while the nearby semantic-retirement sweep retired zero. The aggregate record leaves individual eviction causes and the admission pressure unproven. Logging the triggering quote and bounded per-entry reason is the next diagnostic improvement. [Cohort cache eviction audit](unit-cache-cohort-eviction-2026-12-03.md)

For the last two guests, the recovery script can group Norm core and Structural in their shared Cargo workspace with one compiler slot. This avoids separate lanes recompiling the same compatible dependencies. Model and browser staging retain their per-guest semantics and admission. The guarded launcher rejected grouping both without the pinned snapshot and before Eurocode's current receipt was present. A grouped pass can increase simultaneous stage pressure, and the next pass will measure that against the sequential baseline.

CAS guard collection now records its original admission trigger, role, incoming bytes, effective and proportional caps, free space and reserve, and the collector's target and outcome. The bounded log retains one rotated file. Three new tests and four existing guard tests passed, including Ajv, SQLite and an actual guard fixture. The change leaves eviction policy in place. The existing collector supplies aggregate entry counts, and the new log does not attribute eviction to individual keys.

## Third release publication, December 3

Eurocode `wmEr2Ha` published its model and browser bundle from the same pinned checkout at about 15:14 CET. It completed 1,089 compiled units, 50 reused units, 11 stage runs, two local stage-cache hits and zero failures in 4,142 seconds of build time. The sampled rustc resident sum peaked at 2.52 GiB. This run used the corrected parent reservation custody and the model-before-optimization order. I canceled the old coordinator after its successful Eurocode attestation and while its next Norm-only command waited for admission. That planned handoff gave the coordinator exit 137. The replacement reached its capacity queue for `norm` and `norm-eurocode-structural` in one pass, so all three completed guest heads had passed its current-receipt gate.

The grouped pass was admitted but stopped before selecting the retained checkout. Live Cargo owner preparation detected that the workspace lock changed between the post-update hash and the end of its locked fetch. Both serial and grouped builds use this normal preparation path. The observation establishes the change, while the writer remains unidentified. The retained checkout's separate lock remains held and the three verified browser/model pairs are unaffected. A fresh grouped attempt is queued while the preparation path is checked for its existing bounded concurrent-edit replan protocol.

The lock is the live Hub workspace's `Cargo.lock`. Repo now treats a post-fetch digest change as a concurrent preparation change and repeats the whole update and locked fetch under its existing exclusive lease, within its existing attempt limit. The focused neutral fixture and SQLite oracle passed. The genuine retry passed preparation and proved the exact pinned checkout. No concurrent lock change was injected into that run. [Grouped lock preparation](grouped-lock-preparation-2026-12-03.md)

The admitted grouped attempt `w6EFvOr` predicted 16,416 MiB for batch `b0` and an additional 7,632 MiB for `b1`. Both batches retain lane `p0a4477` and one target directory. Actual reuse remains to be measured. Before any unit started, whole-pass memory prediction blocked on 784 MiB above the 4,096 MiB parent for more than eight minutes. The existing per-unit path now also accepts explicit local-only execution for one verified parent, one pass, one compiler slot, and no jobs, stage prerequisites or remote slots. The three focused broker tests passed 71 assertions. I retired the zero-work coordinator at its capacity wait and started a new grouped pass that loads this policy. Stage, storage and fleet rules are unchanged by this selection fix.

The per-unit attempt `wSr0xoD` got past whole-pass memory admission and hit the actual writer-volume gate in about 27 seconds after starting the driver. The first batch needed 18,464 MiB including the 2,048 MiB reserve, with 16,341 MiB on the lane. The Rust home had 35,403 MiB available and the host reported about 65 GiB free. No compiler units started. The real grouped Cargo graph and the current planner report 16,416 MiB for Norm core alone and 20,304 MiB for Structural alone before reserve. These use the captured grouped graph, so independent configurations may vary. They rule out assuming a separate launch will fit the same cold lane. The open recovery is to attribute the failing writer device and either grow the owned lane after releasing its holder or reselect a managed home lane with sufficient headroom. The fixed release heads remain three of five.

The managed lane retry is now wired. It recognizes an initial shortfall only when the owned lane is the deficient device, the host and other writer scopes have enough space, and the pass scheduler is serial with no Cargo work issued. Normal cleanup releases the lane before one re-acquisition. The owner records the larger reservation through the existing headroom ledger, sizes a new image or grows a quiet one, and checks actual free space before admitting a writer. The cold forecast remains distinct from measured usage history. The storage gate suite passed 20 tests and 899 assertions, the headroom suite passed 21 tests and 4,126 assertions, and the owned lane suites passed 31 tests and 193 assertions plus one separate pre-entry refusal test with two assertions. The grouped release is queued with this code. [Lane storage recovery](lane-storage-shortfall-2026-12-03.md)

An independent read also confirmed Eurocode's active browser receipt was current against the pinned checkout (`c2e149fe0c65b1d859a42cdfffd87c8a42bc42ed80c1b06a342b1671ccb342b9`).

Production generation `wIz3cg7` attributed the 18,464 MiB requirement to the 16 GiB lane and logged the retry after its claim unwound. The retry then returned the first refusal because the compiler workspace's retained-operation lifetime had recorded that failure and closed further admissions. The earlier helper test covered lane unwind without the real enclosing retained workspace. The retry is being moved outside that workspace boundary so it can use a fresh authorized lifetime. The per-unit memory and volume gates both operated as intended in this run.

The final design keeps failed resource lifetimes closed. A new component invocation can request a bounded minimum for its compiler lane before Cargo through `--minimum-lane-free`. The lane owner uses its existing budget, holder and growth rules, and the actual compiler and staging gates still sample their own mounts. The nine parser tests passed with 50 assertions, including a Node argument and Ajv oracle. Two launcher tests passed nine assertions, including independence from a canceled first scope. Nine driver tests passed 79 assertions. The new grouped retry asks for 26,096 MiB, the measured combined cold forecast plus reserve, and still holds the exact original checkout selection. This is a conservative planning request. Actual lane growth and Cargo output have yet to be observed.

The new production invocation, `wsuzchV`, created a 27 GiB managed lane `p45fe11` and passed compiler writer admission with both guests in one pass. It attested the same checkout digest and reached 608 compiled and 16 reused units at 13.6 minutes of driver time. The lane was measured on its own attached filesystem, distinct from the 55 GiB Rust home image. This verifies initial placement and avoids the two separate cold compilations. Both final links, stages and publication remain pending.

## All release components published, December 3

The grouped `wsuzchV` pass published Norm core and Eurocode Structural at about 17:34 CET. Cargo linked both in one pass. Build telemetry reported 1,177 compiled units, 158 reused, 19 stage runs, two local stage-cache hits, zero failures and a 3.06 GiB sampled rustc resident peak. This completes the five release publications for `d2a0f9494957941ea835c06738ff7acefc87d6891526a2aa4ca16c4eb072f322`.

A read of all five active release browser receipts confirmed a current source verdict on that checkout. Norm core's Wasm digest is `1a8b59944427bee3c597fc9b7441858afbdb5c2a341659cd524f10284b1e49c6`. Structural's is `aecc8f15bf87e321f81f04e803e61e924dcd94ba005a14da0560c7f2a1c2a5b6`.

The first Play replay verified the private release seed, then the HTTP probe found that Norm's served receipt differed from the retained release receipt. Vite resolves aliases from the private release directory while its static mount still derived the global prototype directory from the host mode. The expected release Norm Wasm digest begins `1a8b5994`; the prototype receipt names `5529de1c`. The real replay stopped before exercising the 15 browser routes and panes. Work is correcting the static mount without rebuilding the published guests.

The profile comparison stopped on the previously identified older prototype roster without the required source evidence. A genuine model-only refresh of all five prototype components from the pinned checkout started at about 17:34 CET with one compiler slot and an explicit 30 GiB lane minimum. It can proceed independently from the Play serving fix.

Play's static mount now uses the same private replay root as activation and alias resolution. The seed includes the module support directories, and the independent font route retains its original owner. The route-table regression reproduced the old selection and passed 155 assertions after the change. The next real Chromium run matched the published delivery hashes for all five guests. Six standards completed the workflow and nine exposed runtime faults. DIN 4108, EN 1990, EN 1997, EN 1998 and EN 1999 went idle with required surfaces missing. EN 1991 and VDI 3805 refused an example switch with duplicate patch sequence. EN 1992 and EN 1994 failed guest UI value collection admission. [Static HTTP routing evidence](play-replay-http-routing-2026-12-03.md)

The host patch intake now drains already-issued acknowledgement turns before newer descendants and completes the original patch page before entering its acknowledgement turns. A fixture reproduces the duplicate-sequence rejection with the earlier recursive order. The focused order, lease and rejection tests passed 14 cases with 156 assertions. The missing-surface error now records bounded turn details, including pending inbound events, status and published surfaces. A separate nine-route replay is queued to verify these changes and clarify the remaining faults. The guest diagnosis found empty case-action maps and lists reserved arena collections unnecessarily. A focused source correction preserves empty value shape without that reservation, with a Rust regression authored and still to run. The change is shared across case-enabled guests. The final guest source and release cohort will be decided once the remaining browser faults are understood. [Surface settlement evidence](play-release-surface-settlement-2026-12-03.md) [Guest collection diagnosis](dec3-release-ui-admission-diagnosis.md)
