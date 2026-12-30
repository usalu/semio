# DWG production verification

## Release status

The existing DWG production ticket is open. The Pages checkout is `/Users/ueli/Documents/dwg.semio-tech.com`. It contained only a README and the Git metadata before this pass. The checkout now has the custom domain in `CNAME`. No browser bundle has been staged and no Git operation changed either repository.

The shared static-site publisher recognizes the `dwg` site. Admission requires the DWG-only Stdio owner and Stdio CAD editor modules, their descriptors and receipts, and each required WebAssembly core in raw or managed gzip form. The site uses the publisher's IndexedDB routes and versioned release assets.

## Changes and evidence

- The Pages declaration passes the shared site schema under Ajv and agrees with the DWG variant metadata and component output names. The dedicated repository test is pending.
- The static storage route checks the content address before opening IndexedDB. A focused execution of the actual TypeScript route reproduced the bad write path and verified that mismatched content now returns HTTP 422. The fixture digest was computed independently with Noble. The packed-site Chromium test is pending.
- Viewport clipping now finds the boundary crossings on monotone curve spans. The language-neutral fixture covers a short circular arc and a Bézier segment that lie between the previous sampling points. Both expected intervals agree with Three.js. An isolated Rust harness compiled and executed the actual geometry and clipping source. Its results were 0.22992511914606073–0.23005345616261597 for the arc and 0.22999999999999865–0.23009999999999842 for the Bézier. The integrated scene test is pending.
- [Clipboard regressions](clipboard-lock-report.md) cover locked entities in Cut and displayed-space coordinates for positioned paste.
- [Codec protection](codec-graphic-report.md) preserves typed geometry and guards against rewriting native files with unpreserved entity proxy graphics. See the [schema scope](codec-preservation-scope.md) for what full preservation requires.
- [The acadrust browser oracle](codec-browser-oracle.md) checks the saved artifact independently and verifies that the authored line survives.
- [Browser verification](📓️dwg-native-browser.md) records the real DWG open, edit, save and reopen scenario and its staging dependency.

## Build and verification queue

- Fleet workspace release compilation found no eligible Darwin worker. Blocker `g1-m17-404` records the failure. A later retry found one registered Darwin worker and progressed to preparing the content session and package pins. Native local component compilation was also queued through the repository Cargo gate.
- Native AC1024 and AC1018 editor checks and the local browser build entered the repository admission queues. Host memory pressure delayed the compiler and test starts. The direct browser build later refused because it requires a supplied catalog root. The current published catalog excludes both Stdio components because their checked-in descriptors declare channel 25 and the host declares channel 27. The managed static graph build and source-cut React playground were requested as separate routes.
- The declared DWG-only components are different Cargo packages from the corresponding full Stdio packages. The release must carry the actual alternate components and their descriptors through to browser distribution. The release source and artifact provenance audit is in progress.
- Full coverage, production performance, native round trips, and browser behavior remain unverified. A release must pass real native DWG open, edit, save and reopen against the packed origin before staging.

## Release gate

Stage the checked distribution through the shared static-site publisher for the `dwg` site. It uses the intended Pages checkout and keeps its Git metadata and CNAME. Validate files and the native browser scenario against the packed release before the build is ready for the user's commit.

## Current checkpoint

Ajv accepted the static-site registration and an independent TOML parser verified the two selected Cargo manifests. The blob mismatch check and isolated native viewport harness passed. Sharp verified the expected visibility in the [thumbnail fixture](thumbnail-preview-report.md). The native thumbnail regression remains queued. The [grip selection regression](grip-selection-report.md) and [clipboard regressions](clipboard-lock-report.md) also await repository test results.

The DWG distribution now requires the exact declared alternate artifact owner. The [release graph audit](release-graph-audit.md) records the remaining producer gap. The captured source-cut path holds the correct authority for a development serve, while the managed release path still builds the full production packages. The release typecheck and focused test timed out. TypeScript syntax transpilation passed for the release edits.

The local editor check (85144), alternate component build (76255), source-cut browser playground (70579), and shared browser suite (95127) await admission. The fleet compile (57886) selected a Darwin worker and stayed in pin and lock preparation. The ordinary graph run (34258) was cancelled after the component owner gate showed it could not provide alternate artifacts. Mesh cleanup reclaimed about 3 GB while keeping the disk above its 24 GiB floor. The compiler lane still needs more available disk. The Pages checkout contains its CNAME and has no staged index or DWG components. The packed native browser round trip has yet to run.

