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
