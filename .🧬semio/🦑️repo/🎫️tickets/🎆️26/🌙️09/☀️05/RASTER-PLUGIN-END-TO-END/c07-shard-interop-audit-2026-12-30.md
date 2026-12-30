# c07 shard boundary audit

Live `🎭️actor/📮️shard-client/📨️messages/🟦️.ts` adds a required TypeScript `recovery: normal | deferred` property to the host-to-worker activation object. Live `🪪️exact-activation/🟦️.ts` defaults it to normal and sends it. The live generated worker's `📨️message-handler/🟦️.ts` treats any absent or non-deferred value as normal; the c07 worker reads named properties and does not reject the added object property. This is a JavaScript host/worker envelope, not evidence that the Rust guest protocol changed or that a mixed build is qualified.

The live core-module cache adds a recovery-mode key and cancellation controller. Its changed `🧊️core-modules/🧬️schema/🔣️.json` describes test cases, not a mandatory guest wire. The bundled plugin-source now uses an optional release cache stamp, falling back to the boot timestamp. The c07 and live Raster authored descriptor JSON were byte-identical in the direct comparison at this read. Exact worker, frontend, guest and descriptor receipts still need to be bound by the official build; source compatibility is not a packed browser pass.

No browser, build or source mutation was performed in this audit.

## Live promotion diagnostic follow-up

The exact retained compiler diagnostic was not located. The current live source independently confirms the reported location is broken: `shard-worker-source/🔌️actor-loading-and-replies/🟦️.ts:6` imports `isPackedDeferredLoadCommand` and interpolates its `toString()` at line 139, while `📦️distribution/🗜️packed/📨️protocol/🟦️.ts` currently exports the event predicate but no command predicate. The minimal owner correction is to implement and export the command predicate, ensuring it is self-contained when stringified and validating the declared command shape; add valid and malformed vectors plus worker integration coverage. Removing the import would not implement the command receiver. This is a source finding, not a quoted compiler result; no full typecheck was run.


The current source core-module, concurrent activation, actor succession and worker-loss suites passed 26 tests and 101 assertions (20261230T042821581Z-76194-e9k5k1). These exercise the live TypeScript host lifecycle and cancellation. The worker fixtures do not load the packed c07 guest or demonstrate mixed-cut browser behavior.


## Deferred-load command repair

The shard source and the actual deferred loader both imported the already-declared command predicate, which was absent from its protocol module. The focused run reproduced the missing ES module export (20261230T044019247Z-10131-h1r0xc). The predicate now validates the existing closed command schema in the protocol owner and stays self-contained when the worker generator embeds it. It checks all four own properties, operation identifier length by Unicode code point, safe nonnegative attempt and the exact retry or cancel action.

The neutral event and command vectors match Ajv. The generated-function test uses a real BroadcastChannel with an injected loader: a stale cancel cannot stop a valid retry, and a malformed retry cannot prevent cancellation of the current attempt. It checks exact attempts, ordered revisions and terminal stages. Source generation, trap, core URL and mounted notice checks also passed in the full 37-test run (20261230T044209351Z-15595-9gua0v). The notice test follows the live control, where a pending Retry becomes Dismiss, preserves Cancel, and returns focus on dismissal. The site still requires the actual packed-browser gate. A scoped repository typecheck is queued in 20261230T044201906Z-15320-jakakr.

The complete 81,268-byte generated worker also parsed as a JavaScript ES module with the TypeScript parser (20261230T044248891Z-17686-sneayl). This verifies generated syntax without running the deployed worker.


### 04:56 UTC cancellation follow-up

Two generated-function/BroadcastChannel laws reproduced that an already-cancelled owner could start a transfer and that an in-flight transfer returning successfully after cancellation could announce ready (20261230T045557704Z-54326-cai4qx). The deferred owner now checks its typed cancellation before calling the transfer and before publishing completion. A pre-aborted attempt reports only cancelled, and a late success is discarded. The concurrent previous-attempt cancel race handling is preserved. The command fixture clarifies that the out-of-sequence cancel in the retry case refers to a future attempt.

All 57 packed loader, protocol and notice tests passed (20261230T045625929Z-55559-g4rq9u), including generated worker retry, checked part reuse after interrupted streams, and the two new cancellation cases. The shipped Raster guest and Pages browser verification remain separate.


### 05:05 UTC static route adapter

The exact static-site adapter and deferred coordinator retry the same verified small Wasm program while a separate operation on another URL cancels. The independent WebAssembly engine validates and executes the recovered byte stream, and Ajv independently validates the neutral fixture. The combined pack, notice, protocol and new static route suite passed 58/58 (20261230T050516452Z-79845-s12p8k). The real adapter received an injected owned byte route. At 05:03 the live TypeScript scan still found only the shard consumer of `__semioCore` in the relevant trees (20261230T050348151Z-75676-ut56xq). The installed Pages route producer and packed Raster browser behavior still need separate evidence. After the concurrent static adapter source appeared, the full generated shard module also passed parsing at 85,647 bytes (20261230T050204394Z-70621-ru5mu6).


### 05:13 UTC actual static route installation

The first installer integration reproduced that the installed static router had no deferred core route (20261230T051108479Z-96184-6i7wn8). The router now exposes only same-origin, manifest-owned on-demand core files to the existing deferred worker. It shares the verified-part stream, scopes the retry lifecycle and progress to that transfer, and leaves regular fetch callers on their existing interface. Missing and interrupted parts carry retryable reasons, and damaged or malformed content is terminal. Plain Wasm and the packer's gzip-encoded, opaque core form use the right compiler path even without a memory grant.

The actual installer recovered both forms after an injected HTTP 503. Each test required the same attested part address twice, matched actual output to an independent Wasm execution, and prevented a ready notice before decode and compile finished. Cross-origin and unrelated paths are refused. The separate cancellation sibling also passed (20261230T051328260Z-3024-kr9w3a). The full packed loader, protocol and notice run passed 60/60 (20261230T051342342Z-3691-lry2yv). Existing static packing, verified parts, cache, installation and publication tests passed 67/67 (20261230T051304574Z-1829-uee1so). Transport was simulated locally. The packed Raster guest and real Chrome release still need verification.

Strict TypeScript passed for the implementation, generated-worker source owner and both fixture-based test files in a scoped compiler run (20261230T051935604Z-21732-f8z0ji). The previously queued duplicate narrow check was released before admission.
