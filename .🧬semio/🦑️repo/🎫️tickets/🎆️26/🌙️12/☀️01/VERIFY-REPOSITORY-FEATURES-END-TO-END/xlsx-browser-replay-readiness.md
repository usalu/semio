# XLSX Browser Replay Readiness

## Office guest build and browser input gate

The replay tool can now run its input schema checks independently of Office publication. The input-only and browser paths use the same fixture selection. An input-only dry run lists the exact cases and runs no host or browser work. Full replay continues to require a pinned replacement digest and verifies the Office WASM fetched from the running host.

The input schema run passed all 17 selections, nine in Strict and eight in Transitional, covering 13 distinct packages. It includes the marketplace fixture, escaped text, rich text with phonetics, a shared formula master, array recalculation and fallback, array creation, and array clipboard scenarios. Raw logs remain in the ticket build workspace.

The managed Office build passed the native descriptor phase and was confirmed live in the guest build. The latest sampled guest progress was 373 compiled and 30 reused with no component staged. The browser path still served the known earlier core digest. A new component publication and matching browser round trips are required for an end-to-end verdict.

## Office digest verification in the browser gate

The journey now records every distinct successful Office WASM URL observed by Chromium. It checks each URL against the replay host and streams the complete response into the pinned SHA-256 comparison, without using a cached response or following redirects. Streaming keeps the full 230 MB component out of Bun's response buffers.

Bun transpiled the updated journey. A loopback server exercised six paths using the current digest check, covering two valid URLs, a wrong second digest, partial content, a different origin, a redirect and no observed fetch. This verifies the check itself while the Chromium journey still awaits publication.

The Office guest remains active. A sampled build update showed 406 units compiled and 30 reused with no component staged. The browser build has yet to produce a replacement digest.

## Published Office source receipt

The replay tool can now compare the Office publication receipt and source inventory with the current XLSX Rust files. It reports the browser core digest, the component digest, the source-tree digest, and any changed or missing recorded files. A full browser attempt also records this evidence beside its browser and schema results. Input-only verification still runs independently.

Four isolated checks passed for matching sources, changed bytes, a missing file and a mismatched receipt. The current published core was explicitly refused by the publication check. Its receipt records 124 XLSX Rust source paths, with 27 changed and 0 missing in the live checkout. That published core cannot certify the current XLSX code.

The guest build was confirmed live at 535 compiled units in the latest sampled output. It recompiled in its held lane after finding a compiler evidence difference for the shared plugin window source. No new Office core had been staged at that point. The browser comparison and native and Hub gates remain outstanding.

## Independent browser case verdicts

The replay now records an independent result for each workbook. A case failure leaves the remaining cases eligible, and any failed case still fails the profile. A stopped host or a replaced Office core ends the run against that host immediately. The profile does not silently omit a fixture or output if the two lists disagree.

Three focused control checks passed. They exercised continuation after a workbook failure, refusal before invoking a case when the digest changes, and refusal when the host has exited. The managed guest build was confirmed active at 586 compiled units and no staged Office component. The full browser gate is still pending.

## Array edit footprint check

The browser save oracle now compares every cell outside the intended B2:B4 array. It checks both the set of occupied addresses and the XML content at each unchanged address. The existing array anchor, dependent-cell, calculation and Calamine cache checks still run.

The oracle passed six checks using the tracked Strict and Transitional inputs and independently prepared saved packages. Both valid saves were accepted. In both profiles, changes to a non-witness cell and removal of that cell were rejected. These checks exercised the oracle without a browser session.

The managed guest build was confirmed active at 646 compiled units with no Office component staged. The publication check still rejected the existing browser core. Browser execution remains pending.

## Required source receipt coverage

Publication verification now also checks the changed shared list-delta dependencies and requires the worksheet, overlap, mutation and editor entry points to appear in the Office source inventory. It distinguishes a file omitted from the receipt, a recorded file missing on disk, and a recorded file with changed bytes.

