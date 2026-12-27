# Forms production readiness

## Responses

Reports above the inline budget were keyed by response count, first and last response IDs, and a partial column fingerprint. Interior response edits and changes to rating or scale bounds could reuse a report from another document state. Cached reports now use the canonical committed document revision, query, sort direction, and locale. Only committed renders can reuse a report. Row activations require a matching response in the current order.

The shared response fixture covers an interior edit in a 10,000-response document. The test checks stale report invalidation, the replacement match, and row activation on both revisions.

The Responses window declared itself an edgeless canvas even though it presents controls, a report, and a table. It now declares a table surface, which selects the renderer's chrome-aware layout. Horizontal controls can wrap in narrow windows. The surface declaration has a shared fixture and a serialization check. Full browser geometry still needs a fresh package.

## Verification

- The repo test plan selects the Forms response test crate. The remote run exhausted three worker attempts without admission. Fleet blocker `g1-m22-139` records the failure.
- The local file runner could not reserve space for its source snapshot and its live-tree fallback detected a concurrent source change before admitting Cargo. The exact MCP test runner timed out at 300 seconds. The first local CLI attempt compiled dependencies before cancellation. Its selectors omitted the crate's `mirror` module prefix. The corrected selectors waited behind the disk-space gate, and the retry was cancelled to prioritize the active release build.
- The local Pages checkout has the custom domain and README. The previous proof used a frozen copy of the source. The live catalogue descriptor build reached Cargo preparation before cancellation by the memory warden. A worker-side component build was requested separately.
- The prior proof served locally but reached Plugin Recovery in the in-app browser, then showed No plugins loaded after retry. The earlier browser findings about saving across reloads and reaching the Responses controls still require verification on a live-source build.
- The English and German viewer condition labels now describe the boolean check accurately. The TypeScript viewer walkthrough suite passed five tests.
- All 30 cases in the window component suite passed, including chrome-aware scrolling.
- All 14 cases in the shared field accessibility suite passed. The segmented-choice regression uses the DOM accessibility API to verify that the question names the group and the options keep their own names.
- Missing image sources now get a localized placeholder during answering. Try restoration now checks the question kind before discarding an unretained file reference. Rust tests were added for both, with execution still pending.

## Release checks

The site packer takes a built single-app distribution after Forms compilation. It validates the destination's custom domain and tracks the files it owns. The currently clean Pages checkout is `/Users/ueli/Documents/forms.semio-tech.com`.

The Hub workspace lockfile was refreshed for three existing packages, and full locked metadata passed. The corrected remote component build reached the upload stage, where it timed out during content checking. The native descriptor was retried after admission recovered. Commands and results are in [pages-release-status.md](pages-release-status.md).

The release check needs the live descriptor and browser bundle, an install validation against the Pages checkout, and browser runs for first visit and return-visit reloads. The browser runs should cover authoring a field, filling and submitting, switching between the three response views, and using the English and German preview controls. The prior proof exposed an edit-preservation failure after a return visit. Its reports and evidence are in [live-findings.md](live-findings.md).

The acceptance driver now treats a folder read-back error as a test failure. The reload journey edits the restored document, waits for the unsaved marker to clear, and checks that the edit and response both survive a second reload. The runner discovered 64 Chromium journeys across the two locales and found both cases in the focused successive-reload check. Journey execution requires a fresh served build.

## Current build evidence

- The native release retry reached the 636-unit descriptor-tool build and reported 549 unit publications. The host warden held further units during periods of negative memory headroom. The descriptor attempt was cancelled when available disk space fell to 2.32 GiB.
- The second worker retry reached host selection. The registered worker switched to a working state before admission, and the request returned without a component artifact. Its run receipt is `20261226T145255781Z-79164-8un7bh`.
- The scoped cache collector found zero reclaimable entries in the cargo-store and retired areas. The owner cleanup request `354090f38709` remained unacknowledged. The exact-test retry needed a 4 GiB lane plus the disk reserve while the host had about 9 GiB available.
- The final disk measurement was 3.67 GiB against the release recipe's approximately 14 GiB floor. The Pages checkout contained the custom domain file and README. The guarded reset of an older scratch graph cache was still waiting for a memory grant in command session `8875`.

## Static-site verification

The static-site activation and recovery helpers now use the document that owns the supplied element. The recovery screen explains clipboard and session-storage refusals in English and German and keeps retry available. The publisher suite adds a Forms Pages fixture and checks the bilingual title, permitted pane and engines, and canonical host with parse5. All 25 cases passed in run `20261226T151509059Z-87991-xd82qp`, including jsdom recovery tests and transactional promotion and rollback.

