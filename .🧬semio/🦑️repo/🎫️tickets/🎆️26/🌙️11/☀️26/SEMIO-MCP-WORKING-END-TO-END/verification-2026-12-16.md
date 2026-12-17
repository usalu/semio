# Semio MCP verification

The target is the semio stdio service in the repository MCP configuration. The repo MCP service is used for project operations. All verification on this host uses macOS on Apple Silicon. Fleet admission was unreliable, so the ticket also uses isolated native builds.

## Client and launcher

- The independent MCP SDK client in `sdk-check.mjs` launched the configured service with a fresh folder and restricted scopes. Discovery returned 29 tools, seven initial resources and five prompts. The client created, opened, validated and snapshotted a document, read its history, stopped the server and reopened the same folder read-only. The nine resources included the new artifact and its bytes matched exactly across process restarts.
- A manual restart check hit the SDK deadline while the gateway waited behind image reclamation and synchronously fingerprinted Cargo inputs. The hash took 66.47 seconds alone. Moving it to the repository's existing worker preserved its digest, allowed timers to fire and supported abort. The same configured client passed after the change. The old published binary still warns about an unsigned schema format. Registry-level normalization in the source build passed strict Ajv validation and the live SDK check.
- The publication watcher preserves a private executable across incomplete publications, detects changes via events and periodic polling, and disposes resources on shutdown. The prelude no longer stalls initialize or ping during native admission. The gateway test run included observation, failure, refresh and restart cases.
- A stale cache reclamation blocked the executable lease while a long-lived uploader held the mount open. After reclaiming over 20 GiB of inactive compiler output I sent SIGTERM to the retrying cleanup job. The uploader was left running. The inactive reset now checks for holders before queuing and under exclusive ownership. See [the busy image investigation](cache-gc-busy-image.md).

## Native and renderer checks

- The initial native build restored the split workspace crates, the media commit WIT conversion and its Rust exports. One receipt test and four turn-settlement tests passed. Eleven schema checks passed.
- The MCP Bun run passed 251 tests across 41 files and the native Vitest run passed 64 across eight files. The WFC fixture now supplies the required solver fields.
- The live bridge test uses a real native stdio server, real WebSocket, the React bridge hook in jsdom and the shell's dialog admission planner. Its 21 checks cover panel reveal and readback, window state, conversation in both directions, valid and invalid dialogs, and error mapping. The shell now emits its new snapshot after acknowledging each successful command. Both the live test and all ten hook checks passed. This exercises the hook without a rendered playground.

## Decoder

The old Note component intermittently panicked when its work budget expired after the semantic action. A scripted interruption reproduced the same unsettled construction action in the real matcher. The matcher now admits work before creating each construction action, retains an accepted action or completion between turns, and resumes the remaining work before selecting another key action. The scripted test forces both interruptions, checks the remaining charge and compares the field with serde. All three matcher driver tests and six schema library tests passed. These results supersede the earlier assessment in [the host investigation](host-cancellation-investigation.md) for Work denial at Post and release. Separate failures in arbitrary construction callbacks are outside those two clock tests.

## Rebuilt server

- Cargo built the native server with the updated decoder and repository development profile. With this binary selected through `SEMIO_OS_MCP_BIN`, the configured gateway answered while its capacity grant was pending. The SDK received the tools change notification and passed the full discovery, write and restart check. The same client passed directly against this executable. The published fleet cache still has the previous executable.
- The final Bun run passed 253/253 checks across 43 files including the fingerprint worker and busy image checks. The eight native integration suites passed 64/64. A further 21/21 bridge calls passed against this build.
- The isolated Streamable HTTP endpoint refused anonymous access with HTTP 401. The SDK authenticated, discovered all 29 tools and resolved a German context. The live action expiry schema accepts unsigned integer values and rejects negative and fractional values in Ajv.
- The generic artifact probe passed 31/31 assertions, including all five prompts and explicit refusals for plugin operations on an unbound artifact. The native process also identified the missing Note component when launched with the catalog alone. The older model cache was evicted by the host during this session.

## Native contracts and component build

