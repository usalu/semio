# operation-fault-settle fix (2026-12-14)

## Root cause
Both failure groups were stale expectations in the test, not source or fixture defects.

1. Fault detail format. The authored contract is `faultRefusalDetailV1(code, message)` in
   `🏛️ShellHost/🎯️input-ledger/🟦️.ts`: `code: message`, or the bare code when the message is empty or equal to the code.
   It has its own fixture-driven test (`🧾️fault-refusal-detail`) and the sibling `🧪️signed-guest-refusal.test.ts` and the
   fixture's `signedGuest.detail` already use `code: message`. `program-dispatch` applies it to declared app faults
   (lines ~76, 85, 94, 237, 240) and to the direct browser actor path. `🟦️.ts` still expected the bare code
   `sample.frame.invalid` for 14 declared/direct-guest cases. `settledFaultNoticeV1` (route-and-chrome ~776)
   only builds the notice (`notice.code`, text); it does not define the ledger detail.
2. `awaitOperationSettle` signature. Source now calls `awaitOperationSettle(plugin, instanceId, operation)`
   (program-dispatch line 194, `core.awaitOperationSettle(handle, ...)` elsewhere). The harness mock still took
   `(instance, id)`, so no settler was ever registered and 10 settlement tests threw "settlers.get is not a function".

The JSON fixture re-indent and new `lateCancel` key were not involved.

## Changes
- `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧪️tests/🏁️operation-fault-settle/🟦️.ts`:
  two `detail` expectations now `"sample.frame.invalid: invalid frame"`; harness `awaitOperationSettle` takes `_plugin` first.

## Result
`repo test-file` on `🟦️.ts` (25 pass), `🧪️late-cancel-published.test.ts` (7 pass), `🧪️signed-guest-refusal.test.ts` (1 pass): all green.