The scratch cache recovery obtained its initial 1024 MB grant after seven minutes. The command's generated-tooling stage then waited for a 1792 MB grant. There was no recovered space to count toward the release floor at that checkpoint.

The numeric report implementations handle extreme finite values without overflowing averages, medians, or histogram ranges. Adjacent small values use distinguishable labels, and extreme labels use compact notation. The focused TypeScript suite passed all seven cases. The native regression is recorded in [number-report.md](number-report.md).

The loader uses the network when the browser refuses optional program-cache listing, deletion, or lookup. The focused regressions reproduced each refusal, then passed against the fixed loader. The current static-site and response-report run passed all 36 cases in `20261226T152018721Z-24311-52en4q`.

The broader Forms TypeScript run `20261226T151819363Z-9683-kffhis` passed 56 cases. Its one failure needs the built `@semio-tech/forms-js` package for the package-name import. The normal package target captured its source snapshot and queued for a project graph worker with a 2417 MB minimum. The run was cancelled after 46 seconds of graph progress waiting. No package output was published.

The latest Rust fleet test reached the registered worker and timed out during content checking before worker execution, receipt `20261226T151558511Z-93429-sqebxo`. The workspace cleaner finished with zero eligible removals, and the fleet-owner cleanup request expired. The Pages checkout is clean on its existing branch, with no release artifact staged.

Shared links now read the Forms JSON definition before applying prefill values and write the matching literal shape. A shared fixture checks conditions, expressions, defaults, extension parameters, and score values. The focused TypeScript check passed. The combined static-site, report, and sharing run passed all 56 cases in `20261226T152123440Z-31107-j6o388`. The matching Rust fixture is still pending. See [share-transport-codec.md](share-transport-codec.md).

The fleet health report exposed two current Rust compile problems outside Forms. The graph assembly test now supplies the required cancellation callback to the sealer. The MCP revision readers now initialize the optional line field for sources that publish only the head and cursor. These fixes match the current signatures and existing fixtures. Native compilation remains pending.

The scratch cache recovery waited more than 12 minutes for its nested generated-tooling reservation before cancellation. The existing single-stage release launcher selected the checkout's declared `repo-cache-reset:cache-reset-graph` target without starting the unrelated playground tooling stage. It is waiting for its own 768 MB grant in command session `81433`. The current host disk gate still reports hard pressure.

The static loader's TypeScript entry passed a strict no-emit check in `20261226T152539713Z-51730-v9t4ar`. The same single-stage launcher selected the declared JavaScript package build and queued for 768 MB in session `44483`.

The TypeScript link and answer readers also lost precision when reading unsigned integers above JavaScript's safe-number range, including valid literal JSON received from the Rust writer. The exact-integer reproduction and codec ownership are recorded in [share-precision-research.md](share-precision-research.md).

The static-site suite was rerun after the concurrent part-integrity change. The boot fixture now supplies a valid content-addressed part and checks the network fallback after optional cache refusals. The latest run passed 29 cases, including synchronous clipboard unavailability and asynchronous permission denial, in `20261226T152827885Z-60179-jd8uky`.

The JavaScript package build obtained its grant after 260 seconds and completed through the declared `@semio-tech/forms-js:build` stage. The release build installed the package entry under its declared `dist` directory. The broader suite passed all 57 tests on rerun, including the package-name import, in `20261226T153104049Z-70756-pnmfe2`. The current checkout still has no native describe-tool publication, and available disk was 3.65 GiB at that check.

The single-stage cleanup obtained its 768 MB grant and retired one inactive scratch graph image through the repository's guarded operation. The host then had 9.35 GiB free, up from 3.65 GiB. This is still below the release recipe's approximately 14 GiB floor. The Pages checkout remained unstaged.

The optional second-tab notice now tolerates Web Locks inquiry and acquisition refusals, which previously reached the failure screen or produced an unhandled rejection. The static-site suite passed 31 cases in `20261226T153323647Z-80089-4zmf17`. The combined static-site, report, and sharing suite passed 59 cases after the first exact-integer implementation in `20261226T153356701Z-82231-xs27ts`.

The native descriptor retry started after the scratch graph cleanup and queued at its generated-tooling stage for 1792 MB. It was cancelled in favor of the declared native describe-tool stage, which needs a smaller initial grant and is queued in session `81261`. The other guarded scratch cache request is in session `81744`.

The asynchronous TypeScript share and answer-file readers now reuse the bounded lossless JSON syntax reader, and link writing preserves intrinsic integer lexemes. The precision fixture also covers prefill, progress, and cancellation. The consolidated suite passed 117 cases against the final source in `20261226T153933156Z-7116-6nht8o`. A package build from that source is queued in session `1758`. The Rust sharing test uses the same precision fixture and still needs native execution.