Targeted local cleanup reclaimed 20.0 GB from one explicitly identified quarantined compiler store after checking mount boundaries, age, live locks and open files. The focused test advanced past the disk reserve and is now waiting on memory. A Linux fleet retry could not read the replica divergence report within its deadline and declined worker selection.

The [draw-order regression](thumbnail-preview-report.md) independently passed against SQLite. Native scene test 66027 was routed to the scene library. The host now has about 50 GiB free and memory admission remains the pending local gate. The host mesh found no eligible orphan processes.

The [session isolation regression](document-session-report.md) independently confirmed the same and different envelope cases against SQLite. The Rust test, which drives the actual editor command, remains queued. Fleet admission and stranded-cache reports are tracked as g1-m17-412 and g1-m17-413.

Focused strict TypeScript checking passed for the [native browser test](📓️dwg-native-browser.md). Cut-aware distribution now derives its component and supporting product paths from the same authorized source cut. The finite bundle entry is still under development. The browser has no usable release origin.

The repository-registered Bun fallback passed the DWG Pages admission test (22 assertions), the shared publisher suite (22 tests), and the complete shared Chromium suite (9 tests, run 20261226T233711382Z-41085-wjtkih). The shared Chromium fixture verified blob validation, reload, pause, recovery and release upgrades. The DWG browser test itself type-checks and is discovered by Bun. It skipped without a DWG release origin. The production component owner and static build-cache tests also passed (7 tests), and both cut-root and held-channel tests passed.

The managed source-cut request, renderer and descriptor emitter now admit both named DWG React prototype variants. The held component plan also applies both declared alternate packages, where it previously treated the selected list as a single component and refused the exact prepared roster. These regressions failed before the fix and passed afterward. The repository-registered fallback passed all 15 request, renderer and emitter tests in run 20261226T234125419Z-60247-546vtv. The prototype launch (35395) awaits local memory. The older source-cut release request (70579) was cancelled after the release request restriction was identified. The finite authorized release bundle is still pending.

The [finite build handler](finite-release-build.md) now authenticates a distinct build channel, passes exact cut-qualified artifact readers into Vite, and publishes under a cut-qualified output owner. The route remains guarded pending release renderer and emitter support. The prototype watcher (16999) is waiting for its local DWG origin.

The [release staging gate](finite-release-build.md) now packs a candidate, runs the native browser and acadrust verification before writing to the Pages checkout, and rejects incomplete distributions. The empty-distribution run 20261226T235416985Z-21494-qpy8rl left the checkout untouched. The release renderer tests passed through injected compiler and publication ports. The real renderer, emitter, native browser and release staging results remain open.

The exact release renderer and emitter tests passed. The root route was enabled for a real captured release trial in session 11498. Its wrapper automatically runs the packed native browser and codec gate before staging. The output was still absent at launch.

The [release emitter checks](release-emitter.md) passed for captured release pins, producer provenance and held completion readers. The live release trial entered the local resource admission queue. A second Darwin fleet worker had available host resources but refused the build because its checkout was still working. The Pages checkout still contains only its README, CNAME and Git metadata.

The [ellipse regression](cad-interaction-audit.md) fixes the longer-second-axis case in the command, typed input and live ghost. Three.js independently verified all five neutral geometry cases. The DWG browser test now covers the committed architectural drawing along with the editor-created drawing. Strict TypeScript passed and Bun discovered both tests. They skipped without a running DWG origin. Raw component-only requests 76255 and 57886 were cancelled after remaining in admission and pin preparation respectively; the full trial 11498 remains active.

The [completion check](completion-check.md) matches each requested outcome to its current evidence. The latest exact source-cut and Pages admission suite passed 7 tests and 97 assertions. The source-cut restart keeps the fresh request valid, and the session artifact reader now uses the publisher's documented size bound. The live trial and native editor tests remain queued.

The [block library](block-library-report.md) now supports localized search and paging through all named blocks while keeping the five-preview render budget. The five SQLite-verified fixture cases passed. Native panel and interaction regressions are queued.

