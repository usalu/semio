# Norm verification on 2026-12-09

## Code and verification changes

- The native command catalogue now places `relocate` under `replica`. The installed CLI panicked before dispatching `components` or `examples` because its compiled catalogue could not find `replica relocate`. The catalogue regression passed with two source tests. Six tests require a rebuilt native binary and were skipped.
- The fleet sidecar installed a new native generation at 14:03. Its embedded catalogue still placed `relocate` alongside the `schema` children, which proves that build came from a cut before the fix. The checkout catalogue remains corrected.
- The first rebuild from the corrected catalogue failed because the native doctor imported the recently extracted image-attach crate without a CLI dependency edge. The CLI manifest, lockfile and build-owner catalogue now declare the existing crate. The strict manifest check passed and the rebuild was resubmitted.
- The corrected native binary installed successfully at 15:10. `repo components --help` exited zero and `repo examples list norm` found 15 example units, each with a leaf, assets and tests.
- All eight command-catalogue tests passed against that installed binary, with 446 expectations and no skips.
- `repo examples verify norm` passed against the installed binary.
- The package runner and its focused test share a lookup that distinguishes retained commands from actions. The deployed descriptors already carry the right classifications for all 15 editors. The focused run passed two tests with 158 expectations.
- The schema check now enumerates the 15 actual standards owners and excludes a shared helper from artifact discovery. The visual check uses the handcrafted mode lists, and the EN 1990 editor and viewer TypeScript twins now declare combinations, reliability and fatigue. The combined package-runner, visual-import, schema and browser-fixture checks passed 28 tests with 3,380 expectations. Three other package batches passed 43 tests.
- The original wire-twin run was interrupted by the host warden. Wiring the Ajv validators to the lifetime of each artifact's test group and reading fixture text in each test removed the need to hold every validator and fixture in memory. The rerun passed all 11,956 tests with 65,706 expectations.
- The EN 1997 footing pressure diagram and its table now mirror with the sign of the governing moment. They omit a pressure distribution when no compressive equilibrium exists at or beyond the base edge. All three native editor contact tests passed, including the mirrored diagram and no-contact case.
- Running the full already-built EN 1997 editor library test executable returned 43 passed, zero failed and one ignored.
- The focused `check --tests` passed for both the ISO 16757 editor and viewer, including the new windows previously covered only by static review.
- The standalone contact calculation passed all six language-neutral cases. It compiled the production Rust function with the pinned native compiler and used D3 polygon area and centroid to independently recover the input force and moment.
- The release runner reuses one source snapshot across the five components and carries real exit codes across retries. The browser suite requires five passing routes per batch, so a zero test-process exit alone cannot pass the gate. The profile-independence runner propagates its exit code. The stubbed release orchestration checks passed, including a failed final component after an earlier success and a skipped browser route with exit zero.
- The ticket preview now supplies the published plugin catalogue. Its process was started manually against already activated prototype components. Lazy activation still reported missing invocation authority for this manually launched preview. Web responses and passing route tests below exercised the active prototype components.

## Browser evidence

Both English and German passed route opening, model drawing, fixture selection and restoration, fault and request checks, and pane checks for all 15 Standards routes on the existing local prototype. DIN 4108, DIN EN 16798, DIN V 18599, EN 1990 and EN 1991 passed on the first attempt before the memory warden interrupted Chromium midway through EN 1992. All ten remaining routes, including EN 1992, passed after resubmission with an explicit browser memory reservation. The four schema and independent-oracle tests also passed.

The browser test reuses one Chromium process across the two language contexts of each route and registers the EN 1992 remedy case only when EN 1992 is selected. The filtered static run reported four fixture tests passed and only the selected browser case skipped when no Play origin was supplied.

The admitted browser run completed with 15 tests passed and zero failures: the four fixture tests, ten remaining routes in both languages and the EN 1992 remedy-and-undo journey with exact utilization, status and geometry revisions.

## Release evidence

The checkout snapshot for the release cohort is `7d793498e96e`. The first component build was submitted to the scheduler. A source-catalogue test, browser test on the existing prototype, and stubbed release test each cover different entry points. The end-to-end release gate requires the five fresh signed components, the private release Play replay, all 15 routes and the EN 1992 remedy, and profile independence.

A read-only comparison against that cut found no active release browser module for `norm` and stale release modules for each of the other four components. Cached prototype and release artifacts therefore cannot satisfy the fresh release gate.

