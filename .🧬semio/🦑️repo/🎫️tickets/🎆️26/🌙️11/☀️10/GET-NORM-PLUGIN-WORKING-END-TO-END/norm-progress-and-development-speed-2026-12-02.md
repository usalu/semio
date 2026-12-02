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