Three isolated checks passed for complete coverage, a changed shared dependency and an omitted dependency. The existing Office publication omits two required XLSX files and has 29 changed recorded sources across XLSX and its checked dependencies. It remains ineligible.

The Office guest reached 657 compiled units and had five fleet jobs active in the latest progress sample. The monitored command handle was still live after a 30-second wait. No fresh component was staged, and Chromium replay was not started.

## Chromium executable preflight

The XLSX harness uses the Playwright dependency from the OS dev package and the repository browser cache. Resolving both the same way as the harness found installed Chromium 1248 for Playwright 1.64.1. The default user-level cache does not contain that executable.

A managed smoke check was submitted to verify Chromium launch with the replay flags and WebAssembly JSPI support. Its handle was still live after 30 seconds, waiting for memory-pressure admission. The Office build handle was also live, with the latest sample at 665 compiled units, five active fleet jobs, and no component staged. Browser XLSX execution awaits the replacement core.

## Chromium smoke result and native gate

The managed smoke check was admitted and exited successfully. Chromium 156.0.8078.4 launched with the XLSX replay flags and reported both WebAssembly and JSPI support. This verifies the browser runtime. It does not exercise the Office guest or a workbook.

A managed single-job Cargo request was submitted for `model_laws` and `array_creation_laws` on the current checkout. The Office build handle remained live with no staged component. Native test results, a fresh published Office core, and the XLSX browser journeys remain outstanding.

## Managed replay after publication

The Office build progress counters reached 730 compilation completions, including retries, and 568 cache reuses. The component had still staged zero guests. The native `model_laws` and `array_creation_laws` request cleared orchestration admission and is waiting for compiler host capacity.

A task-local watcher is active. It waits for the component command's successful publication line, saves the source receipt verdict, rejects the known old core digest, and starts the complete browser matrix pinned to the replacement digest. If shared source changes outpace publication, the matrix can still test the published build and the saved verdict identifies the source coverage gap.

## Final Office compile admission

The Office build reached the final `semio_hub_stdio_office` compilation unit. The compiler gate estimated 10,649 MB. Samples showed 4,166–5,090 MB available locally, with a 2,458 MB margin required by the gate. The managed job remained live with no staged component and no unit offloaded in the latest sample. The browser watcher therefore had not started Chromium. The native model and array test command remained live on the compiler host-capacity resource.

The build's fleet wait expired after 20 seconds without a claim from a larger worker. The compiler admitted a local solo attempt. The memory warden cancelled that attempt at 3,663 MB resident during critical memory pressure, and Office iteration exited 1. No guest was staged or published. The watcher for this build was stopped. The registered browser smoke and input schema results remain valid, and fresh workbook replay is pending a successful publication.

The native test command has since cleared the host-capacity wait and started compiling the pinned snapshot. No test result was available in the latest check.

## Office partition source receipt

Replay publication validation now checks the prototype browser receipt identity and target. Its required source inventory includes both Office entry points and all eight family dispatch and registration units. A focused fixture passed complete coverage, changed XLSX registration bytes, an omitted registration unit, and mismatched package, profile, and target. The test input is [audit-xlsx-office-provenance.py](audit-xlsx-office-provenance.py).

The current served core still has the previous digest. Its receipt covers two of the ten Office assembly sources, omits the eight new family sources and two previously required XLSX sources, and has 30 changed recorded sources. A fresh publication and replay remain required.

The normal partitioned Office iteration is now running. Its task-local runner checks the component command's exit status, records the publication witness and runs the full 17-selection browser matrix only after a fresh core is published. The separate native registered-surfaces command also captured the updated Office lock and is still in flight. No result or new compiler peak is available yet.

## Published Office registration contract

The replay gate now matches the materialized compact descriptor's SHA-256 to its receipt. It compares the published JSON's ordered app identities, dialects and roles with the committed Office descriptor, along with hosted kinds, activation and capabilities. The existing publication passed the descriptor check for 20 registrations and still failed source freshness. Synthetic tests reject an unrelated compact descriptor and an omitted published app. These checks cover the registration contract that the Office partition must preserve. The native registered-surfaces test remains separate.