The [grid tracking fix](cad-workflow-audit.md) preserves orthogonal and polar constraints with grid snap enabled. The independent Three.js oracle passed all six cases. The native editor regression is queued. The [release admission audit](release-admission-audit.md) found no reusable DWG release or prototype in the mounted product cache. The g1-m18 targeted fleet retry was refused after preparation. The actual release trial remains in the local admission queue.

The [sheet library](sheet-library-report.md) now supports ordered search and paging through all paper-space layouts. The [Insert picker](block-library-report.md) uses the same search and paging as the block library. SQLite passed the five paper-space cases and the six block cases, including a selection beyond the former 32-choice limit. Both native groups remain queued. The older prototype launch and browser watcher were stopped to leave the full release chain as the single end-to-end browser route.

The [sheet deletion regression](sheet-library-report.md) covers draft and selection cleanup when the visible paper space disappears, while retaining the gesture if another sheet is deleted. The [text property correction](cad-text-property-fix.md) preserves case and exact content with one blur commit and explicit clearing of mixed selections. SQLite verified three sheet deletion cases and all five property cases. The native tests are queued, and the declared test dependencies match the DWG lockfile.

The [original-byte save path](native-original-save-result.md) binds exact-version browser input to the owned, unchanged import archive. Original-source tests passed, including ownership, cancellation and multi-page input. The packed DWG browser test now requires a byte-for-byte unchanged architectural save. The [thumbnail batch](block-preview-batch-report.md) removes repeated drawing indexes and membership scans on library page misses. The [clipboard dependency fix](cad-clipboard-style-result.md) remaps copied DIMSTYLE and LTYPE text style references into the destination drawing. Rust syntax checks passed for the inspected changes. Native tests and release publication remain pending.

The [renderer original-save verification](native-original-save-result.md) now passes all 54 tests, including open-time custody, changes before attachment, and an edit racing download. [First-drag constraints](cad-drag-fix.md) now use the same anchored ortho, polar and perpendicular geometry in preview and commit. Independent geometry matched the fixture. The primary release trial advanced in the local queue after the broad native check was cancelled. No Pages build is staged.

The active release acquired its initial grant and entered generated-input preparation. Its nested prepare command remains queued. The SVG export work now slices bounds and item rendering through cancellable retained work, with known per-entity and final-output limits described in [svg-retained-export.md](svg-retained-export.md). Source inspection also confirmed a separate AC1018 production gap: the existing writer refuses full AC1018 object snapshots, and the bundles labeled as AC1018 examples carry AC1024 headers. No AC1018 version-stamping workaround was applied.

The [native version guard](ac1018-native-write-gap.md) now refuses a save whose snapshot header would differ from the editor’s declared version. Six independent version cases passed. The [packed browser verifier](📓️dwg-native-browser.md) now includes the real typed proxy graphic fixture and tests unchanged delivery alongside edited-save refusal. The external test-file request advanced to an actual Cargo run on g1-m18. The primary release remains in generated-input preparation awaiting its nested memory admission.

The [picked hatch region](hatch-region-summary.md) now traces intersecting supported line and arc outlines and filters unrelated geometry using conservative bounds. Four neutral cases passed the polygon-clipping oracle. AC1018 foundations now include isolated [R2004 object framing](r2004-object-frame.md) and [inline codepage text](r2004-inline-text.md), with independent byte checks and pending native validation. These are not a full-document writer.

[Selected hatch boundaries](hatch-open-curves-audit.md) now join separate LINE and ARC edges into exact closed loops. Five neutral cases passed the Three.js area and endpoint check. Native command and topology tests remain queued. The older writer work now includes an isolated [AC1018 Classes section](r2004-classes.md) and a reader correction backed by the local format specification and independent encoder. This does not yet enable complete AC1018 saves.

## Release source-cut regression recovery

The later live source had dropped two release imports. Restored source-cut product roots and alternate component owners in distribution and restored the authenticated finite-build consumer in Vite. The DWG regression uses both authored variants and checks alternate owner paths against SQLite. Missing variant components fail before an incomplete release can be copied. BuildScript imports cleanly in run 20261227T012205722Z-66085-jmhay5. The combined release, held renderer, and browser suite in run 20261227T012545075Z-91954-p5vw5j passed 28 tests with 304 assertions. It skipped three native browser cases because the packed origin was unavailable. The managed Vite caller passes a temporary --outDir and returns the managed published path independently of the overlay default.

