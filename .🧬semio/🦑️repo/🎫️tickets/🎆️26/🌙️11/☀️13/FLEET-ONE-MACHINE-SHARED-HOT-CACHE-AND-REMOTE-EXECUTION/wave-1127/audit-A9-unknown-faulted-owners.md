# Audit A9: the 53 "unknown" faulted owners of wave 1 (read H108)

Scope: read-only audit of `graph.log` (pid 41584, H108), the adoption counters in the repo product, and the fleet store. No build, no graph read, no repo edit.

Log: `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H108/graph.log` (19217 lines, last write 03:43).

## Summary

1. The log does not name the faulted owners. It has no per-owner fault line. The only counts are in the adoption summary (`[owners] adoption: ...`), which ends at line 18953 with `53 faulted (unknown 53)`. The first fault appears at line 18034 (24 faulted). The only owners the log names are the 6 stale owners (8 `[graph-stale]` events, listed below).
2. The `unknown` bucket is a fallback. In the adopt lane it is reached when the take look throws anything other than `BUILD_TAKE_MISS`, and the adoption counter then records a `fault` with no reason (`take/🟨️.mjs:455`). The typed fleet-lookup reasons never appear, so the typed path (`take/🟨️.mjs:457`) never fired.
3. The most probable thrower is the farm look queue: a child reports a per-owner failure, the parent refuses the owner with `graph.farm-job-failed`, and that error reaches the adopt-lane catch. Confidence is medium. The log has no error text (zero hits for `farm`, `BUILD_`, `could not`), so this must be confirmed with a DEBUG line.
4. The faults do not block the seal, as far as the code and progress show. A faulted look is treated as a miss and the owner is inferred here (64 inferred here; `owners 320 of 320 done` at 03:42). The read has since moved to `build:modules` and fragments. The seal was not yet reached at the last log write, so this is inferred from code and progress, not observed.
5. The fleet store holds no fault records for these owners. Adoption counters live in memory only. The fix is to type the reasons (`farm-job`, `owner-deferred`, `store-changed`, `other`) and to name the first owners that fault.

## 1. Which owners faulted

- Faulted count over time (adoption lines): 0 faults up to line 17785; 24 at line 18034; 33 at 18169; 38 at 18316; 42 at 18438; 44 at 18518; 45 at 18583; 47 at 18679; 52 at 18801; 53 at 18953 (final).
- Adopt-lane looks over the same window: 60 at line 17785, 90 at 18034, 118 at 18953. The pass lane stays at 245 looks from line 17785 on. So every fault comes from the adopt lane. The adopt lane does not retry, so the 53 faults are probably 53 distinct owners. This is an inference, not a logged fact.
- Log search for `fault`, `adopt` and `[graph-stale]` finds no per-owner fault line. Search for `BUILD_`, `farm`, `could not`, `AbortError`, `TimeoutError`, `lookupFault`, `graph-owner-retry` finds nothing either.
- Fleet store `/Users/Shared/semio-store/v1/origins/`: no file or record with `fault` in its name, and no JSON with `"fault"`. The `service-failure-*.txt` files are unrelated (`BUILD_SOURCE_UNPARSEABLE` in g1-m03 at 01:46 and 01:54; older `BUILD_SOURCE_CONFLICT` in g1-m11). `g1-server/refused.json` lists four server-code digests, not owners.
- Owner list: not derivable from the log or store. The first 20 cannot be given. Count: 53.

Stale owners (named, these are not faults; the adoption line counts 3 looks stale, closure 3, global 5, from 8 events):

| Owner | Kind | Reason in log |
|---|---|---|
| @semio-tech/block-plugin | global | closure-entry-stale (line 17603) |
| @semio-tech/os-plugin-native-transpile-rs | global | closure-entry-stale (lines 17669, 17726) |
| @leutwiler/realparts-of-powers-z-n | global | closure-entry-absent (lines 17720, 17773) |
| @semio-tech/assets | closure | closure-entry-absent (line 17729) |
| semio-hub-norm-eurocode-materials-component | closure | closure-entry-absent (line 17807) |
| semio-hub-norm-eurocode-component | closure | closure-entry-absent (line 17810) |

## 2. Where "unknown" comes from (code)