## Current placement and native gate

The retained insertion harness was rebuilt from the live source. Its Strict and Transitional comparisons with cold placement passed. The native model and array process obtained the 171 MB of additional memory needed by binary mutations and advanced to the binary I/O registry. It runs the earlier snapshot. The replacement Office process remained in the initial command admission queue, so no browser replay started.

The partitioned Office command subsequently obtained its initial 768 MB grant at 5,066 MB available and entered the component script. The latest sample had no component publication or browser start. The native XLSX command remained live and continued through ZIP dependencies on its earlier snapshot.

## Retry admission diagnosis

Both the native XLSX and replacement Office commands remain live. A repository doctor dry run identified the active graph request as the largest memory holder during the wait, at approximately 6.3 GB reserved. The graph host reports one active request and no published generation. The supported host stop drains every request, and the diagnostic found no scoped cancellation for the active read. The separate Office registered-surfaces and XML node-clone tests have begun dependency compilation on their pinned snapshots. Neither has a test result.

## Whitespace in browser saves

The escaped-text browser case edits A1 to a literal escape-shaped value with two leading and two trailing spaces. Its save oracle now requires `xml:space="preserve"` on the saved inline text element and checks exact Calamine readback. The previous oracle expected a trimmed readback even though it checked the raw XML bytes.

The focused oracle test passed for Strict and Transitional packages. In both profiles it accepted a saved witness with the declaration and rejected the same value without it. It preserved the pre-existing shared-string CDATA and checked the unchanged cells. The test uses synthetic save outputs and the real replay oracle. A fresh browser save remains to be verified. See [the oracle test](audit-xlsx-browser-whitespace.py).

The native Office registered-surfaces Cargo command on snapshot `a35de64927a7` failed before test execution after the memory warden cancelled its compiler process under critical pressure. The separate XML clone test remains active in dependency compilation. The pinned XLSX native retry and the browser component retry remain live. No new browser publication was observed.

## Both retry commands admitted

The host warden cancelled the previously active graph slice worker under critical pressure and reclaimed its memory. The XLSX native retry then received its 1,536 MB Cargo grant and entered the repository build command on snapshot `e5badf872575`. The Office retry received its 768 MB command grant at the same sample and entered component iteration. The graph service is still running and has queued a new plan. Neither retry has returned a test or a new Office publication.

## Native retry with the framework facade export

The managed native run on snapshot `e5badf872575` finished with Cargo exit 101 before executing either XLSX test suite. Its job construction module required `NativeReadinessInterruption` through the job context facade, which the captured facade did not export. The live facade exports the enum and witness together, and the job root re-exports the facade through `semio_framework_job_context`. A fresh managed run of `model_laws` and `array_creation_laws` is active. The independent Office retry completed Cargo recipe synchronization and entered build planning. Publication and browser verification are pending.

## Native retry after cache policy correction

Snapshot `ced6cec82f04` stopped at `door.capacity` with exit 1 and reference `c39b1cac`, before either native test ran. The repository validator and Ajv independently rejected `/elastic/rust/maximumBytes`: the policy declared 64 GiB for one elastic image while the schema and documented APFS per-image cap allow 32 GiB. The policy now uses 32 GiB. Both validators accept the corrected declaration and reject the previous value. The runtime budget parser still reports the 96 GiB sharded Rust filesystem capacity. A new native retry was started after the correction. The independent Office retry passed source admission for all 511 units and received a three-core compiler lease.

## Corrected policy reached capacity admission

The managed native retry captured snapshot `0413a849cf5b` and passed the earlier cache policy failure. It is now waiting on a 1536 MB Cargo orchestration grant while the host is under memory pressure. Neither suite has executed. The independent Office pipeline is compiling the native plugin descriptor emitter before the Wasm build. Its Cargo stream recorded more than 350 compiler artifacts and is still producing output. The browser runner is waiting for publication.