The latest accessibility run passed 14 field-control cases in `20261226T153824909Z-1597-2x8jze`. The framework's WindowChrome configuration passed 110 cases in `20261226T153913025Z-5513-6dw0en`.

The last capacity sample at 15:39 UTC showed 8.12 GiB free under the hard disk gate and 327 MB of memory headroom. The latest Pages checkout status reported a clean existing branch. Native report, sharing, and browser persistence checks require a fresh runnable native/browser build.

## Forms Pages input admission

The Forms site now declares nonempty input files for its entry page, bridge, component JavaScript, descriptor, receipt, and all three component cores. Each core admits the raw or precompressed distribution form. Before the declaration, removing a core still passed preflight. The regression checks the missing-core refusal and the empty metadata refusal through the same admission helper called by the Pages command. Both Forms Pages cases passed in `20261226T154411674Z-32589-z709a1`.

The previous distribution's raw layout passed the new input check in `20261226T154451858Z-36291-goog26`. This was a file-layout check on frozen input. Current-release browser acceptance and Pages staging remain pending. The shared static-site schema suite independently found the in-flight CAD `versioned` setting was ahead of its schema declaration in `20261226T154325301Z-28108-qta23y`.

The Forms configuration passed the individual site schema and preflight checks in `20261226T154602314Z-42325-r44xfl`. The current Pages command also completed a dry run from the frozen distribution against the actual Pages checkout. It planned 1,251 files and 84,482,111 bytes with zero replacements or removals. The dry run exercised pack validation, the site configuration, and checkout admission. It did not supply current runtime evidence.

The shared CAD configuration and its schema settled, and the static-site, pack, and startup suites then passed all 35 cases in `20261226T154820708Z-55139-jd26ht`. The Pages checkout remained clean after the dry run.

The named cleanup, native describe-tool, and JavaScript build sessions remained live at 15:48 UTC. The native release audit found no usable remote artifact in the last failed execution receipt. The sampled free fleet hosts were still unavailable for this build because of replica catch-up, a held build stage, or an undersized dependency image. For the next descriptor invocation, the direct `repo components describe forms --profile release` command issues the declared component build resources, while the ticket's playground launcher requests unrelated generated tooling first.

## Publishing across releases

Forms Pages now uses the repository's versioned release packer, with the entry page at the root and program assets beneath an immutable release URL. The publisher carries the immediately previous release assets so a browser tab opened before deployment still has its required URLs. The new Forms fixture reproduced the publisher ignoring an omission after versioning, then verified that an excluded model stays out of the release, a kept asset remains available, and the published entry page loads its versioned bootstrap.

All 36 static-site, pack, and startup cases passed in `20261226T155150555Z-78561-yqeth0`. The startup TypeScript sources and fixtures passed strict checking in `20261226T155200173Z-79740-fa51mk`. The versioned dry run against the actual Pages checkout accepted 1,251 files and 84,487,818 bytes from the frozen distribution, with no writes to the checkout. Runtime validation still needs a current browser build.

## Imported response chronology

The Results window now orders imported responses by their exact submitted timestamp in the table and single-response views. Duplicate timestamps preserve insertion order. Already chronological data still takes the direct windowed path, and larger unordered sets reuse positions cached by the committed document revision. The report suite passed its eight cases, including the independent d3-array ordering oracle. The source and regression details are in [number-report.md](number-report.md).

The browser journey now imports a distinct older answer after the duplicate-import check and asserts both sort directions. The Playwright configuration imports its load-aware timeout directly from the testing-level package entry. This restored discovery when the unrelated graph checkpoint module was temporarily unavailable. The two language variants were discovered in `20261226T155730621Z-19580-3ho6ag`. No browser was started by listing the cases.

The consolidated Forms, sharing, reporting, and Pages suite passed 123 source cases in `20261226T155441173Z-98875-mzaiux`. The journey fixture suite passed 17 separately in `20261226T155635945Z-12630-a09nxe`. The matching native tests remain queued behind the release infrastructure constraints.

## Snapshot and response text

The public Forms source now exposes lossless JSON artifact text encoding and decoding. JSON and CSV response exports preserve integers above the safe JavaScript number range in their emitted text. Scoring uses exact values for those answers. The shared fixture covers export, import, then sharing again, and the focused TypeScript check passed. A matching Rust test was added and still needs native execution.

The combined source run initially caught an in-flight publisher regression for human edits to previously published files. After the publisher and installation-custody fixtures settled, all 144 current source cases passed in `20261226T160115273Z-44905-ckwyq0`. The precise snapshot and export wire fixture, TypeScript verification, and pending Rust execution are documented in [snapshot-text-precision.md](snapshot-text-precision.md).