The first local graph run completed the owner inventory and then stopped making progress during fleet graph publication under host memory pressure. The slice worker was suspended, and its graph reservation dominated the capacity ledger. The release was restarted on the same cut with `SEMIO_FLEET_GRAPH=off`. The resident planner still reported a publication phase on retry, but progressed past it and started the build target.

A dependency graph slice later stalled on another memory request. The next attempt uses the component target's owner-only route. The driver itself prepares the selected Cargo owners, verifies or builds the descriptor emitter and native transpiler, and prepares browser support. Component receipt and private replay checks remain required.

The original source cut was reclaimed between attempts. The owner-only run uses managed snapshot `3cc5c1403b74`, which contains the verified EN 1997 change. The release coordinator now leases the snapshot for the entire cohort and replay, using the coordinator's process ID as the retention owner. The lease was recorded before the next component invocation.

The owner-only build then reached the release driver and failed on the missing resident consent gate. A later retry stopped during import validation because the shared-worktree delete-breaker ledger was also absent. The restored ledger passed its two focused tests and three existing integration checks. The restored consent gate passed three focused tests and a live protected-directory probe. The next command import validation reported that all 3,660 imports in its selected implementation resolved.

The graph door still refused to promote its latest implementation because two fleet green-generation sources are missing. Those sources handle executable adoption and no checked-in prior implementation was available. The retained native owner wrapper reached the real component entry point under an issued command reservation. The next cohort attempt uses that entry point with the same component driver and receipt checks.

The profile comparison reads already-published model artifacts. The coordinator now explicitly publishes one prototype model per plugin from the same retained snapshot after the signed browser replay. The shell checks cover same-snapshot reuse, prototype failure propagation, the native owner's profile arguments, and refusal of skipped browser routes.

The browser runner waits for its own attested replay process to report readiness after binding the port. It requires the five route passes in every batch and the named joint Apply/Undo pass in the EN 1992 batch. The joint probe uses the same maintained browser suite and verifies the selected anchor check, input ledger acknowledgement, utilization, status and geometry. The orchestration tests also cover an occupied port and a missing remedy result.

The local fallback captured `48e974305b8e`, retained it for the coordinator, and reached the real component driver with the retained native owner envelope. Browser support was published. The browser runner now owns and verifies its server cleanup, including on errors and cancellation. The orchestration fixture verifies that a cleanup failure prevents the release browser verdict from passing.

The local release driver rejected the preexisting descriptor emitter because its compiler workspace differed. It successfully rebuilt the emitter from the pinned checkout, with a broker-approved 4,812 MB final-unit grant, and entered the guest Cargo planning phase for Materials.

The Materials run `wD1sKaE` linked one WebAssembly component in 3,477 seconds. The owner reported exit zero for the Cargo pass and started browser staging. The EN 1995 diff's peak-memory advisory did not block the Cargo pass under current report-mode enforcement. Browser publication and replay still require their own passing receipts.

The Materials browser publication exited zero at 17:12 CET. A read of the active release model and matching browser module verified `current` against `48e974305b8e`. The component SHA-256 is `de870aa5ed70c6ca18c23f8e23bc45be34575cf631c4bbbdfe3f11c22cc2cb36`.

The 226.74 MiB Materials core contains one custom section, `producers`. Binaryen waited for a host-memory grant based on an 8,024 MB estimate and a 2,457 MB reserve before it could finish. For cores above the existing 128 MiB cutoff, the release stage now streams the metadata removal with a fixed memory reservation and a cache identity derived from the stripping implementation. The browser descriptor probe still validates the published executable. The streaming tests checked exact metadata selection with pinned Binaryen 130 and validated the large-core branch with a sparse input. See [the streaming audit](streaming-core-metadata-strip-2026-12-09.md) and [the actual core audit](materials-core-sections-2026-12-09.md).

Five dormant Norm replay instances from December 2 and 4 had expired process owners. The cleanup helper acquired each instance lease and removed its generated browser copies. Measured host free space rose from about 12.4 GiB to 14.2 GiB. Live instances, persistent local documents, shared browser modules and the retained release snapshot were outside the cleanup.

The shared fleet owners supplied the previously missing green-generation source during the run. The two existing worker-ready consent integration cases then passed against the restored consent gate. `repo examples verify norm` passed again after the Materials descriptor refresh.

The same lease check retired two dormant release replay copies. A separate cleanup removed 59 content-addressed graph-plan spill files past the resident service's 24-hour age limit, totaling 1,301,942,272 allocated bytes. It selected only host generations without a service record or socket.