## Native retry admitted after cache policy correction

Snapshot `0413a849cf5b` received its 1536 MB Cargo orchestration grant and entered the repository build script. Neither native suite has reported a result. The Office descriptor build is still active. Its Cargo stream reached 390 compiler artifacts without an error diagnostic at the sampled point. Both the synthetic Office provenance harness and the escaped-text oracle harness passed again on the current tools. The latter accepted preserved spaces and refused missing declarations in both XLSX profiles. Fresh Office publication and the actual browser workbook replay remain pending.

## Native compilation and deferred Office source edits

The managed native retry passed source admission and launched Cargo test compilation on snapshot `0413a849cf5b`. Neither test binary has reported a result. The Office descriptor compilation reached 424 Cargo artifacts. It logged deferred source edits in the shared job crate root and construction module. The retained Cargo source owner permits compilation to continue when it holds the admitted bodies, then requires consumed-byte evidence from rustc before accepting an artifact. Both sessions were confirmed active after these events. No fresh component or replay result exists yet.

## Office descriptor emitted by Cargo

The managed Office retry produced the native `semio-plugin-describe` compiler artifact and reached descriptor capture and Cargo provenance verification. Earlier planning emitted locked capture errors, but the same live run continued to descriptor emission. Wasm publication has not been observed. The native XLSX run compiled the framework job construction code without reproducing the earlier missing export diagnostic at the sampled point. Its suites have not reported a verdict.

## Office descriptor provenance accepted

The managed Office run completed native descriptor provenance, staging and consumption. It moved into the next Cargo plan, while the independent native XLSX suite continued compiling dependencies. The latest graph observation reached inference 620/620 with a graph worker still holding a lease and the host below its spare-memory floor. No new Hub run was launched under that pressure. No fresh Office Wasm publication or native suite verdict has appeared.

## Office Wasm compilation started

The managed Office guest build completed source admission for all 723 units and began Wasm compilation. Its latest sampled scheduler report counted 297 completed units, of which 294 were reused, including 19 fleet hits. No component is staged yet. The native XLSX Cargo run remains live without a suite verdict. The XML coordinate regression passed again after investigating paged allocation. The retained storage proposal was documented separately, and the admitted Office build inputs were left intact.

## Wasm work cancelled under critical pressure

The managed Wasm pass reached 405 units, staged no component and exited 143. The wrapper confirmed exit 1 and did not launch the browser. The warden recorded cancelling Cargo PID 26463, which was using 1705 MB against a 768 MB grant at critical pressure and 167.23 MB/s swap-out. The command ended before final linking, so this is distinct from the earlier final-unit cancellation. Once the warden returned to calm and the host reported 4403 MB available, a warm retry of the registered Office build and provenance-gated browser runner was started. The previous native XLSX job remains live.

## Browser replay requires successful source provenance

The build wrapper previously allowed the browser process to launch when the publication checker returned nonzero with valid JSON, provided its digest differed from the old core. Direct replay likewise saved the provenance report without enforcing its source coverage result. The direct-entry regression reproduced this with a correct core digest and a changed Office registration source. Both entry points now require successful provenance, and direct replay binds the stored report to the pinned digest before starting browser work. The synthetic harness passed with valid source coverage, refused both changed and omitted sources before browser work, and verified that the wrapper stops after a refused publication check. The dry run still selects all 17 workbook/profile combinations. No browser process ran in these checks.

## Current published component refused

The tightened publication gate was exercised against the live browser cache. It refused the known pre-fix Office core `b891893a99984568db5357bca62ab586c62c7b6f94c8c511a806b1a43bd0b635` with exit 1. Its receipt still accounts for 20 registration surfaces, while 32 tracked source bodies changed and 10 required source entries are absent. This is a gate refusal before browser startup. The warm managed build remains in capacity admission while the native test process continues compilation.

## Source inventory rows bound to the receipt digest