- The final integration suite compiles all 58 live tool input and output schemas with strict Ajv. The 64 tests still pass. The README documents bounded discovery and publication replacement.
- All 138 main Rust library tests passed. A shared manifest fixture now resolves from the repository root across both calling crates. Its plugin label supplies English and German values for native and reuse terminology. The package descriptor is compared with serde. The missing document case now requires non-retryable `NOT_FOUND`, consistent with the separate missing-resource matrix. The malformed stored document still requires retryable `PLUGIN_UNAVAILABLE`. Ajv rejected the new folder fixture before the contract update and accepted it afterwards.
- The host stopped several unadmitted Cargo processes under pressure. A capacity grant enabled the final Note link to reach the component decoder, which rejected the excessive function count of the unoptimized guest. The subsequent native component build uses optimization for size and one linker thread.

## Search and policy

The installed catalog was selected explicitly through `SEMIO_PLUGIN_CATALOG`. The neutral framework serves gateway-only capabilities without that publication. The actual SDK queries in `catalog-live.mjs` reproduced multiple dialects of the same PDF insert command crowding out other hits. After scoring, the first matching variant retains its score and successive variants receive a decreasing share. File conversion variants are grouped per owner. The result retains every identity and has a deterministic order. The neutral two-dialect regression failed before the change. The final SDK test passed with the real publication for drawing a rectangle, adding a layer, exporting a PDF and adding a Note block. The eight integration suites passed 64/64 again after the last ranking change.

The compiler now treats undeclared gesture routes as input and uses the existing destructive and user-path lexicons to require approval. Explicitly reviewed gesture audiences retain their declaration. The SDK confirmed two BIM commands require approval and that an undeclared gesture was unavailable. The raw source audit is still independent of these protections. See [the catalog census](🔎️capability-census-2026-12-16.md). The installed declarations include 3,676 description findings, 392 unmarked destructive verbs, 15 unmarked user-path writes and 42 undeclared gesture routes. No generic prose was generated to stand in for reviewed plugin documentation.

## Native archive continuation

The first fresh Note guest loaded a document through create, open, validate and snapshot. Export reached sequence 95, returned MoreWork and then refused the next wire because the previous input was still on loan. The host had ignored the guest's pending-input bit in the fixed turn receipt. The host now resumes Poll without encoding another input until the guest consumes the retained one. The wire ownership check stays intact. The session reports whether it accepted the offered input through its existing metered return. The MCP queue can therefore retain a completion across turns. The SQLite and Ajv round checks passed, including two ordinary rounds, two consecutive continuations and a return to encoding.

The next fresh run passed sequence 95 and reached Ready after 200 polls in 181.6 seconds. Export correctly reported BUDGET_EXCEEDED because the load had already crossed the 150-second limit. A second load reproduced the timeout. The old process was stopped before the remaining dependent actions. A sample showed native decoding in 1,566 of 1,972 samples on the active thread. Six native decoding crates now use the same development optimization level as the existing metered host crates. Neither the operation deadline nor the remaining allowance for cancellation changed.

The SDK restart and HTTP checks, 64 Vitest checks and 31 generic flow calls passed again after the host continuation repair. The ticket probe uses a monotonic deadline, stops sending requests when it expires and detects a server that exits during a request.

The first optimized build still took 175.8 seconds to reach Ready. The second sample attributed the nested record machine functions to semio-os-mcp-plugin-runtime through generic specialization. This led to the development profile adjustment for that crate. The two queue fixtures and ordinary round fixture passed all 17 assertions with Bun, SQLite and Ajv.

## WFC solver wire fields

The first component build hit removed heuristic and restart enums. The bitmap snapshot projects both as strings. The editor, text projection, SQLite projection, inverse changes and tests now use those scalar tokens. The diff applies owned solver strings through a metered field preparation, with explicit retirement on cancellation. The test fixtures include invalid heuristic and restart inputs. All fourteen edited Rust files passed a parser check. The component build and live inference remain separate gates.

## Native runtime and action checks

With the generic decoder optimized at its point of specialization, the archive became ready in 98.0 seconds. The complete Note export returned 727 bytes in 101.19 seconds, within the original timeout. The independent Python decoder in `verify-note-export.py` checked both lengths, the exact 299-byte pack, the exact 237-byte SPR, zero child members and the absence of trailing data. The separate Note resource, job, prompt, context and error-path run completed 32/32 calls. The focused Rust build passed 21 plugin-runtime, three poll and 17 session tests.

