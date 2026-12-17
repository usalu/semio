# WGPU Segmented Download

The typed-operation scanner acknowledged lane 9 but WGPU discarded its metadata pages. The existing React runtime retains those pages per receiver and operation until the matching `OperationCompleted` event. WGPU now shares that custody, preserves acknowledgement order, starts an instance-scoped shard chunk drain only on the matching completion, and cancels custody and an active drain on instance retirement. Late download pages after retirement are refused.

The page host accepts explicit open/write/close/abort requests. Each stream has the shared 4 KiB chunk and 32 MiB total limits; the page also caps aggregate retained bytes at 32 MiB and 32 concurrent streams. Write refusal retires and aborts its slot. The request contract is recorded in `🚪️host-io/🧬️schema/📤️download-stream.json`. Instance IDs are globally allocated across WGPU plugin handles, so the instance/operation stream key is unique within a worker/page lifecycle.

The WGPU typed-page tests use the shared language-neutral download fixture, AJV to validate metadata and host requests, and Node Buffer as an independent byte oracle. They cover acknowledgement, exact completion matching, duplicate delivery, fault and retirement, late pages, ordered byte drain, cancellation, page-side delivery and refused-slot cleanup: 10/10 passed in `20261210T063140567Z-67223-wmxt0e`. The React typed-download suite passed 6/6 in `20261210T062446104Z-56800-t043wj`. The existing ACK fixture now compares the numeric receiver required by the shared wire contract.

The canonical repo target was refused during graph capacity planning (`20261210T062751946Z-60834-pkijem`). The first-party browser closure producer and check passed (`20261210T062946374Z-63367-zm542f`), the first-party worker producer and check passed after the lifetime fix (`20261210T063115947Z-66878-e5f6sk`), and the browser-boot producer with its generated-source assertion and check passed (`20261210T063322811Z-68714-z1a1s0`). These regenerate only source-derived browser carriers; they do not alter the accepted 488727 renderer, guest, or receipts. Browser delivery of the patched code remains to be verified separately.

## Changed Files

Paths below are relative to `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine`.

- `🧱️elements/🔌️PluginRuntime/📬️typed-result/🟦️.ts`: shared synchronous custody admission.
- `🎯️targets/🧊️wgpu/🐚️plugin-bridge/🧾️typed-operations-and-handle/🟦️.ts`: scoped custody and page acknowledgement.
- `🎯️targets/🧊️wgpu/🐚️plugin-bridge/🧾️typed-operations-and-handle/📤️segmented-download.ts`: bounded worker-to-host drain.
- `🎯️targets/🧊️wgpu/🐚️plugin-bridge/🔌️plugin-module-loader/🔌️plugin-handle/🟦️.ts`: completion and instance lifetime.
- `🎯️targets/🧊️wgpu/🚪️host-io/🟦️.ts`: bounded page stream and delivery.
- `🎯️targets/🧊️wgpu/🚪️host-io/🧬️schema/📤️download-stream.json`: language-neutral stream request schema.
- `🧪️tests/🗞️wgpu-typed-operation-reply/🟦️.ts`: neutral fixture, schema oracle, byte oracle and races.
- `🎯️targets/🧊️wgpu/🎞️frame-worker/🤖️generated/🟨️.js` and `🎯️targets/🧊️wgpu/🚀️browser-boot/🤖️generated/🟨️.js`: regenerated checked browser carriers.
- `🎯️targets/🧊️wgpu/📦️packages/🟦️typescript/📋️project.json` and `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json` (repository-relative): schema-owned browser closure projection.

The full latest WGPU suite passed `20261210T063140567Z-67223-wmxt0e`; React custody passed `20261210T062446104Z-56800-t043wj`. Production browser behavior after the patch has not yet been observed.

## Palette Dispatch Diagnostic

Patched headed transfer `20261210T063658511Z-74332-tokzw9` timed out waiting for a browser download after Enter in the command palette. The generic `dispatch_action` chrome ledger does not include app `shell_command` invocations, so the absence of an Export PNG row there does not establish that the command was never sent. In the shell keyboard path, Enter first activates a currently focused chrome control; otherwise an open Search overlay calls `activate_search_item(search_selected)`. That method logs the exact chosen entry, dispatches `command:` through `dispatch_command`, and closes the palette after dispatch. The downstream settled-command trace names the command and its effect count. Capturing those existing traces, followed by typed-page and completion events, distinguishes input routing, command refusal, and download egress. No palette source change is supported by this evidence yet.