The verification harness reproduced an acceptance bug by adding an unrelated row to the source inventory while leaving its digest and component receipt unchanged. Replay now recomputes the SHA-256 over all source rows ordered by UTF-8 bytes before it checks XLSX coverage. The updated harness passes the canonical inventory and refuses the altered one, alongside the existing omission and stale-source tests. The production TypeScript parser and the Python replay checker independently computed the same digest from the 4,562 rows in the local published inventory. That component still fails current-source coverage and cannot start browser replay. The Office and native test handles were both still live at inspection.

## Current schema preflight passed all replay inputs

The current replay ran its input-only ECMA schema check through the registered Python tool. It exited 0 with all 17 selections passing, nine Strict and eight Transitional. This verifies the actual input packages wired into the browser replay. The Office component remains queued and the native test process continues compilation. There is no browser export, reopen or authenticated Hub result from this run.

## Warm Office retry admitted

The warm retry received its 768 MB command grant at a sample with 6473 MB available and the 2048 MB floor. It entered the workspace component runner and source admission. The native XLSX process is still compiling plugin dependencies. Neither verification path has produced a new component or suite verdict.

## Warm retry detected descriptor source changes

The warm retry reached native descriptor acquisition and refused the previous emitter as stale against three changed source files, first the shared job construction module. This processed the deferred edits observed in the previous descriptor attempt. The registered pipeline is rebuilding the emitter before re-entering the Wasm pass. The independent immutable native XLSX snapshot is still compiling. Both handles remained live.

## Warm rebuild staged the native descriptor

The warm retry completed native descriptor provenance, staging and consumption. It entered the next Cargo workspace selection with a grown cache lane. The native XLSX process is still compiling plugin reactor dependencies. Neither handle is terminal. Wasm publication and browser replay are still pending.

## Warm Wasm retry passed the earlier cancellation point

The warm retry admitted all 723 guest units and completed 415, of which 403 were reused. This exceeds the previous memory-cancelled run, which ended at 405. No final component has staged. The independent native XLSX job continues through the plugin testing dependencies without a suite verdict.

## Native retry after the XML snapshot export

The managed native build on snapshot `0413a849cf5b` exited 101 before either XLSX suite ran. The XML diff imported `validate_xml_boundary_parts`, which was present in the pinned document module but missing from the pinned XML snapshot facade. The current facade explicitly re-exports it. A fresh managed run of both suites was submitted after confirming the old run terminated. Browser replay now also requires the facade source in the Office build receipt, and its synthetic provenance regression passed. The independent warm Wasm run reached 689 completed units and remains live with no staged component.

## Native bootstrap refused the sealed dependency path

Native retry snapshot `a2ab0314390a` exited 1 before Cargo. The authorizer reached the bare Vite dependency through the Vitest configuration loader and refused its physical path with reference `add910d5`. A focused Bun probe resolved Vite beneath the managed dependency image from the live root, but from the sealed root the same installed file is physically outside the source snapshot. TypeScript resolves to the same external image. Work is underway to bind the installed resolution to the verified dependency-image authority while keeping authored source paths closed. No third test retry has been submitted. The Office Wasm job remains active and reported 768 completed units.

## Cargo startup closure no longer loads Vitest

Cargo and its environment boundary now depend on the narrow owned-invocation validator. The graph caller re-exports the same validator and retains its prior request checks. The actual live source census completed successfully with 1809 files and no Vitest files. A fresh managed run of `model_laws` and `array_creation_laws` was submitted. The warm Office run completed 776 units and reported one running on the fleet; no component had staged at inspection.

## Browser failure evidence stays with each case

The managed Chromium journey now writes each failure screenshot beside the workbook output for that case. Two failures in one conformance profile previously used the same screenshot path. When Chromium has already closed the page, notice retrieval now leaves the original browser exception intact and still attempts the screenshot and browser cleanup. The focused Bun test executed the actual journey body with injected browser errors. It reproduced the masked error, then verified the original error, distinct screenshot paths and cleanup on two Strict scenarios. This checks failure reporting without running the Office binary or claiming successful replay.