The next calls revealed two distinct faults. The editor resolved app-owned actions through the literal wildcard instead of checking the concrete caller window. The caller also needed its active kind. The updated client journey first failed for the missing kind and then passed 12 tests and 159 assertions. The guest now checks the actual view binding even for app-wide declarations. The second fault sent framework history actions to the editor command parser. The new history route carries a typed request through the approval and revision checks and uses the artifact-command wire for invocation. A history operation has no transaction undo group. The test flow now uses editor mutations for transaction commit and rollback and separately exercises direct history and transaction refusal in `🧪️flow-history-saga.jsonl`. No unsupported transaction is reported as successful. The shell bridge suite passed all 21 cases, including dispatch to the addressed instance while a sibling editor has focus.

The strict Ajv check on successful schema reads used an undefined required-property test. A false property schema forbids the field directly. The independent SQLite oracle now distinguishes missing and malformed artifact storage and checks retryability. Six folder tests passed.

## Framework history

The rebuilt native binary passed six real Note operations covering context, creation, preparation, invocation of a new alternative, a second preparation and cancellation. The first preparation took 161 seconds under compiler load, including the cold guest load. Invocation took 10.4 seconds. The revision was unchanged across this branch operation and the receipt had no undo token. The check verifies the guest response, without independently examining the branch list. History operations cannot provide the reverse edits required by transactions.

The renderer route checks passed 22/22 with the checkpoint message assertion. The matching native message change was made after that binary was built. All 254 Bun checks across 44 files passed. The direct SDK restart, unsigned expiry schema, authenticated HTTP and 64 Vitest checks passed again on the binary with framework routing.

The matcher field for the pending metadata settlement went missing during a concurrent refactor. Restoring it and the empty initial state allowed both compiler targets to resume. The ticket's build helper applies the single-threaded linker option only to the guest component crates.

## Native checkpoint contract and interrupted work

The checkpoint-capable server passed SDK persistence, direct and configured discovery, unsigned expiry, authenticated HTTP, installed catalog ranking and policy, 64 integration checks, and the renderer bridge. The configured run used the built binary through `SEMIO_OS_MCP_BIN`. The plugin model environment for the separate direct tests is isolated under this ticket.

The dispatch fixture caught an absent message being serialized as null. The field is now omitted unless supplied. The shell coverage check now compares distinct on-wire discriminants against the complete named sets. Both creation and checkpoint requests use the same history discriminant. The six target suites passed 117/117 with Cargo, comprising dispatch 47, runtime 22, shell 22, poll 3, host sessions 17 and reactor 6. The framework workspace separately passed 100 manifest, 5 owned value and 3 record matcher tests. Those include interrupted work without key replay, explicit alternative names, named and unnamed checkpoints, and the required checkout identifier.

The host stopped the guest compiler at the final Note component. A metadata-only check rejected the earlier compiled libraries as inconsistent with the rebuilt dependency hashes. The four-component batch uses Cargo to rebuild those dependencies together. Its link helper serializes the final guest links and records the actual compiler arguments for resumption. No cached receipt was altered.

## Component type checks and build recovery

The native rebuild with optional checkpoint omission passed 64/64 integration tests using a single Vitest thread after a worker process was interrupted. The SDK restart and HTTP tests, catalog checks and live bridge also passed.

The WFC work uncovered missing 2D and 3D solver token codecs, operation declarations missing from split crates, missing tile symmetry and solver columns, and inconsistent grid preview payloads. Grid2D now persists symmetry and solver settings in SQLite. The Bun roundtrip check passed 4/4 with 152 assertions. The Grid2D transient diff matches its declared payload-only schema. Incremental preview state belongs to the running job.

A second cancelled guest link invalidated the compiler command's references when Cargo began replacing dependencies. The link helper now retains compiled inputs with ticket-local hard links. The separate WFC checker used Cargo's unit graph, target sources and compiled libraries. Matching the precise serde and serde_json builds used by the hub resolved conflicting type identities in the initial isolated check. A complete WebAssembly metadata check reached the root component with 47 units checked and no error. This check is distinct from an executable build or a runtime test.

## Executable guest checks