Repo product root: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/` (`P`).

- `P/📥️take/🟨️.mjs:415-431` `createAdoptCountersV1`. Line 429: `addFault(typeof reason === "string" && Object.hasOwn(lookupFaults, reason) ? reason : "unknown")`. Any missing or unrecognized reason becomes `unknown`.
- `P/📥️take/🟨️.mjs:453-458` `recordTakeLookFailureV1`. Line 455: `if (error?.code !== "BUILD_TAKE_MISS") { counters.outcome("fault"); return "miss"; }`. This is the main source: any non-take-miss exception is a fault with no reason, so it is counted as `unknown`. Line 457: `error.lookupFault !== undefined ? "fault" : result` with `lookupFault` undefined gives `unknown` too; this path is unlikely (see below).
- `P/🟨️.mjs:822-823`. The adopt-lane look. The catch passes the raised error to `recordTakeLookFailureV1`. Line 756 (`lookQueue.ask(name, withdraw)` inside `inferProject`) is the farm path the take look goes through.
- `P/🟨️.mjs:555-558` `farmJobRefusedV1` builds an error with `code: "graph.farm-job-failed"`. It is raised from the look-queue refusal (`P/🔭️look-queue/🟨️.mjs:63` and `:67`, calling `refuse(name, reason)`) and from `P/🟨️.mjs:449` (`askOwnerRefsV1` path). The adoption counter has no branch for this code, so it becomes `unknown`.
- Child side: `P/🟨️.mjs` `lookOwnersV1` (about lines 395-404) catches each owner's error and returns `{ name, failed: message }`. The parent then refuses the owner on that `failed` string.
- Store and fetch side, checked and not the source: `🪪️graph-state/🛰️exchange/🟦️.ts:146-196` (`fetchGraphEntryV1`) and `🪪️graph-state/🛰️exchange/📡️client/🟦️.ts:116-135` (`getBlob`) always call `onFault` with a typed reason. `🪪️graph-state/📦️project-records/🟦️.ts:347-349` wires `look.fault` in the gate. So a typed reason is always set on the fleet-lookup path.
- Test that enshrines the fallback: `P/📥️take/🧪️tests/📊️adopt-counters/🟦️.ts:44-52` ("unexpected and unrecognized failures use the bounded unknown counter").

Why the probable cause is the thrown exception: the adoption line shows `faultKinds: unknown` only. The typed keys (`unavailable`, `transport`, `denied`, `record`, `blob-missing`, `blob-integrity`, `payload`) all stay at zero. If a fleet lookup had faulted, one of them would be non-zero. So the 53 faults did not reach the typed path.

Confidence: medium. The mechanism is certain from the code. Which exception is thrown is inferred. The farm-job refusal is the best fit because the read ran under memory pressure (`waits of looks at the memory gate (2734 s)`, heap 2.6-2.8 GB against a 2341 MB grant), which is when farm children are most likely to fail or be shrunk.

## 3. Does it block the seal, and which reason should it carry

- Blocking: no, as far as the code goes. `recordTakeLookFailureV1` returns `"miss"` or `"fault"`. The adopt loop treats anything other than `present` or `fetched` as missed (`P/🟨️.mjs` around line 405-408), and the owner is then inferred here. The owner loop reached 320 of 320 owners with 64 inferred here, and the phases continued.
- Seal: not reached in the log by 03:43. So the claim "not blocking" is supported by the owner count and by the phase progress, not by an observed seal.
- Typed reason they should carry:
  - `farm-job` for `graph.farm-job-failed` (the probable case),
  - `owner-deferred` for `BUILD_OWNER_DEFERRED`,
  - `store-changed` for `BUILD_STORE_CHANGED`,
  - `other` (named by error code) for any remaining exception, with `unknown` reserved for a reason that is not in the schema.
- The store has no record to inspect, so it cannot confirm or refute any of this.

## Fix proposal

1. Schema, `P/📥️take/🧬️schema/🔣️.json:15-30` (`LookupFaultCounts`): add `farm-job`, `owner-deferred`, `store-changed` and `other` to `properties` and `required`. Keep `unknown` only as the fallback for an unrecognized key.
2. Classifier, `P/📥️take/🟨️.mjs:453-458`: replace line 455 with `counters.outcome("fault", faultReasonOfErrorV1(error))`, where `faultReasonOfErrorV1` maps `error.code` to the keys above (`graph.farm-job-failed` to `farm-job`, `BUILD_OWNER_DEFERRED` to `owner-deferred`, `BUILD_STORE_CHANGED` to `store-changed`, anything else to `other`). Line 457 should use the same mapping when `lookupFault` is undefined, so no fault reaches `unknown` through that branch.
3. Carry the child's reason: `P/🟨️.mjs:555-558` (`farmJobRefusedV1`) should set a typed `reason` field from the child's `failed` text (or a child-side code), so the parent can map it without parsing a message.
4. Name the faulted owners: add a bounded list (first 20 owners with their reason) to `createAdoptCountersV1` and to the adoption line, or emit one `[owners] fault <owner> <reason>` line per fault, capped at 20. A count alone cannot be acted on.
5. Tests: update `P/📥️take/🧪️tests/📊️adopt-counters/🟦️.ts:44-52` to assert the new keys, and add a case where `graph.farm-job-failed` maps to `farm-job`. Keep the existing `unknown` case for an unrecognized token.
6. Confirm the cause before trusting the fix: in the next read, add a `[DEBUG] ` line in the adopt-lane catch (`P/🟨️.mjs:823`) that prints `error.code` and the first 200 characters of `error.message`, then remove it with the ticket.

No store, repo or build state was changed by this audit.