## Post-fix Wasm admission resumed

The managed Office Wasm build admitted the previously held binary mutations unit after reporting 181 seconds of admission wait. At 27.1 minutes the run reported one local unit, one fleet unit and no admission waits. At 27.6 minutes the compiled count increased from 540 to 541, with one fleet unit still active and no staged component. The separate fresh native descriptor build reached the Store engine branch dependencies. Both tracked sessions were still live. The build had yet to publish an Office core or start Chromium.

## Final post-fix Office unit started

The final `semio_hub_stdio_office_component` unit passed admission after the broker reported a 6355 MB estimate and at least 150 seconds of waiting. At 41.1 minutes the run reported one local unit and zero admission waits. The owned rustc process was executing with `opt-level=s`, `lto=off`, and `codegen-units=16`. Both tracked sessions remained live, with no staged component or browser verdict yet.

## Post-fix Office guest described and published

The real Office guest linked in 2846 seconds, and the managed descriptor stage completed where the previous build panicked on create-array-formula. Browser transpile and publication finished with one staged component and no stage failures. The canonical publication witness bound component `e044567a1849feb8554307f57a4ec4916ce90c3744bba4f50feec53b5009a35b` through transpile key `e933fdd7c2073beee7b082f8fab3887e568c7d51130cd9b067aa9b9195557838` to core `da80cda00eb805f4d3b111c66e15e2168f6bb92436dbe43ad6c9c4ebfc0a94c5`. It verified the descriptor digest, 20 registered apps, 152 XLSX Rust sources, 10 Office assembly sources, no required omissions, and no changed or missing source. The build separately reported drift from the committed declaration pair. That report requires review before any declaration update.

The owned wrapper automatically launched the digest-pinned replay. The Strict activation succeeded and Vite was ready on port 6274. The Strict browser pool initially waited for its 1536 MB admission. No Chromium scenario result had appeared at this observation.

## First current Chromium package failures

The Strict pool journey authenticated its same-origin Wasm response against the published core and passed boot, open, edit, save and reopen. Independent Strict schema validation then rejected the saved worksheet at its inline text `t` element because the pinned XSD disallows `xml:space`. The Strict escaped-text case also failed its saved-schema gate. The managed runner continues the matrix. The schema and serialization cause is under investigation, and neither case counts as an end-to-end pass.

## Isolated whitespace controls

The two schema-failed browser saves passed the independent cells check when invoked separately. On the actual Strict escaped-text save, the pinned ECMA-376 XSD rejects `xml:space`, and accepts literal padding, numeric references and CDATA with identical ElementTree text. The installed Calamine trims all three valid forms after reading. The prior oracle had required the illegal attribute to avoid this reader behavior. The updated escaped-text check requires exact parsed padding, correct escaped literal value and no added attribute, with Calamine still checking the decoded token and unrelated cells. It passed a schema-legal mutation of the actual save, rejected the original illegal-attribute output, and rejected a second control stripped of padding. These controls are not post-fix browser output. The first complete Strict scenario, rich phonetic text, passed the browser, saved schema and cell checks on the published core.