The native describe-tool build, JavaScript package refresh, and scratch dependency cleanup were still live and waiting on host capacity at the end of this pass. The Pages checkout remained clean after both dry runs.

## Live build-tool recovery

The current build tool imported an absent owner-checkpoint gzip codec and fell back to its stored tool generation. The codec now implements the existing v2 checkpoint schema and verifies both stored and decoded byte counts and digests before reuse. An independent fflate test checked gzip interchange in both directions. The new codec suite passed two cases in `20261226T160353909Z-61301-er9h1p`. The current tool loaded directly and passed three existing checkpoint integration cases in `20261226T160413241Z-63664-1obsy2`, including reuse after interruption and rejection of corrupt data.

The current Playwright runner discovered all 64 Forms journeys in `20261226T160413263Z-63665-05udwa` using the live build tool. Native component production and browser execution still await host resources.

The entire owner-checkpoint and codec suites passed 26 tests in `20261226T160623562Z-79723-8kde1p`. The codec and its independent gzip fixture passed strict TypeScript checking in `20261226T161411365Z-35807-w2bpd4`.

## First-visit download and numeric Results

The Forms Pages bootstrap now downloads up to two verified parts at once and counts repeated addresses only once. The existing per-part buffer stays bounded. A user can pause the download, abort outstanding requests, and resume with the parts already cached. The controls are available in English and German. The shared startup fixture reproduced sequential and uncancellable downloads before the fix and checked bounded concurrency, duplicate addresses, abort, and retry after it. The Pages browser suite also has a German pause/resume scenario using an actual served packed fixture. Its host reservation was still waiting at 16:14 UTC.

The static-site browser test closure passed strict TypeScript checking in `20261226T161315985Z-29332-rq0zo3` after the duplicate install-preparation declaration was removed and the process progress union was narrowed. The installation tests now prepare their staged fixtures through the publisher's ownership marker. All 48 startup, pack, and installation cases passed in `20261226T161342666Z-32383-r8tidd`. The release progress formatting fixture passed separately in `20261226T161411365Z-35808-c3m44w`.

Results now compares and prints the original signed and unsigned numeric answers, so adjacent values beyond the JavaScript safe integer range stay distinct. The independent JavaScript BigInt and d3-array ordering oracle passed. Native tests for this behavior still need to run. The consolidated suite passed 155 Forms, Pages, and bilingual journey fixture tests in `20261226T161411365Z-35809-gdo8fq`. The Forms browser runner discovered 64 cases in `20261226T161219521Z-23235-a97jmc`.

At 16:14 UTC the host reported 5.55 GiB free with the disk guard at its hard threshold and negative memory headroom. The native describe tool, refreshed JavaScript package, and guarded scratch cleanup remained in the admission queue. The Pages checkout was clean and no distribution had been staged.

The current publisher dry-ran the frozen distribution again with the new boot script. It planned release `62e75085be11` with 1,251 files and 84,499,125 bytes and left the checkout clean. This exercised the new pack and admission path without asserting current Forms runtime behavior. The fleet store began returning host status again. Free hosts reported stale readiness or an unfinished replica catch-up. An any-worker release-component request reached the content session and pin/lock preparation, with worker execution still unconfirmed.

## Exact numeric validation and quizzes

The schema now checks the original integer against a number or slider bound, or a component's vector bound, and uses exact integer remainder for an integral step and base. A positive or negative integer adjacent to a limit beyond 2^53 no longer slips through after rounding. The shared fixture also covers exact equality to a bound, shifted steps, and the unsigned limit. Decimal.js independently verifies the fixture. The original implementation failed its first range case in `20261226T161820616Z-63887-rvapcb`. All validation cases passed in `20261226T162031296Z-77314-gpfjzu`, and the focused strict typecheck passed in `20261226T162031295Z-77313-kqeg6s`. The Rust validator reuses the same exact ordering law as reporting and scoring. Its matching test needs a native run.

Forms now receives the text of its native numeric control, preserving the external integer through validation, quiz scoring, Results, and exports. Rust quiz scoring compares the original number variants and the authoring editor preserves the exact answer-key text. The 167-case source suite, including the answering and scoring fixtures, passed in `20261226T162126278Z-83025-qoe42e`. Two new language variants exercise entering `9007199254740993`, scoring it against `9007199254740992`, and checking Results and CSV for the original value. Their bilingual fixture schema passed in `20261226T162323301Z-95147-hzraue`, and all 66 journeys were discovered in `20261226T162323301Z-95148-2wbwt0`. Release browser execution remains pending.