The [independent fill harness](check-grid-fill-vectors.py) passed all 14 applicable Grid2D ticks and 17 Grid3D ticks using the shared fixture and source ledgers. The harness covers ledger and fold behavior, excluding codecs and scheduling.

The memory guard cancelled concurrent LLVM code generation for the WFC root. Serial LLVM code generation finished the link. The fallback development build included 406,062,669 bytes of symbol names and was too large to load. The ticket strip step removes core debug and name sections, matching the intent of the regular WFC prototype profile. It reduced the guest from 732,287,312 to 323,490,951 bytes. The server size limit remained at 536,870,912 bytes.

The first live WFC preparation then reported a denied stderr request. Calling the same guest's actor preparation export under Node with a diagnostic stream reproduced the underlying panic in the WFC2D fault table. App fault names must contain at least three segments. Grid3D and WFC2D were declaring two-segment framework mutation messages in app tables. Removed those entries from the app tables, preserved the underlying mutation outcomes and added checks on every remaining app code. The Node probe exercises the preparation export in isolation, using stubs for imports. Live tests use the server interpreter.

## Plugin commands and inference

- The fresh text guest passed creation and native export, including the empty text result. Export took 138 seconds under compiler load.
- The fresh GIS guest passed all ten calls, including a successful inference, readback, cancellation, terminal event and refusal of a second cancellation. The first run's 60-second observer stopped before the job's own 120-second limit. The new observer saw the terminal cancellation after 121.31 seconds. The cancel request itself took 0.04 seconds. A separate generic job cancellation was accepted. This timing does not demonstrate prompt guest retirement. See [the GIS check](gis-cancellation-investigation.md).
- The second WFC startup probe identified a mismatched 3D cancellation proof. Four retained commands were missing from the published surface. The 3D declarations now include tile label, edge, rule and orbit controls. The tile media and rule forms supply the arguments read by the reducers. See [the grid check](wfc-grid-roster-audit.md).
- The first fresh Note preview admitted the pane then refused an unknown action. The existing guest wire supports both actions and commands. The old descriptor had 70 actions and zero commands for the editor. The actual component's describe export produced 45 actions and 25 commands, including addBlock and duplicateSelection. Replaced both committed Note descriptor files from that export and aligned the client pins with the declared command IDs. The live search returned the command ID. The staging identity includes both guest and descriptor bytes.

## Prepared image and input checks

I refreshed the WFC descriptor and binary pack from the guest's describe export. The Note and WFC actor preparations both produced actor images with the expected version and exact component hash. The model session only supplies an image when its digest matches the model under test. Ajv validated the solve and cancellation inputs against the BitmapSnapshot draft-07 schema, including an independent base64 round trip for the pixel fields.

The prepared WFC actor starts. Its first JSON import reached the semantic deadline before the artifact was created. See the [initial import investigation](initial-import-investigation.md). The host can now sample the declared cold job phase, epoch and fuel with SEMIO_DEBUG_COLD_ACTION=1.

The cold Note command preview reached an invariant refusal at sequence 205. A first independent probe with explicit x and y reached the 150-second limit after loading all 1,980 items and before preview. The Note command enum already provides zero coordinates during addBlock conversion. The [native fixture review](📓️native-note-preview.md) identifies which steps of the preview the native lane can exercise.

## Actor work and progress outputs

The rebuilt Note component passed a byte comparison of its exported descriptor and verification of its prepared image. Its diagnostic gave the cause of the refused poll at sequence 205. The original actor context rejected a change to issuer clock, deadline or work. The guest ledger previously recomputed work from available balances, which can increase when an earlier escrow claim is released. The new bound uses the preceding settlement on the same producer and deducts its fresh work. It keeps prepaid work separate and retains the actual receipt for replay. See the [currency investigation](📓️guest-work-currency.md). Seven Bun tests passed, including SQLite comparison of the new five-case work fixture.

The WFC cold trace recorded over 3.2 million host steps and 5.5 billion execution fuel without leaving Step. The two-phase IO job publishes Running with a payload after decode. The owned guest keeps that payload until the host reads and acknowledges it. Repeating Step retrieved the same held output. The frontier now distinguishes a missing outcome from a progress output, including an empty one. It borrows and acknowledges each progress page, then resets the extent and resumes Step without adding progress bytes to the result. The shared protocol scenario covers a pending step, an empty progress payload, a three-byte progress payload and a distinct five-byte result in two pages. All five Ajv and SQLite protocol tests passed.