Opening and editing the palette calls `set_palette_query`, which sets the owned query input focus. The preceding chrome-focus branch requires that no input be focused, so ordinary focused Search Enter should reach `activate_search_item`. The existing `palette chord ... focused=` and `palette activate ... chose=` traces can confirm the actual runtime path.

## Guest Result Publication Diagnostic

The supplemental browser run `20261210T065315148Z-97325-vs4bdl` dispatched the real export command. The last sampled Raster callback was still in PNG encoding at 1,048,576 calls, with neither an output page ready nor a pending page. The next observed actor turn returned idle, and no Download lane page or operation completion was observed. This does not establish that the producer had finished encoding.

The guest result handoff marks a page presented only when `take_result_page` returns an actual page. `NativeResultPages::capture` immediately transfers that page into an occupied reactor slot. The same poll drives those slots, and an occupied slot contributes to more-work until its wire is emitted or the owner closes. Therefore a merely captured and unsent page cannot, by itself, explain the observed idle. Instance contention and operation cancellation, failure, or retirement remain possible; the captured log does not include a final operation-stage census. The shared bounded drain did not reach its poll budget and is not proven responsible.

For the next matched build, opt-in diagnostics in Raster `✏️editor/📤️export/🦀️.rs` report output sealing, handoff, fault, callback failure, admitted terminal/cancellation and initial retirement with operation identity. The reactor `🏃️runtime/📮️publication/🦀️.rs` reports capture of a Download page and its exact token. These only observe transitions and use the existing diagnostics preference. The existing browser frame probe must still establish actual wire delivery and acknowledgement. These diagnostics have not been compiled or run; no source-level cause or successful export is claimed.

## Captured page lost during a surface render

The authorized WGPU preview served instrumented generation `4ef85702c4bcdf45762c9635`, verified by running `20261210T084427488Z-98906-jc84ar` against its staged receipt and held source. The headed Chromium workflow triggered the real palette’s Export PNG command. Run `20261210T084442891Z-99144-h1izny` reached Raster’s PNG seal, download handoff and completion retirement. The reactor captured receiver 1, operation 320, generation 3, sequence 0, attempt 1. The ordinary WGPU queued and standing consumers reported no download page or completion for that operation. Chromium timed out after 90 seconds without a download.

The passive observer in `20261210T084727588Z-4198-fjw8f7` located the same result page on an ordinary `raster-composite` surface render. The render path handed the effects to `leftoverFriendlyEffects`, which filters every shell frame. That path skipped typed result observation and the page acknowledgement, so the reactor could not advance publication for the download. The probe was stopped after recording the raw lane-9 page; it was a diagnostic run on the original renderer and browser bundle.

Document archives use `AppChannelClient` and `ArchiveTransfer`: `ReadDocumentArchive` waits for a matching `DocumentArchive` reply; load and merge also drive ledger command replies. The same render filter can discard those ordinary caller frames if they happen to arrive in a surface render or its acknowledgement turns. The diagnostic did not observe a lost archive reply. It observed a separate failure: the real Export Document palette action sent a shell-owned command to the Raster program and received \`framework.document-transfer.shell-owned\`. The same run observed a lane-0 Import PNG page arrive through the surface-render bypass. A complete render-turn routing fix must deliver ordinary replies as well as typed pages and completion frames to their instance and request owner.

For renderer-only recompilation, the established managed owner is `SEMIO_OFFLOAD=never CARGO_INCREMENTAL=0 SEMIO_LANGUAGE=en repo run @semio-tech/framework-renderer-wgpu:wasm --exclude-dependencies`. It uses live source rather than guaranteeing a held Raster cut. The authoritative matched route is `repo capacity run --memory=1408 -- repo ./📜️script.ts dev playground raster wgpu prototype --source-cut`, which publishes its renderer before the guest stage. Neither build was started by this audit.