A React interpreter DOM regression verified that the native number input and its dispatched gesture both retain `9007199254740993` in `20261226T162412149Z-823-uuid5p`. The full journey TypeScript closure was terminated by the host warden at 5,184 MB in `20261226T162418695Z-1382-jybtg1` before emitting diagnostics. The focused validation and Pages browser closures passed, but the complete journey closure still needs to finish.

A focused renderer typecheck exposed undeclared bilingual Node Graph enable, disable, and disabled labels and an obsolete archive-poll argument. The declarations now include the existing labels, and archive polling uses the existing zero-argument helper. The focused content and archive closure passed strict TypeScript checking in `20261226T162700158Z-17182-n3eu6v`, and both translation-totality cases passed in `20261226T162643603Z-15438-5xri4r`.

The focused renderer and answering typecheck passed after those fixes in `20261226T162749232Z-22418-8tkmvs`. The input and answering tests passed 12 cases in `20261226T162726778Z-20150-xmknq6`. The interpreter verified both the exact opt-in string and the conventional numeric event in `20261226T162607876Z-11746-p3lbku`.

At 16:28 UTC the host had about 4.97 GiB free with the disk guard at its hard threshold and negative memory headroom. The named native tool, package rebuild, scratch cleanup, and Pages browser-fixture sessions were still queued. Fleet run `20261226T161648438Z-53782-aoxegl` was more than ten minutes into local pin and lock preparation. This path includes a guarded repository Cargo metadata operation before the request can be sent to a worker. No worker execution, fresh distribution, or checkout installation was observed. The checkout status remained clean in `20261226T162727432Z-20205-s65bs8`.

## Browser admission and fleet recovery

The Forms journey runner now checks the renderer's locale-independent Plugin Recovery marker during startup, after reload, and after journey steps. A recovery view can end the readiness wait with the diagnostic even when a Forms surface is still attached. The previous first-visit input-refusal exception was removed from the acceptance gate. The updated runner discovered all 66 journeys in `20261226T163137402Z-44703-us4m9h`.

The fleet mesh reported the graph checkpoint codec was missing on `g1-m14` before replication. The new source is now verified present there in `20261226T163137403Z-44702-0sy7jc`; the readiness loop resumed afterward. Its dependency partition is still unattached because dependencies require a current native stage. The Forms-only `cargo check` remote request was accepted by `g1-m18` and returned a verified failure in `20261226T163307984Z-54638-3hh6hn`. The worker could not locate the XLSX overlap path dependency manifest during Cargo admission, before it compiled Forms.

## Numeric defaults and chart ranges

Authors can enter a 64-bit numeric default in the inspector and see the same value restored in the Try control. The change and focused DOM fixtures are documented in [authored-number-precision.md](authored-number-precision.md). The summary range and discrete or integral histogram bars now preserve wide integer endpoints and neighboring values. Mixed fractional histograms and average and median summaries still use the existing binary64 arithmetic. The fixture and limits are in [number-report.md](number-report.md).

All 173 Forms, Pages, bilingual fixture, and authoring source tests passed in `20261226T164229451Z-12437-kpzkqw`. The authoring and reporting closures passed strict TypeScript checking in `20261226T164359845Z-21211-lg91ec`. Native Rust tests and all 66 release browser journeys still require execution.

The named Rust validation test file resolves to the small Forms test crate and its library target. The Fleet test API accepts the canonical checkout path without a leading `./`, which the local policy resolver confirmed in `20261226T164331299Z-18480-3rzmw0`. The targeted request `20261226T164351994Z-20537-vundt8` reached `g1-m16` but was declined after the replica cut gate. The fallback workers lacked the necessary memory or were absent, and the request ended before test execution. The release component request was still waiting in local metadata preparation. The host briefly reached about 9 GiB free, still below the 13.5 GiB hard disk threshold, and the scratch collector and native describe tool remained queued for memory.

## Release module admission and full journey typecheck

The packer now checks that HTML module entries resolve to local bundled JavaScript before it writes a pack. It resolves relative entries against their own pages and preserves encoded names, search, and fragments. The publisher separately checks that the final file list still contains every packed module entry after applying omission rules. The regression fixtures reproduced accepted missing and external modules, a wrongly resolved nested entry, and an omitted module in a valid versioned pack. JSDOM supplied the independent URL resolution oracle. All 177 combined Forms and Pages source tests passed in `20261226T165324953Z-81887-7tpjda`, and the focused pack and publication typecheck passed in `20261226T165324953Z-81888-5zj3eg`.

The publisher dry-ran the frozen distribution through both entry gates against the target checkout. It planned release `0f51f7b5fd8d` with 1,251 files and 84,500,189 bytes. Checkout status remained clean in `20261226T165531189Z-94878-8prkwd`. The frozen input remains evidence for packaging and checkout admission only.