Structural published at 18:54 CET from the same cut. Its component SHA-256 is `6d87cb079c8a5886c634de8361fbcdd47f517753f0881eb5aa9d0b9f79a5c7be`. The active Structural and Materials artifacts both passed the exact-cut receipt check. Structural's published transpile receipt records the streaming implementation for its 254,084,196-byte core and Binaryen 130 for its two smaller cores. Its release browser descriptor probe completed successfully.

The first private Structural replay exposed a stale caller of the instance seed API. Replay now includes the font pack used by the prototype Play host, combines the support and component digests for the source receipt, and verifies the module-specific digest and support copy after staging. The corrected host bound port 6054 and reported the exact Structural release snapshot. The activation and stale-receipt suites passed 15 tests, with the separate two-server browser case skipped by its existing opt-in gate. The mutation test now finds the freshly created compact staging directory without assuming its old name.

The first scoped browser pass drew EN 1993 and EN 1994 and acknowledged all three fixture archives, then reported a root Norm module fetch from panes outside the Structural receipt. Private Play replay now derives its enabled panes and asset layout from the exact receipt closure. The Play scope suite passed 15 tests, including all five Standards cohorts, the complete group, and rejected incomplete or unrelated receipt contents. The corrected private server reported only the Structural component and returned HTTP 200 on port 6054.

The prototype model heads for all five components were checked against the exact release cut. Each reported stale. Materials and Structural were current on the release side, and the other three still selected older models. The comparison command checks both models' actual source receipts before it compares their semantic hashes, so the existing prototype models cannot supply the profile comparison for this cut.

EN 1992 starts on Sections, where Checks is the selected tab in the stack containing the viewport. The browser case now selects its declared Members mode. The opening draw rendered 864 vertices. The loaded-host diagnostic saw the new fixture's command pending for 35 seconds and applied by 40 seconds, followed by geometry revision 1 to 2 with no browser faults. The maintained neutral policy allows 75 seconds to finish a fixture switch. Its archive receipt, action acknowledgement, new revision, locale and fault checks are unchanged, and the other remedy actions keep their 20-second budget.

The maintained signed Structural replay passed eight tests with 78 assertions. The EN 1992 route passed both locales in 136.9 seconds, EN 1993 in 27.6 seconds and EN 1994 in 28.8 seconds. The EN 1992 remedy and undo passed in 88.8 seconds. The private ticket runner now obtains its accepted routes from the same receipt closure as Play. Its scope and directory checks passed both tests with 35 assertions against the independent SQLite oracle.

The native CLI dispatcher's current generation panicked on the Norm example verifier while the fleet was building another native CLI from a corrected catalogue. Calling the previous retained frontend generation directly passed `examples verify norm` after the Structural refresh. The installed frontend will be verified separately after valid adoption.

The installer now probes the complete native command tree with `--language=en replica --help` before publishing a frontend. The existing top-level help and tool probes could succeed without constructing that tree. The scoped installer checks passed two tests with 1,894 assertions, including a candidate that passed both existing probes and was withheld when native help failed. The fleet build was already running on verified source cut `6205a536f989`, so its result needs a separate live smoke check.

The fleet installation selected native frontend `bf9f1d1e47da` from source `6205a536f989`. The current `repo --language=en replica --help` command exited zero and listed the complete registered tree, including Restore, Intend, and Relocate. `repo examples verify norm` also exited zero through that adopted frontend after the Structural refresh.

The Materials replay initially failed before the shell attached. The live renderer imported `WORLD_NO_COMPONENT_IDS` and `worldInstancePosition`, and the implementation exported neither symbol. Restoring those exports preserves the prior default coordinates and keeps unchanged position references stable. A focused native ESM check passed seven assertions, and the complete instance layer imported successfully. Replay restarted on the same signed Materials publication. See [the renderer audit](materials-host-instance-exports-2026-12-09.md).

The normal renderer test command exposed a separate Vitest startup failure. The common runner now uses the pinned Node runtime's TypeScript transform mode with its existing native config loader. A real runner fixture with a transitive parameter property passed with ordinary Vitest and with V8 coverage. The next live renderer run exposed two duplicate declarations after another edit landed in the shared file. Reconciliation kept one export for each helper and the stable position cache. The normal `repo test-file` route then passed all 12 renderer tests on fresh checkout `fa75375535dd`. The process-bundle assertion was reproduced on a checkout taken before the Vitest change and traced to two product-policy imports in the warden.

The bounded cache dry runs found no reclaimable retired, undeclared, or unreferenced objects. Five old, closed generated command logs from this ticket were removed, accounting for 261,591,040 allocated bytes. The release coordinator's active logs, input scripts, and written audits were retained.