The WFC timeout under memory pressure also produced a [cleanup refusal investigation](📓️import-retirement.md). One worker panicked on incomplete retirement. Later runs returned the semantic deadline error normally. The opt-in relay trace includes the primary and cleanup failures. The Drop invariant remains enforced.

## Configured launcher recheck

The SDK opened two fresh processes via the actual .mcp.json command with no binary override and a ticket-local folder. The first restart attempt read an empty tool list during warmup. The updated SDK probe registers the list change handler before connecting and waits for the real notification if the warm list is empty. The rerun observed both notifications. It returned 29 tools, 7 resources and 5 prompts on launch, then 29 tools, 9 resources and 5 prompts on restart. The stored artifact matched byte for byte. The previous published binary still warns about uint64. The ticket build uses an unsigned integer schema and passed the independent restart check, HTTP checks, all 64 integration tests and live bridge check again.

During cache cleanup, removing older ticket-local Rust libraries by age and count invalidated dependencies of an ongoing link. The affected build stopped with missing rlibs. The following Cargo runs rebuild the missing libraries. The repo-managed publication was untouched.

## Cold jobs and actor budgets

The native continuation, router and wake driver suites passed 87 of 87 tests with the released-reservation case. The host now limits a returning actor's enclosing work by its prior allowance less fresh expenditure. Improving header handling removed a false metadata starvation condition. The command cancellation check now observes the actual deadline, including the final observation. Its focused suite passed 12 tests. The broader Bun run passed 254 tests across 44 files.

The cold job controller now pages, validates and acknowledges progress separately from the result. The five cold job checks and seven guest checks passed. With the new host, the actual WFC import moved through its first progress report to the IO execution phase, where the component refused a missing construction recipient. The paired IO controls now split the existing job's allowance between native directions. A separate native probe using the real job caller, serde-independent nested receipt, and retained byte vectors produced the expected bytes and closed in one retirement turn. This probe uses the Rust libraries named by Cargo fingerprints. It supplements the actual guest import and the serde_json route test.

The original trial for retrying a failed input admission issued a duplicate epoch, then abandoned its first live trial. A controlled interruption at the point of failure publication exposed another fault. When the issuer cancels an unexposed receipt it must settle its outstanding preissued claim before clearing its permit identity. On a 64-bit native host the test also checks the safe refusal of an address outside guest memory. Where the address is representable the test requires a 144-byte loan. Invalid fixed headers no longer allocate a diagnostic string. The publisher refusal hook now arms in the publisher construction stage.

Two independent source errors surfaced during the Wasm refresh. A borrowed store snapshot accessor was missing, and plugin projections referred to a removed native encoding crate. The existing job exports now supply the encoding trait and owners.

## Component refresh and projections

The fresh native and WASI builds both encountered unfinished projection code in the shared plugin instance. The docs re-export named an absent enum. The projection-specific render, dispatch and worker branches called methods absent from the document envelope, which has no projection job state. No caller mounted the projection-only dispatch entry point. The instance now uses its ordinary typed operation scheduler. The declared projection producer, birth, mailbox, and retained-command payload are separate from this path. This build repair does not provide app-level projection capture. See [projection audit](📓️projection-migration-audit.md).

The standalone IO test completed a real nested receipt and released its owners after one close turn. The reactor now accounts the work and progress of failed retirement and selects the retirement yield check after the job deadline. The route and payload conversions still need finer accounting for large input. See [initial import investigation](initial-import-investigation.md).

The host uses the same session and producer over the history-to-command transition. The complete comparison is in the [command boundary investigation](📓️note-command-boundary.md). See also [publisher failure](📓️publisher-birth-failure.md) for the distinction between the single injected refusal and a separate payout failure, and [poll retirement](POLL-RETIREMENT-INVESTIGATION.md) for a possible interruption while the receiving child owns unfinished work.

## Live component rebuild