The Play journey adapter now imports the existing small page-host module directly, avoiding the packaging and asset-build dependency graph in the journey typecheck. The full English and German Forms journey TypeScript project passed with Node's old-space limit set to 768 MiB in `20261226T165505668Z-91922-stal7u`. All 16 published-Play routing and serving cases also passed in `20261226T165505665Z-91923-d2bc6z`.

## Recovery retry and compiler admission

The regular Plugin Recovery panel now takes its reload fallback when a trapped actor has lost its shard mapping, or when rebuilding the shards only recovers some trapped actors. The targeted regression failed before the change, then all nine actor-trap and dead-actor cases passed in `20261226T170639878Z-63454-zxee8r`. The focused TypeScript check passed in `20261226T170654706Z-64803-ajv75r`. The frozen Forms revisit failure still needs a current browser reproduction. Its folder refusal and the supervisor's recovery state are separate observations. [Recovery source evidence](revisit-recovery-source.md)

The XLSX overlap implementation again has the independent crate expected by its workspace. Compiling it inside the vocabulary crate exceeds the repository's compile-unit line limit. The restored standalone manifest and four repaired lockfiles pass the focused limits and metadata checks. The local release remains queued, the fleet worker with the new manifest was not yet serving, and the Pages checkout remained clean. [Pages release evidence](pages-release-status.md)

The published split-file route forwards request aborts and response-body cancellation to the in-flight part fetch. The two cancellation fixtures failed before the change because the network port received no signal. The focused run passed both cancellation cases and decoded a part independently compressed by fflate. The strict route typecheck passed in `20261226T171059745Z-90705-8b72ax`, and the combined source suite passed 180 tests in `20261226T171059752Z-90706-9l74is`.

Clearing an entered number or an authored numeric default now sends the empty value through the Forms input transport. The renderer DOM regression, answering fixtures, and focused TypeScript check passed. The matching WGPU source regression still needs native execution. [Numeric clear evidence](clear-number-answer.md)

The English and German wide-number browser journeys now also fill and clear an optional estimate, check that it stays empty after blur, and verify a blank export cell alongside the exact integer. The latest 180-case combined source suite passed in `20261226T171420743Z-11160-dgjfqx`, all three focused renderer DOM tests passed in `20261226T171420637Z-11162-u1x86p`, and the full journey closure passed strict TypeScript checking in `20261226T171420745Z-11161-qs1dkg`. Discovery reports 66 browser cases in `20261226T171420782Z-11163-br7p3l`. Those cases still require execution against the fresh release.

Publication checks required build inputs again after applying omissions. Required groups can be satisfied by a stable file, a file in the active release, or a split resource served by its verified parts. The omitted-receipt regression resolved successfully before the fix in `20261226T171713571Z-30235-5rls0a`. The updated publisher rejects it and still admits the split component and stable asset. The focused strict TypeScript check passed in `20261226T171752219Z-35019-hkniha`. The frozen-distribution dry run planned the same 1,251 files and 84,510,327 bytes.

Quiz questions with points and no answer key now match the question-results and export behavior. They contribute neither points nor possible points, and an unkeyed-only form has no score. The shared fixture covers mixed and unkeyed-only responses. Its Rust twin remains unrun. Both release browser journeys now test that the unkeyed estimate contributes no points to the total. The combined Forms and Pages suite passed 187 tests in `20261226T171850849Z-41710-flneoz`, the complete journey typecheck passed in `20261226T171850845Z-41711-fzv50v`, and the runner discovered 66 cases in `20261226T171850849Z-41709-53txci`. [Unkeyed quiz evidence](unkeyed-quiz-score.md)

The static loader starts the application while the browser decides whether to persist storage. Pending and synchronously refused persistence both reproduced failures in `20261226T172036557Z-53238-ayoiqx`. Download announcements now use a dedicated text-only live region and skip repeated rounded progress text. The concurrency fixture observed five duplicate announcements before the change in `20261226T172206318Z-62999-tihglf`. All nine boot tests passed in `20261226T172217282Z-64283-tdd7z3`, and the focused strict typecheck passed in `20261226T172308010Z-69993-b4g0kx`.

The first combined test run following the storage change exceeded Bun's five-second default in the existing exhaustive SQLite truncation and corruption test. The same test passed in 3.40 seconds when run alone in `20261226T172249729Z-67891-s5grv6`. The expanded combined run passed all 191 tests in `20261226T172537367Z-85812-hhxpfx` with a 15-second per-test allowance for that fixture under concurrent host load.

Quiz totals and per-question results now index answers by question ID once in each computation. The 1,024-question reversed fixture observed 524,800 identifier reads in the previous score calculation and 1,024 in each indexed calculation. The results match independent Lodash and d3 outputs. Both implementations preserve the first of duplicate answers and continue to skip unkeyed questions. The Rust regression remains unrun. [Scoring performance evidence](number-report.md)

