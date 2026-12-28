# g1-m03 promotion error audit (2026-12-28)

## Current evidence

A fresh read-only `repo fleet why-not-ready g1-m03` says promotion has failed six times since 07:55:25Z. The retained last line is `undefined is not an object (evaluating 'text.replace')`. A separate worker-status read at 08:06:29Z reports a newer underlying frozen preflight fault, `Held Cargo check failed with exit 101`, while the serving summary still carries the earlier `text.replace` line. The worker is ready but `serves=false` until promotion. This distinction means the display line may be a stale or secondary failure while the current check also has a Cargo error; neither query provides a JS stack.

## Closest source callsite

The direct matching source is `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/🚦️trampoline/🟦️.ts:36`:

`promotionFailureReasonV1` maps `[input.rows, input.cause ?? "", input.status]` and calls `text.replace(...)` without runtime validation. Its declared contract requires `rows:string`, `cause:string|undefined`, `status:string`. In its current caller at line 231, rows are always built with `.join("; ")`, cause is null-coalesced, and `failedStatus` starts as `"error"`; the only assignment that can violate the string premise is line 223, which copies `row.value.status` from a non-success typed promotion outcome. A malformed/older runtime result with missing status is therefore a concrete reproducer for this TypeError, but no captured stack or raw result proves that happened on g1-m03.

The other nearby `text.replace` call is `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏛️sealed/✅️verification/🏃️promote/🟦️.ts:113` (`oneLine(text)`). Its current caller at line 119 passes `sealedErrorTextV1(...)`, which is defined to return a joined string, so current typed source offers no obvious undefined precondition there.

The existing `🧪️tests/🧾️failure-reason/🟦️.ts` exercises valid string status values and does not cover an absent runtime status. That is a small neutral witness to add if a later source fix is authorized: pass an intentionally missing status at the runtime boundary, assert a nonthrowing bounded fallback; separately assert every valid promotion result still reports its status/cause. No source or tests were changed in this audit.

## Assessment

There is no verified schema/runtime mismatch. Current typed inputs cannot produce the reported throw; the narrow source-level missing case is a non-string `status` reaching `promotionFailureReasonV1`, plausibly through an older or malformed promotion result. The latest status also has a concrete independent Cargo-check exit 101, so the original text alone is not enough to assign the promotion failure to that missing case. Distinguish the raw promotion outcome and stack before editing the formatter.
