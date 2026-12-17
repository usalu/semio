# Request Scope Lifecycle Findings

The stdio reader is spawned by `StdioLines::new` before a server is supplied to `serve`. `answer_handshake_while_building` uses a temporary server and later replays handshake requests to the real server. The stable owner must therefore originate with the line channel and be attached to the real server before it dispatches queued calls; the reader and dispatcher must share it. The HTTP server can retain its own single owner, since the current bearer admission has no per-client identity.

A compound owner and ID alone is insufficient. The reader must admit a `tools/call` before accepting a subsequent cancellation for it, so cancellation before job binding works without retaining unknown or already-completed IDs. Cancellation after completion must be ignored, and teardown must remove admission and job bindings. Queued requests require explicit generation or duplicate-ID handling to prevent reuse associating a stale cancel with a later request. Batch parsing and handshake-deferred lines must follow the same admission policy.

Existing notify quick tests `notifications_cancelled_requests_cancel_of_every_job_minted_under_that_request`, `notifications_cancelled_reaches_a_job_minted_without_a_progress_token`, and `the_stdio_reader_consumes_notifications_cancelled_out_of_band` currently expect cancellation after the request scope has dropped. `a_cancel_that_overtakes_its_request_cancels_the_job_the_moment_it_is_minted` cancels before any admission. These tests encode the stale-cancellation behavior and must be revised to keep a request admitted until completion.

HTTP remains separately unresolved: POST dispatch holds a shared server mutex during calls, so another POST cannot interrupt that call through dispatch. Credential holders have no distinct logical owner under current admission. A safe HTTP cancellation design requires explicit client/session identity and concurrent routing, outside this scoped change.

## Stdio Implementation

`RequestAdmissions` now owns admitted generations, cancellation, and job associations. The stdio reader attaches leases to each queued line or batch element, including lines deferred by the handshake or elicitation. The worker enters the lease for dispatch. Duplicate outstanding IDs are rejected; a cancellation without an admitted generation is ignored. Finishing a request retires its progress and ownership, and terminal jobs leave the admitted job set. Closing the transport withdraws its admissions, closes bound progress gates and cancels their jobs. EOF alone leaves queued lines available for dispatch.

The language-neutral admission fixture is checked independently by `admission-oracle.py`; the Rust corpus and stdio integration tests require a Rust test run. Source parsing passed without a Cargo build. HTTP continues to use the previous shared-server cancellation path and retains the limitations above.

The three admission-only tests now live in `semio-os-mcp-wire`. A native rustc run linked the current crate and its tests against the exact cached dependency snapshot `196a0354dc12cd94`. All three passed, covering the shared corpus, distinct-owner reuse of equal IDs, and shutdown of active progress and jobs. The read-thread handoff integration tests in the full transport still await its build.

## Isolated Wire Tests

The three admission regressions are mounted by the `semio-os-mcp-wire` crate from `📣️notify/🧪️tests/🎟️admission/🦀️.rs`, using the same neutral JSON fixture. They no longer require the root gateway quick-test suite. Rust parser checks passed for the wire root and relocated test module, and the Python admission oracle passed. The existing cached-native metadata harness type-checked the wire library against snapshot `196a0354dc12cd94` without Cargo; a separate metadata-only `rustc --test` invocation using the same snapshot also type-checked the `cfg(test)` module. Rust test execution remains pending.

## HTTP Endpoint Admission

Each `HttpState` owns one request-admission registry shared by its handles. After origin, bearer and protocol checks, both the retained HTTP dispatch and the Axum differential handler route cancellation notifications directly to that owner, before the server mutex. An authenticated `tools/call` with an ID holds its admitted lease through dispatch; duplicates receive an invalid-request response and unknown or finished cancellation IDs do not reach the process-wide fallback. A request-shaped cancellation is left to the server's typed rejection.

The retained dispatch tests use the shared admission fixture and cover separate endpoint owners with equal IDs, bearer and protocol rejection, cancellation before the server lock, stale cancellation and dispatch-time job binding. These Rust tests have not run. The independent Python fixture oracle passes; the changed source files passed Rust parser-only checks. No Cargo build was started.

HTTP admission is one endpoint-wide bearer capability, not a distinct authenticated identity for each holder. The retained reactor still performs synchronous dispatch while holding its transport turn; it cannot receive a second HTTP cancellation during an in-flight call without a separate scheduling change.

## JSON-RPC Version Validation

The server rejects ID-bearing requests with `jsonrpc` other than `2.0` as invalid requests, and ignores such notifications. Stdio validates before admitting IDs or intercepting cancellations and gives the version error precedence over duplicate-ID handling. Both HTTP handlers validate after origin and bearer admission but before protocol-header checks or endpoint request admission. The older direct interception helper also requires version `2.0` and a notification without an ID.

The language-neutral envelope fixture is checked independently by `envelope-oracle.py`. Added stdio and owned-HTTP regressions cover invalid cancellation, ID admission and the typed error. Parser-only checks passed for all touched Rust files and cached-native metadata type-checking passed for the wire library; the Rust transport tests remain unexecuted.
