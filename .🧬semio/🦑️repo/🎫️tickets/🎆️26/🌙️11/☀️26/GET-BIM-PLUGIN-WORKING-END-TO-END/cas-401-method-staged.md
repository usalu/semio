# CAS 401 method diagnostic

`cas-401-method.patch` is a ticket-only candidate for the real HTTP content client, with exact source and patch hashes in `cas-401-method-witness.json`. For 401 only it appends the fixed HTTP method `HEAD`, `GET` or `PUT` to the existing `Content store answered 401 for cas/<digest>` or `ac/<digest>` prefix. It discards the unauthenticated response body before creating the error, avoiding arbitrary server text, credential and endpoint leakage. Existing status, gRPC mapping, cancellation, transport, authentication, and local fallback are unchanged; non-401 response formatting remains unchanged. This identifies the failing operation, not the underlying identity/registry reason.

The language-neutral `cas-401-method-vectors.json` is checked against its closed schema by third-party Ajv. `cas-401-method.test.ts` invokes the actual content client with an injected fake fetch and uses SQLite to construct independent expected messages; it covers HEAD, GET, streamed GET and PUT on CAS, GET and PUT on action cache, plus unaffected 403 and 400. Fake response body and endpoint strings are checked absent from every 401 diagnostic. No external network request is made.

Baseline run `20261210T051443709Z-67569-13ebl3` produced the expected six 401 failures, while non-401 cases passed. After fixing the ticket harness's Bun onLoad filter, staged run `20261210T051508010Z-71025-i3swgs` passed all nine tests and 37 assertions. The first staged harness run failed before tests due to that onLoad filter, not product behavior. Recheck the exact current content-client preimage and run its owned integrated suite before production adoption; this staged diagnostic does not establish a remedy for the recorded 401.


## Adopted in the working source

Applied the guarded diagnostic patch to the matching repository preimage in `20261210T052225970Z-33147-i5cxni` and independently verified postimage SHA-256 `30e6bb3259ca429806ecd0d4a779a053e1cd5f559a49b8b1146e306fd44221f7`. The real-client diagnostic tests ran directly against the working source and passed all nine cases and 37 assertions in `20261210T052256069Z-37114-h29gn5`.

The two existing integrated suites passed 18 of 19 tests. The one failure was the completed-request deadline check in `20261210T052232472Z-33950-89hedq`: it expected no released child signals to be aborted, but observed all 256. The exact pre-diagnostic client reproduced this in-memory in `20261210T052328354Z-41749-zpaxfg`. The shared deadline release intentionally aborts its private signal after unlinking it from the parent, so the existing successful-request assertion needs to verify parent listener release independently of that intentional child abort.

The first registered Stdio replay had already pinned its tools and source. No process was restarted. A later source capture can see the diagnostic. This change names the denied CAS operation when encountered and does not change server authentication or establish the underlying 401 cause.


## Integrated tests verified

Applied the test-only lifetime correction in `20261210T052505332Z-51380-rz48cs` (current test SHA-256 `393ac8c5ebd5a99ab2a6d3690fffbb1a4eb67a5ee20dd5807a5b99055b40a579`). The existing test now verifies 256 parent abort listeners added and removed with matching callback identities, the private release reason before parent cancellation, and preserved private reasons afterward. Production deadline behavior remains the same. See [independent baseline and isolated test evidence](cas-deadline-test-regression.md).

Then ran the working-tree content-retry and refusal-reason suites with the independent schema/SQLite diagnostic vectors through the installed repo CLI and Bun. Live source run `20261210T052512975Z-52039-yxyti7` passed **28 tests, 820 assertions, zero failures**. No real fleet authorization request was needed for these regressions.
