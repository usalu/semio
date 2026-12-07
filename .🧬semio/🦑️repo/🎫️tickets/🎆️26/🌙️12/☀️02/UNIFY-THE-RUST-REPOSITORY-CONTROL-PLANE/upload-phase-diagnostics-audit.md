# Upload Phase Diagnostics

The public remote-operation client wraps `shipOffloadActionV1` in the existing bounded upload phase and reports a generic timeout at `🛰️remote-operation/🔌️client/🟦️.ts:135`. Shipping in `📜️action/🟦️.ts` prepares the serialized input, calls `content.missing`, then sends missing blobs; no durable stage is currently recorded. The timeout cannot identify which step was active or whether the server received a CAS request.

The smallest change is an optional synchronous callback with a closed set of stages on `shipOffloadActionV1`, called on entering preparation, missing lookup, and upload. The public operation retains the last entered stage and passes it through the existing `onDeclined` detail on timeout; its CLI renderer currently suppresses details for that category. Expose a short localized stage progress line, keeping the fault JSON, timeout budget, retry semantics, cancellation and lease cleanup unchanged. Aggregate counts and byte totals may be recorded only when already available; never claim an attempted operation succeeded or expose input paths or digests.

Existing bilingual fake-timer coverage in `🛰️remote-operation/🧪️tests/🟦️.ts:525` asserts one upload, zero worker executions and the exact timeout fault and progress. Extend it with real shipping and fake content blocked separately at missing lookup and write, checking the reported last entered phase, unchanged fault and no execute. Existing `🛰️remote-operation/🧪️tests/lease-custody.test.ts` covers aborted upload custody, and `🔌️client/🧪️tests/digest.test.ts` covers bounded cancellation and late discard.

# Implementation Verification

The schema-declared prepare, missing and write stages now flow from action shipping to the timeout diagnostic. English and German neutral vectors cover real shipping blocked at missing lookup and write; the preexisting generic timeout remains valid. AJV independently validates the closed stage schema. Targeted source tests passed 13 cases including cancellation and lease custody; the four new cases failed before implementation. Receipts: `.cache/f/runs/20261206T063159287Z-50890-roxo0k` and `.cache/f/runs/20261206T063248397Z-52212-nwejng`.