The controls used the pinned Part 1 edition and normative schemas obtained from [Ecma International](https://ecma-international.org/publications-and-standards/standards/ecma-376/).

## Shared formula replay and cell diagnostics

The Strict shared-formula case opened the workbook and eventually timed out in the cell wait helper. The first tree refresh returned a semantic `mutation.too-large` error, followed by authority invariant refusals. The failure screenshot shows A1 and B1 formulas on screen, with A1 focused. The original trace does not identify which cell wait failed, so it leaves the exact command and refusal origin unresolved.

The ticket's Chromium driver now records the replay phase, expected cell state, observed input value and dirty marker on cell failure. If the page has closed, the diagnostic still records the requested state and preserves the original error. A Bun check ran the actual transformed helper in both conditions. Remaining cases on the current digest use the updated trace as they start. A fresh publication check now refuses that digest against the current tree and identifies the three saved-text product files that changed.

The shipped blank-cell edit resolves to `RemoveCell`. Its canonical shared-master planner materializes the dependent formula and returns separate inverse leaves for the removed master and every dependent. The independent package witness found one dependent in both input profiles and translated its expression to `=D1+1` using OpenPyXL. The resulting effect accounts for three rows including the forward, while the ordinary derived leaf footprint allows two. This explains a source-level rejection if that edit reaches the Store fold. The browser trace still does not identify which operation raised the observed refusal.

The array-formula Strict browser case received a generic open-failed notice while host memory pressure was raised. The managed runner subsequently observed that the Strict Vite host had exited and skipped its unstarted Strict cases. The recent warden ledger records an overdue Vite cancellation during danger pressure. The runner continued into Transitional, where the old core reproduced the same `xml:space` saved-schema defect for pool and escaped text. This run's Strict array result does not establish a package or editor defect independent of host loss.

## Managed browser host recovery

The replay driver now restarts the profile's managed Vite host once when its process handle reports a terminal exit. It retains any interrupted attempt's logs and workbook before rerunning that case in a separate directory. It verifies the pinned core before recovery and after readiness, rejects an occupied port before spawning, and still reports live-host product failures as failed cases. The ticket test covers five branches using synthetic process handles passed to the actual case runner. The previous runner failed the recovery test. The changed runner passed interrupted-case retry, exit between cases, healthy-host failure, a second terminal exit, and digest drift. The ongoing replay loaded the previous runner at startup, so the real host recovery has yet to run.

A sixth recovery check exercises the actual replay-case loop with real, ticket-owned Python subprocess handles. The first child exits with status 75 during the case, and the runner starts one replacement, retries the interrupted case, then continues to the next case. Both child handles were collected. All six recovery checks passed. This isolates process-exit handling without a Vite or Chromium restart.

## Transitional array edit saved with invalidated caches

After a 483-second admission wait, the real Transitional browser opened the array fixture, refused the intentional follower-only edit, edited the anchor, saved and reopened it, then verified the served core digest. The driver incorrectly classified the deliberate follower refusal as an unexpected fault. It now allows at most one exact, scenario-specific refusal for the tested follower or duplicate-creation guard and still rejects duplicates and unrelated faults. The transformed Bun guard accepted the actual recorded warning and rejected it outside the intended case.

Running the independent saved-package array oracle separately exposed a product issue. The workbook contains the edited supported expression `A2:A4*3`, but its array results were invalidated rather than recalculated. The runtime recalculation path is under investigation. The original matrix result remains a failure.

## Transitional unsupported array fallback verified

The real Chromium fallback edited the anchor to `TRANSPOSE(A2:A4)`, saved and reopened the same package, and verified the served Office core. The launched journey still used the old all-warnings assertion and exited on the expected follower refusal. Separate checks passed on its actual saved file for official Transitional schema and for the unsupported expression, untouched cells, and deliberately invalidated caches. This distinguishes the expected fallback from the supported expression's missing caches. Array creation and clipboard replay remain pending on this core.

## Post-array publication and replay inputs

The next managed Office iteration was admitted and entered source admission. Its replay now requires the workbook constructor and the exact CreateArrayFormula payload schema in the component source receipt, in addition to the prior Rust and Office inventory. On the real older core, the updated witness verifies that the payload schema is present in its inventory and rejects its outdated digest. A new component is still required. The clipboard journey now scrolls the actual virtualized grid for the destination and source selections; Bun transpilation passed and real clipboard replay remains pending.


The post-array iteration exited 1 during Cargo owner initialization because the Hub dependency image's `node_modules` target did not exist. A subsequent live probe found the link target mounted, `repo doctor --only=storage` returned healthy, and Bun resolved the exported process context subpath from the Hub directory. The managed Office iteration was retried after confirming those dependencies were reachable. The native descriptor and authenticated Hub jobs were left running.
