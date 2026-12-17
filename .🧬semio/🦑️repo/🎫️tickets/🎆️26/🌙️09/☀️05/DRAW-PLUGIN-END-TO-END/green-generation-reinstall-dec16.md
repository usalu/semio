# Green generation exports and reinstall (2026-12-16)

## Cause
`green-generation/🟦️.ts` is the pre-signing version (identical to HEAD, never had the exports). The importers, tests and ticket scripts were written against the signed-receipt design that is not in git or on disk, so the module lacked far more than three names: `greenPayloadArtifactsV1`, `greenPayloadIdentityV1`, `greenReceiptVerifiedV1`, `greenVerifiedV1`, `greenReceiptTextV1`, `greenSignV1`, `GreenReceiptBodyV1`, the receipt `dispatcher` and `signature` fields, `verified` in `greenSelectV1`, and the new `greenReceiptOfBuildV1` input shape.

## Implemented (library `green-generation/🟦️.ts` and `🧬️schema/🔣️.json`)
- Schema: optional `dispatcher` (name/sha256/bytes), optional `signature` ({origin,value}), policy `signatureRole` (`cache-write`) and `signatureLabel`, reasons `badSignature` and `unsigned`.
- `greenReceiptTextV1(body)`: canonical JSON, sorted keys, signature excluded.
- `greenSignV1(root, body)`: fleet document signature (`signFleetDocumentV1`) -> receipt with signature.
- `greenVerifiedV1(verify, receipts)`: each receipt checked over its exact text; the signing origin must equal `publisher`. Returns a set minted by this module only.
- `greenReceiptVerifiedV1(receipt, verified)`: true only when `verified` was minted by `greenVerifiedV1` and holds the sha256 of the canonical full receipt (all fields plus signature). A substituted release/dispatcher/publisher or a plain `new Set(verified)` copy yields false.
- `greenPayloadIdentityV1` = binary sha256 (what the installation, store and selection key by); `greenPayloadArtifactsV1` = binary, release, optional dispatcher.
- `greenSelectV1`: optional `verified` (stage `badSignature`) and `installedRelease` (accepted, not used for ranking); `greenPublishV1` refuses unsigned receipts; `greenPayloadPresentV1` keys the record by all payload artifacts; `greenReceiptOfBuildV1` returns a body, binds a dispatcher to manifest entry 3.

## Tests
Green-generation tests (signed, tests, contracts): 10 pass. Green client tests: 12 pass, 1 fail; release tests do not load.

## Not done: separate half-finished refactor (dispatcher releases)
- Release test `📦️release/🧪️tests/🟦️.ts` imports `observeFrozenRepoExecutablesV1`, which `📦️release/🟦️.ts` does not export. This is test-only, not an install blocker.
- Green test "a Green release restores every attested member..." fails because the release schema `📦️release/🔣️.json` and `verifyNativeReleaseReceiptV1` (`📥️installation/✅️verification/🟨️.mjs`) know no `dispatcher` field, so a dispatcher release receipt is refused ("the payload differs from the release receipt").