With the guest workspace rebuilt, the Note and WFC diagnostic descriptors and serialized descriptors matched the components' checked-in copies. Each prepared image passed the component hash and header check. The previous native server using these components reached Note's first command after loading and reading history. The guard identified a one-unit work increase across the two epochs. The prior actor allowance was 2,095,869,642 with 3,792 spent and 19 reserved. Its next allowance was 2,095,865,870, exceeding the permitted 2,095,865,869 by one. The host now caps the next enclosing budget conservatively by the full receipt. This can withhold prepaid work, without debiting it a second time in the purpose ledger. The unaudited difference between guest and issuer reservation counters still needs comparison.

Both native poll suites passed, four phase and fault tests plus eighteen session checks, including inline decoder receipt retirement. A separate failure test reached an accepted completion in the return publisher chain that could not be retired on a different Source turn. The original turn now drains parked completions on failure while the matching authority is still available.

The rebuilt WFC guest reached its second Step. The original host reported an invalid job header, refused to close, and dropped the activation job. The cold path selected the job decoder for every 184-byte Step response, including the dedicated actor failure response with the same length. It now distinguishes SAF1 and SJH2 in the authenticated journal, and runs failure fetch, recipient acceptance, and the original acknowledgment before returning the fault. The guest contract, actor failure handler, and relay passed a Rust metadata check together. Runtime verification follows separately.

## Command retries and publisher recovery

The native rebuild with an enclosing aggregate debit moved the Note preview past the original actor admission failure. The same 11-call action fixture then returned a structured guest error from the typed command producer. The command frame decodes a new request on each retry. The producer uses the action string's storage address, length and factory identity to check its continuation. The ingress already retains a paid copy of the exact name next to its arguments. The command preparation unit now verifies that name against the current request and borrows it for the producer. This preserves the identity checks for a retry of the same request and rejects a different name.

The latest guest contract run had 26 passing tests and one failing test. The focused run traced the latter to an active return birth preventing Source refresh during the cleanup step after the injected publisher refusal. The previous unsettled-completion panic no longer occurred.

## Cold IO retirement

The authenticated failure fetch sealed all 317 bytes from the WFC component. The primary invariant was “original Job retirement requires its existing decoder receipt.” A second failure during CloseJobs reached an already completed fetch. The second failure had obscured the original cause by ending the worker before it could return its answer.

The earlier isolated test called the fixture's receipted decoder constructor. The cold actor has only admitted its decoder prerequisites. Switching the test to that state reproduced the exact error, after the operation itself succeeded. The IO job now opens and settles the original receiving scope before execution when it has no decoder receipt. The same isolated test with an admitted decoder returned the nested result and closed after one retirement turn. The reactor job fixture also checks the nested result with serde_json and requires one paid retirement turn.

The next native binary passed SDK restart persistence, the unsigned expiry schema check, HTTP authentication and German context, and all 64 integration checks across eight files. End-to-end WFC still requires a freshly linked guest for the IO fix.

## Live action preparation

The rebuilt Note component passed the original typed command and reached a 32-row escrow publication during sequence 205. The host refused its first moved destination. The guest budget explicitly transfers live stock from a receiving scope to its constructed output. This changes the destination while retaining the same authenticated producer, purpose, source, birth, recipient, serial and epoch. The host now permits that transfer on a live claim and still checks all five cumulative currencies. The regression checks an origin change, a purpose change, a decrease and a move after settlement. The relay, router and wake tests ran 15, 43 and 30 checks successfully.

The next run observed serial 976 at epoch 108141 transfer from extent 208 to extent 32. The guest completed its preview at sequence 205 and MCP returned the preparation handle. Invocation failed in the VCS identity encoder with “original work requires its original caller loan.” The transaction arms received the original forwarded allocation authority without the current caller's work. The runtime exchange now lends that work for commit, group undo and group redo through the existing typed command lender. An already funded identity passes through unchanged. The updated exchange passed a direct Wasm metadata compile against the current graph.

The secondary-failure classification check now distinguishes a CloseJobs signal from a response belonging to the original failure. A distinct second failure during cleanup still needs its own delivery and retirement protocol. This run's observed second failure was a repeat of the missing native decoder receipt.

## Native verification after publication and IO corrections

The guest-contract Cargo suite passed 27/27, including refusal of a publisher receipt and authenticated recovery on the originating loan. The [publisher analysis](publisher-refusal-investigation.md) explains the remaining requirement for enough budget to finish recovery in that turn.