The loader and split-file route share an optional Cache Storage opener. If the browser refuses access to the API itself, both can still fetch components from the network. The original implementation failed both denied-access cases in `20261226T172818018Z-2676-7ddvm8`. All 15 focused startup and route tests passed in `20261226T172836836Z-4864-xxn5ts`, and the focused strict typecheck including the browser fixture passed in `20261226T172905616Z-8402-41g4eo`. The combined suite passed 194 tests in `20261226T173114237Z-24274-5utqmf`. The real Chromium fixture now requests startup and a revisit with both an unresolved storage permission and denied Cache Storage. Browser execution is pending.

The loader shows progress immediately while checking IndexedDB. A blocked request or a probe unanswered for ten seconds now exposes a localized status and a focused Retry button. If the timed-out request later succeeds, the probe closes its connection so that another attempt can proceed. Both storage fixtures demonstrated the previous indefinite wait in `20261226T173443060Z-46325-flvr6u`, and the startup suite passed 13 tests in `20261226T173527030Z-50418-0ojh9u`. The focused strict TypeScript check passed in `20261226T173527028Z-50419-r59t3c`.

The combined suite passed 198 source tests in `20261226T173554995Z-53259-nchosi`, including both late storage-connection closures and the current installation path-budget checks. The final focused startup typecheck passed in `20261226T173706220Z-60858-po95jy`.

The published router indexes decoded split-resource paths at installation. Unmatched URLs whose percent escapes cannot be decoded still fall through to browser Fetch. The original implementation threw before network dispatch in `20261226T173844853Z-71291-hkrjn4`. The updated test verifies network fallback and the exact bytes at an encoded Unicode program path using fflate and URL parsing. All five focused route tests passed in `20261226T173858942Z-73032-spkmo2`, the strict closure passed in `20261226T173914028Z-74806-1xulw7`, and the combined source suite passed 199 tests in `20261226T173914034Z-74805-kmvbca`.

The English and German browser suite now exercises removing a keyed quiz choice with the bulk editor and submitting a remaining choice. The test expects the keyed numeric question to determine the score once the deleted choice has no answer key. The complete strict journey project passed in `20261226T174025891Z-81390-lz4lyo`. Discovery reports 68 cases in `20261226T174025898Z-81391-g4hkjg`. Native authoring behavior and all journeys still require release execution.

The Forms editors now reconcile quiz keys when choices are renamed or removed. Bulk edits retain surviving keys. Deleting the last member of a previously nonempty key clears it, while an explicitly empty key stays empty. Both implementations use the shared fixture. The focused authoring suite and TypeScript check passed, and the 24-file combined run passed all 199 tests in `20261226T174341730Z-2599-g2u15p`. The Rust fixture still requires a native run. [Scored choice authoring evidence](scored-choice-authoring.md)

The declared Forms JavaScript release build completed. The emitted package identified `typescript:@semio-tech/forms-js:release` as its owner, and an independent import of the emitted file in `20261226T174538725Z-14552-cds0l3` verified the neighboring-wide-integer result and unkeyed scoring path. The native Forms composition and component manifests passed `repo limits`. The editor's original library test target exceeded three limits: 4,718 active lines, 319,597 bytes, and 33 files. The editor integration laws now have a separate same-package Cargo test target. The current four-crate limits check reports zero over, with 3,801 active lines, 247,927 bytes, and 31 files on the editor library test target. Locked no-dependency Cargo metadata resolves `editor-laws` in `20261226T174859259Z-44233-idc85x`. This limits check does not measure the explicit integration target separately. Native execution of both test targets remains outstanding.

The emitted JavaScript package also round-tripped the canonical snapshot fixture in `20261226T175101717Z-61724-rhq1zy`. The default and stored answer retained all digits in the serialized text and returned as the same unsigned values after decoding.

The finished editor split leaves the library test target at 3,465 active lines, 227,558 bytes, and 29 files, with zero over-limit findings. The separately mounted integration target contains seven source files, 1,441 raw lines, and 104,070 bytes in `20261226T175126489Z-65470-10e31b`. This inventory includes every declared path mount. It does not substitute for compiling the integration target or running its tests.

Matrix quiz keys now update after row and choice edits. Optional matrices retain surviving associations. A required matrix clears a previously keyed answer if an edit makes it incomplete, and an intentionally empty object remains empty. Shared authoring fixtures and the focused strict typecheck passed. The combined suite passed 199 source tests in `20261226T175403736Z-86808-6juq73`. The Rust fixture still needs to run. [Matrix key authoring evidence](matrix-key-authoring.md)