The active release is still in generated-input preparation, pending its nested quota. The Pages checkout contents are unchanged. Points selected from open hatch chains and future native open cancellation are being investigated separately. The AC1018 mandatory Template bytes have an independently checked fixture. The full AC1018 writer guard remains active.

The staged-session divergence fix now plans leases from the actual prepared variant projection. Vite verifies the corresponding staged inventory and session inside its held input window. Run 20261227T013508610Z-45717-c7ndye passed 29 focused cases and skipped the three native browser cases awaiting the packaged origin. Native open and picked hatch progress are in [incremental-dwg-open.md](incremental-dwg-open.md) and [hatch-region-summary.md](hatch-region-summary.md).

The combined run 20261227T014629636Z-14799-g0b2w2 passed 31 focused tests with 317 assertions. Four browser cases loaded and require the live packed release, including a test that cancels a held file transfer without changing the open canvas. The latter trips before the native decoder and does not verify cancellation mid-decode. The dimension orientation and measured ghost fix is recorded in [cad-dimension-audit.md](cad-dimension-audit.md). Native geometry execution and Pages staging remain pending.

The DWG snapshot now preserves the actual native version on import, including nonempty modern files, preventing the AC1024 writer from silently downgrading an opened drawing. See [dwg-source-version.md](dwg-source-version.md).

The browser acceptance test file passed strict TypeScript in run 20261227T020258500Z-25556-0nrzu4. The prepared-session and component reader type-check expanded into their transitive repository graph and was stopped by the host warden at 4,989 MB in run 20261227T020314536Z-28684-o66w04, before reporting any type result. Their focused Bun release tests remain the completed checks. The native snapshot fixture has a compatible-worker request queued as session 36823.

AC1018 writer prerequisites now have independently parsed neutral fixtures for the file-level classes, summary, template, auxiliary header, dependency list, empty revision history, header-units prefix, and restricted LINE, ARC, CIRCLE and LWPOLYLINE frames. These are isolated wire encoders. The content-bearing AC1018 full-file guard remains enabled. Module tests still need native execution.

Run 20261227T021429124Z-13177-pl9cmi reconfirmed 31 focused release checks, 317 assertions and four browser cases awaiting the packed origin. The native Open cancellation paid-turn regression is session 17060 and the exact source-version oracle is 85573. The stage capacity report found no supported way to seed the existing generated-input request independently. Session 11498 remains the single owned build-and-stage pipeline.

The shared renderer now reads keyboard-cursor metadata from retained picture chunks. All 57 focused renderer tests passed, including the new chunk transition. DWG point entry advertises the same cursor. The browser suite now exercises keyboard Line creation in the seed drawing's native round trip and preserves mouse coverage on the architectural drawing. The browser test type-checks, and native execution awaits the packed origin. [Keyboard point entry](cad-keyboard-point-entry.md)

The AC1018 low-level writer now also covers object stream assembly and section-relative offsets, more table controls, APPID, a constrained BLOCK_HEADER record and additional header fields through CELTSCALE. The public file prefix preserves the separate version fields of an independent native example. AC1018 content-bearing output remains disabled pending the complete object and header graph and third-party validation. [AC1018 bootstrap](ac1018-bootstrap-audit.md), [Public prefix](r2004-preamble.md)

The compatible-worker native test fallback ended without worker placement. The local finite build's generated-input stage was still awaiting its 1,792 MB memory grant at 6,622 seconds. No release surfaced for Chromium or Pages staging. [Release admission](release-admission-audit.md)

The shared renderer had lost both original-byte Open binding and unchanged Save delivery. The restored path now passes 57 scope tests. The paged owner has a registered channel and the contiguous path passes cancellation to archive load. Both focused runtime suites passed 16 tests. The exact import revision receipt remains outstanding. [Original-byte custody](native-original-custody-restoration.md)

The finite release suite reproduced three regressions after shared source changes. The received-root dispatch was also sending build requests into the server. Its restored branch passed the four focused CLI tests. The main release pipeline completed its first generated-input step and is still queued for the second. BuildScript and Vite custody are being restored on the current source. [Received-build dispatch](received-dwg-build-dispatch.md), [Release admission](release-admission-audit.md)
