# Result H123: typed take look fault reasons, faulted owners named

Stage: `/private/tmp/claude-501/-Users-ueli--claude-spares-spare-fuDDx3/098f233d-9be4-4a1a-b4a8-48924f807f61/scratchpad/H123/stage` (6 files, nothing applied, nothing live edited). Lands through lane H120. Cause and background: `audit-A9-unknown-faulted-owners.md`.

`P` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/📥️inference/📦️project-nodes/`

## Root cause
`recordTakeLookFailureV1` counted every adopt-lane look that threw something other than `BUILD_TAKE_MISS` as a fault without reason, and the counter folded a missing reason into `unknown`. The farm look queue (`graph.farm-job-failed`) is the likely thrower; the code cannot prove which one threw in read H108, which is exactly why every path is now typed and named.

## Change (schema first, no compat layer)
- `P/📥️take/🧬️schema/🔣️.json`
  - `LookupFaultCounts`: new reasons `farm-job`, `owner-deferred`, `store-changed`, `other` (bilingual description); `unknown` stays only for a reason the schema does not list.
  - New definitions `FaultedOwner` (owner, reason, code and message for `other`) and `FaultedOwners` (total, first).
  - `Policy`: `faultedOwnersMaximum` 20, `faultMessageCharacters` 120.
  - `Texts` en/de: `faultOwners` fragment, and `{faultOwners}` in the `adopt` line.
- `P/📥️take/🟨️.mjs`
  - `lookFaultReasonV1(error)`: `graph.farm-job-failed` -> `farm-job`; `BUILD_OWNER_DEFERRED` -> `owner-deferred`; `BUILD_STORE_CHANGED` or `storeChanged === true` -> `store-changed`; anything else -> `other`.
  - `recordTakeLookFailureV1(error, counters, cancelled, owner)`: every non-take-miss throw gets that reason plus owner, `error.code` (falls back to `error.name`, then `typeof`) and the one-line head of the message (120 chars). A `BUILD_TAKE_MISS` fault without a typed lookup reason is `other` with code `BUILD_TAKE_MISS`; typed fleet reasons are unchanged.
  - Counters: `outcome(outcome, reason, subject)`, `faulted()` returns `{total, first}` (distinct owners, first 20 in fault order), and the adoption line appends `; first 20 of N faulted owners: name (reason), name (other CODE: message), ...` (German: `die ersten 20 von N gestörten Projekten: ...`).
- `P/📥️take/🟨️.d.mts`: types for the above.
- `P/🟨️.mjs`: the adopt-lane catch passes `job.name`.
- Tests: `P/📥️take/🧪️tests/📊️adopt-counters/🟦️.ts` (written first, one test per reason class: farm-job, owner-deferred, store-changed by code and by flag, other keeps code and message head including string throws and a missing code, typed fleet fault names its owner, first-20 cap and distinct owners in en and de, unrecognized lookup reason stays `unknown`), and the source-text assertion in `🥇️before-infer/🟦️.ts`.

## Verification
`repo land check <stage>`: debug-lines passed, dangling-imports passed, tests passed (adopt-counters 11, take 9, before-infer 5, build-inference 5; 0 fail). The first run failed typecheck on one test line (optional `message`), fixed; the rerun result is in the final line below.

Rerun: `All gates passed for 6 file(s) in area(s) graph; nothing was applied` (debug-lines, dangling-imports, typecheck passed; tests passed, 0 fail). Verdict: READY TO LAND via H120 (graph area, slot-bound).

## Unverified
- Which exception really threw in H108 stays unconfirmed until the next whole read prints the named owners (the audit's medium confidence); no DEBUG line was added.
- No live whole read was run (a seal read is running).