The choice editor now rewrites a bound equality literal in either operand order while preserving unrelated literals. Toggling an optional matrix to required clears a partial answer key and retains a complete or explicitly empty one. The two fixes pass their shared TypeScript fixtures. [Choice-binding evidence](choice-binding-audit.md)

The Results column builders now reuse one first-ID-preserving question-label index for piped labels. The 1,024-question fixture recorded 1,025 question-list reads before the change and one after it. Both implementations retain the shared label behavior, including unknown IDs and empty placeholders. The Rust fixture remains unrun. [Results performance evidence](number-report.md)

The full Forms typecheck exposed a missing framework module re-exported by the manifest entry. Fleet receipt `20261226T181142309Z-58223-9y0e7k` held the companion source and the same manifest-entry digest as the local checkout. The missing file was restored byte-for-byte without overwriting an existing file in `20261226T181231912Z-68099-2q1nn1`. Its manifest export matched a UTF-8 ordering oracle in `20261226T181252853Z-72381-9zhrys`. Both previously affected TypeScript closures passed in `20261226T181252804Z-72380-7p7098` and `20261226T181303846Z-74426-u5ylbn`. The expanded Forms and Pages suite passed 206 tests in `20261226T181252856Z-72378-02nu3v`.

The static boot loader now checks for other tabs after acquiring its own shared lock, closing the race where simultaneous starts both saw an empty lock snapshot. The optional lookup runs independently of the application startup promise. Two JSDOM-backed JSON cases reproduced the missed notice and the startup stall in `20261226T181723320Z-29674-zv5v3o`. All 16 boot tests passed in `20261226T181743571Z-34134-dspi7k`, the strict boot typecheck passed in `20261226T181753124Z-36025-poyrdw`, and the six-file Pages suite passed 64 tests in `20261226T181753124Z-36027-kkjmup`.

The Results exporters index matrix row discovery once per question, and the Rust writer indexes each matrix answer for column output. The shared transport fixture and a 256-row workload passed TypeScript. [Matrix export evidence](number-report.md)

The interactive wide-matrix renderer now exposes all columns in bounded windows and retains the chosen value while changing pages. Optional rows can be cleared individually. The expanded Forms and Pages suite passed 209 tests in `20261226T182306814Z-4480-wqxi4w`. Rust component execution and the 70 discovered browser journeys remain pending. [Wide matrix evidence](wide-matrix-preview.md)

The read-only Viewer exposes the full wide-matrix column list through independent bounded parts. The full source run including every discovered Forms Bun suite and the Pages tests passed 242 tests in 31 files, with 13,169 assertions in `20261226T183056926Z-11982-i6eswo`. Its scale laws cover progressive reporting, step-local validation, and response changes that read only the affected item. [Viewer evidence](viewer-matrix-columns.md)

The diagnostic inventory now uses the native admission counters and includes the explicit integration targets. All measured source and embedded input closures fit their limits across the four configurations. Five mounted Results fixture references were also corrected and recognized by the native source scanner. [Native source evidence](native-source-admission.md)

The artifact's formal discovery and exported-function runners expanded coverage to 272 source tests in 33 files. A combined run exposed mutation of a caller's options during a TypeScript choice edit. The copy-before-edit fix passed the regression twice in one process, and the visibility schema now passes strict AJV validation. The combined suite passed 272 tests in `20261226T184721358Z-45273-vj0sap`. [Choice-edit evidence](choice-binding-audit.md)

Try now uses exact question IDs and explicit private view facets. Reload restores answers independently of filtering and paging. The separate bounded refusal notice remains available at either Try capacity ceiling. Editable controls give a localized refusal when an ID exceeds the input transport limit. The current source suite passed all 272 tests in `20261226T185623525Z-72411-2ybwm0`, the strict browser TypeScript check passed in `20261226T185623510Z-72413-6e2lrm`, and the current native files passed an independent parser check. The 72 browser journeys and native assertions still await a fresh compiled release. [Try address evidence](try-address-audit.md)

The Pages publisher now stages only the tested preview bytes. The browser bundle's missing bounded-input module was restored from three peers with the same entry digest in `20261226T191957329Z-77672-0024e8`. A later manifest entry also reached this checkout before its companion module. Its companion now matches three peers with the exact current entry in `20261226T192153385Z-2418-tu74jb`. After both repairs, all 276 source tests passed in `20261226T192200480Z-3853-li4zdd`, and the browser suite typecheck passed in `20261226T192200482Z-3855-zp4eau`. Two adjacent MCP history revision stamps also now carry the correct history line. [Release status](pages-release-status.md) · [MCP source evidence](number-report.md)
