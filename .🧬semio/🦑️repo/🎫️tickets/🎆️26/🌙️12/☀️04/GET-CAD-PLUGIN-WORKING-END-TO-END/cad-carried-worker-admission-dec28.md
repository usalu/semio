# Carried Cargo worker admission (2026-12-28)

## Change

The remote worker now skips the live replica-cut wait only when the already schema-validated request resolves to `cargo carried`, includes its required carried-source manifest, requests an empty cut, and has no overlay, pins, or closure. Worker readiness, capability and catalogue checks still run first. Every other request still passes through `awaitCheckoutRevisionV1`; the implementation-floor check remains after admission. The carried lane still verifies its manifest and all file digests before worker execution.

The schema registers `cargo carried` as a distinct authenticated Cargo operation with required `--source` at the client. The request schema requires a cut object but allows `{}`. Carried input is its own content-addressed, exact-byte source. Requiring a worker replica record for an empty cut rejected otherwise ready workers whose live replica had no cut record, despite this operation needing no live checkout files.

## Regression evidence

The neutral fixture `standalone-carried-admission.json` covers the one allowed empty-cut case, nonempty requester cut, overlay, live pins, closure, absent carried payload, and another operation. The Bun worker suite exercises an undefined worker `replica.cut()`: a valid empty-cut carried request proceeds to content-store admission, while a carried request with a nonempty cut and an ordinary request with an empty cut still refuse as replica-behind.

Commands/results:

- `repo tools exec --light bun -- test './🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/build.test.ts'` — 9 passed, 0 failed.
- Independent Python oracle over the JSON fixture — 7 cases passed.

## Source pins

- Worker: `48d8edfcb6b1e1e8565ce27a0de2213b39d205e6b573d9afe9fd4d7204a9c898`
- Worker regression: `3fffdad787a227bdbb07ff0e032e8af376dd9c911451c4eb1e6f9147fa88494b`
- Neutral fixture: `f3c54021564560047cb38a9e2496b6f0c81cce960749cb52df7b3075a4836212`

## Independent root verification

The unchanged checkout-wait function reproduced the old carried call on an absent worker cut in `20261228T091916588Z-91637-9exxgt`, returning `held:false, reason:behind` for zero required cursors. SQLite 3.50.4 independently checked all seven neutral fixture outcomes in `20261228T091900754Z-91009-ss3ndp`. The current worker code keeps normal live checkout validation for all other requests. The fix is verified in source and local tests. The matching fleet worker implementation has yet to be verified.