The IO test originally asked for a route refusal with only 64 copy bytes. Even 4 KiB total was insufficient for the nested receiving frame. The revised language-neutral fixture exercises a funded request with 1 MiB and a matching request with the original 64 bytes. They differ only in copy capacity. The funded case now returns the exact unregistered hop and the restricted case returns the physical grant error. All 66 reactor job tests passed when compiled using the latest Cargo test dependency graph via `contract-check.py --jobs`. This includes the original admitted decoder without a receipt and its paid close.

The latest native executable passed SDK restart persistence, unsigned action expiry validation, rejection of anonymous HTTP access, German context lookup and all 64 integration tests across eight files. The repository build preview timed out after 300 seconds. Native tests continued independently.

## Note transactions and revision checks

The updated Note guest matched both descriptor files and its prepared actor digest. Invocation now commits through a forwarded identity work loan. The first 11-call run passed the tool checks but exposed a flaw in the independent check. Note uses a stable base Pack plus an evolving SPR journal. A byte comparison of the Pack alone sees no change, and undo retains the earlier edit in the journal. The revised check reads the live head via a new preview followed by cancellation, compares the full Pack and SPR pair and checks the member count and warnings.

- All 17 action calls passed. The baseline and undo heads matched, the invocation and redo heads matched, and the two heads were distinct. The 299-byte Pack stayed fixed. The journal sizes were 237, 781, 883 and 985 bytes.
- All 15 transaction calls passed. Rollback preserved both files, both prepared actions could then be cancelled, and the committed transaction changed the journal from 237 to 781 bytes. The original process had already started with the stale Pack-only assertion. Replaying the corrected independent assertions over its captured MCP responses passed.
- All 17 history calls passed, including expected refusals of non-reversible transaction members. Both snapshots across rejected transactions matched. The checkpoint preview preserved the requested message “Review α” and direct invocation succeeded.

The repository publication build also timed out at the tool boundary after 300 seconds. The newer isolated native executable remains the build under test.

## Full controller sessions

The longer client kept the same Note actor open through export, repeated previews and cancellations, invocation, undo, redo, no-change and transaction rollback. Its old 2 GiB cumulative limit left 66,403,421 release bytes before a 67,108,864-byte transport reserve. The policy now funds 4 GiB each for cumulative capacity and release. Per-turn limits and wall deadlines are unchanged. The SQLite-backed regression failed on the old policy. The repeat run verified transaction rollback, matching export archive, revision identities, no-change handling and notifications. The client stops on an invalid preparation or transaction handle and preserves the original error. The Bun checks passed 259/259 across 47 files after the scheduling check incorporated the new thread-local drive counter.

The WFC package had registered the bitmap factory but only published the four other routed services. The independent SQLite roster comparison failed for exactly one missing route. The rebuilt guest's exported descriptor and binary now include all five. Both matched the fixture and the live schema-filtered query returned the expected bitmap binding. The query had previously returned an empty page.

The new guest loaded both the 1×1 problem and the 64×64 cancellation problem through the real two-phase IO job. The live client observed progress, cancellation acknowledgement, terminal cancellation and unchanged document data. In this run 39 checks passed and two failed on one underlying solve refusal and its job state. A 4,096-item request had 23 items left for a 93-item return header. The new fixture checks measured headroom on all four retained axes. The client now supplies 1,048,576 items and retains the original byte, work and time limits. With enough items, the solve exposed a full 32-cell return escrow table. Narrowing drive limits to 2,048 and 384 items separately reproduced it.

The new admission path yields for a settled receipt awaiting host handback. It leaves local settlement and exhaustion with only live claims unchanged. The payload suite passed 23/23, including the independent handback fixture and exact-snapshot fencing. Native progress passed 20/20. The cancellation retirement fixture had been failing before its measured phase while constructing text on a 4 KiB grant. Funding text setup with the existing fixture bank preserved the narrow cancellation checks and exact heap assertions. All six receiving tests passed.

The SDK ran the configured command both with the default publication and with an explicitly forwarded executable override. Both persisted across restart. The first warm tool list may still report the cached unsigned format warning. The direct executable passed schema and authenticated HTTP checks and all 64 integration tests. A second full build through the repository tool was not confirmed.

