# Managed Cargo publication receipts

## Contract the callers need
A receipt entry is either workspace content (`path` inside the workspace) or published Cargo content (`store: "rust"`, `path: published/<20 hex>/(prototype|release)` relative to the compiler backing root, always a directory). Rust entries are only read through a scoped `RustStoreReaderV1`; without one they fail closed as `unreadable`.

- Producer: `⚡️caching/📦️artifacts/🏗️native-build/🟦️.ts` records `rustPaths:[locator]` with `withAdmittedCargoStoreReceiptPathV1(view.storage, …, control, view.control)`.
- Verifiers: the Nx, Bazel and semio backends pass `native` to `withStoreReceiptsV1`, which builds `repositoryCargoStoreReceiptReaderV1`.
- Fleet content never uploads a Rust store by path ("Rust store requires issued compiler backing").

## State found
The audit section "Published Cargo receipt custody" is stale: helper, `.mjs` reader support, schema `store`, and `.ts` wiring already exist. The two store-receipt tests do not contradict each other: the earlier one refuses `published/owned/prototype`, which is an invalid locator (not 20 hex), and the later one accepts a valid locator. Its expected message changed from "not supported" to "scoped reader required", matching the producer.

## Changes
- `🟨️.d.mts`: added `RustStoreReaderV1` (imported by `🟦️.ts` but undeclared), `store?: "rust"` on entries, typed `rustReader` on record/verify/check.
- `🟨️.mjs`: canonical order is path then store; a workspace and a Rust entry with one path no longer encode by arrival order.
- Schema: removed an `allOf` clause fully subsumed by the `store: "rust"` clause and `const`.
- Tests: order assertion with fixture; `rustReader` stub matches the reader type (still asserts zero visits); new custody cases for the admitted helper (`custody.json`): shared lease held during visit, recheck before and after, replaced directory, lost backing, both failures, linked directory never lent.

## Verification
`repo tools exec --light bun -- test` on store-receipt `🟦️.ts`, `rust.test.ts`, `schema-keys.test.ts`, fleet-content `🟦️.ts` and published receipt `🟦️.test.ts`: 39 pass, 0 fail.

`repo test-file` on store-receipt `🟦️.ts` failed in routing: pinned bazel is not provisioned on this host (`repo tools setup all`). The other `repo test-file` runs were stopped while queued for capacity.

`tsc` over these files reports no error in store-receipt or the receipt helper; unrelated errors exist elsewhere, including `native-build/🟦️.ts` lines 131 and 133 (`artifacts.exact-held-artifact-lane-required` is not a declared diagnostic code).

## Not verified
- No Cargo build was run, so no real publication has produced and re-verified a Rust receipt.
- The custody test uses real filesystem ancestry but injected reservation and lease ports.