## Stamped bitmap inference

The first acknowledgment-aware run exceeded the client copy grant while decoding a 30,642-byte header with only 28,557 bytes left. With a larger allowance the real cold route reached projection in about 27 seconds. The client now grants 10 million work units, 120 seconds, 1,048,576 items, 256 MiB of cumulative copy credit and 16 MiB each of capacity and release credit. The grants are upper bounds. The measured wire cases and the SQLite comparison of the five declared inference routes passed as part of 261 tests across 48 files.

The initial artifact host writes an SPR dialect stamp even for an empty journal. Both native tests that solve a real document failed after replacing the blank test history with the host's dialect and backwards section. The route now accepts an ownerless stamp exactly matching the bitmap schema, standard 1 and subset *. It preserves the replay requirement for edits, transitions, conflicts, viewer positions and owned children. A JSON matrix parsed through serde_json exercised eight cases through the real decoder and retirement path. The registered service test also compared the serialized solution and floating-point entropy against the shared client fixture. All 17 bitmap tests passed, including solver cancellation, inverse application, no-op handling and resize preparation.

The [default staging audit](🔎️default-mcp-staging.md) distinguishes the repository's published generation from the explicit executable and component manifests used to test changes in this ticket. The new test components are temporary. The checked-in component descriptors come from the guests' describe exports.

## Final guest and configured launcher checks

The optimized WFC component linked after interrupted builds and removal of stale ticket-local compiler intermediates. Its descriptor pair matched byte for byte. The independent contract check matched all five artifact kinds, service identifiers and payload schema identifiers. The prepared actor passed digest validation. A separate host library run passed all five tests after removing the temporary sealed-payload diagnostic. The live probes used the earlier native build, which still included that diagnostic under an environment flag.

The focused probe created the document through MCP. Its cold guest inference returned a complete successful result in 23.95 seconds. The declared 55-byte result matched the JSON schema and the fixture with pixels AA==, entropy [0] and contradiction false. On the 64×64 case, the client observed active work, requested cancellation at 14:25:36.624 UTC, read events at 14:25:36.671 and requested the verification snapshot at 14:25:36.706. The job was cancelled and the document was unchanged.

The independent SDK ran the repository command again without the executable override, listed 29 tools, nine resources after opening a document and five prompts, and confirmed the saved contents after process restart. The previously published server still emits an unsigned integer format warning. The fresh executable passed the corresponding schema checks. A repository build retry recorded a snapshot of 192,686 files but spent over eight minutes in capacity and graph preparation before cancellation. The package script requires a parent invocation from the repository. No local test build was copied into a managed publication. This limits the default launch evidence to the SDK check. The full component checks use the explicitly selected build and models.

## Final result

**41 of 41 checks passed in one native stdio client session** on 16 December, from 14:21 to 14:33 UTC. The final JSON result array contained 41 successful rows and the client exited with status zero. This session used a fresh folder, the configured scopes, the rebuilt executable, the staged Note and WFC actors, automatic action approval in the isolated test and no renderer bridge. The separate renderer test used an actual local WebSocket and the React hook under jsdom.

The client verified discovery, context, capability selection, creation and reopening, export against the persisted archive, preparation, subscriptions and update delivery, a real journal mutation, undo, redo, no-change behavior and rollback. It then discovered the bitmap service, created the problem, observed six progress messages, validated the typed guest solution and fetched the identical job ID in SUCCEEDED state. The independent larger submission was actively progressing before cancellation. It ended cancelled with the document unchanged.

The final SDK, HTTP and expiry rerun passed, including anonymous refusal, German context and persisted content after restart. All 64 integration tests across eight files, the live bridge check and the SDK catalog ranking and effective policy probe passed again. The installed-source Rust run had 205 passes and three failures in the independent [plugin declaration audits](🔎️capability-census-2026-12-16.md). Those failures and the [publication boundary](🔎️default-mcp-staging.md) remain relevant when interpreting the end-to-end result. No test threshold was relaxed to accept a failed job.

The ticket retains the test inputs, harnesses and investigation notes. Generated executables, staged component models, temporary document stores, command logs and compiler output were removed after verification.
