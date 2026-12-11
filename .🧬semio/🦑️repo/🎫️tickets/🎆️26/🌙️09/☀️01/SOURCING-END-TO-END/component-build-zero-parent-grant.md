# Component build with a 0 MB parent grant

## Evidence (`🗑️generated/cutq-1.log`, run `wfippc6`)

- Third component build of the launch (the first two ended in the known `Current directory roster changed` retry). The earlier builds of the same launch grew the same root command grant fine (`growth request ... 2883 MB`, `reservation activated at 768 MB`, `admitted cargo-growth`), and `cutp` passed three such builds.
- Third build: `growth request component-build: 6197 MB`, then `cannot acquire authenticated parent rebuild capacity`, then `parent grant carries 0 MB ... runs alone`, then the crash in `ParentComponentMemoryV1.reserve` (`remainingMegabytes` = 0 - 2613 baseline < 0 = amount 0).

## Chain, verified in code

1. `parentCompilerMemoryAllowanceBytesV1` (admission) answers `0` for a claimed grant it cannot read: no plan in the environment, a plan of another grant, or a grant row that is not current, lent or quiet.
2. `createGrantGrowthPortV1.acquire` (library `host-capacity`) authenticates through `requestHostRebuildCapacityV1`, which returns `undefined` without a word for exactly the same facts (grant variable, plan id equal to the grant id, current scoped grant row). Both symptoms (allowance 0 and the refusal) therefore have one common cause: one of those facts failed in that attempt. A row that is only unscoped is skipped by the caller (`unscoped`), so the row was either not current or the environment lacked a plan of the grant.
3. The refused ask has reason `authentication`, which is not `timeout`, so `waitedOut` is false. In `attempt` (`🧵️job-slots`) the branch `if(!(carriesNothing&&waitedOut))state.alone=true` therefore set `alone` although `carriesNothing`; the alone path books `amount=max(0,min(required,remaining))=0` and `reserve(0)` compares `0>remaining` (negative) and throws.
4. Design contradiction: `carriesNothing` is documented as "no pass can run alone with the rest of the grant, keep waiting for a wider one", and the alone message promises it runs "under the warden so the build cannot stand still". The code did neither.

## Root cause of the 0 MB grant (what could and could not be established)

The live state of the failed attempt is gone (the process ended and its grant row with it), and the same launch recipe (`cutr`, observed live while writing this) grows the same root grant correctly (`rebuildBookedAtMs` set by the first component build, allowance 768 MB, no `lentSinceMs`, no `quiet`). A probe of `parentCompilerMemoryAllowanceBytesV1` against that live row with a consistent plan answers 768 MB. Ruled out by reading the code: heartbeat staleness (`policy.wait.staleMilliseconds` is 6 h), boot mismatch (`boot.json` carries the boot of the live rows), lending (`retainsHostReservationV1` grants never lend), the `settled` upgrade cache (answers `upgraded` per process, harmless), env stripping by `playgroundChildEnvironmentV1` (it spreads the whole environment). What remains is a per-attempt loss of one of the facts of item 2 in the retried child (plan variable absent or of another grant, or the row not current for a moment of that attempt). The tests deliberately keep both refusals (`forged` and `missing` plan answer `authentication`), so the authentication is not weakened.

Because the cause is attempt-local and could not be reproduced, the fix makes it observable and makes the failure honest instead of guessing a propagation rewrite:

- `explainHostRebuildRefusalV1` (gate) names the failed fact in English and German: no grant variable, plan unreadable, grant arrived without its plan, plan of another grant, grant not live (row gone, holder died, other boot, stale), grant books no rebuild. `acquire` appends it to the `cannot acquire authenticated parent rebuild capacity` line. The next occurrence names the cause in the log.
- A relaunch that hits the same state now stops at the first refusal with the clear bilingual `ParentComponentMemoryRequiredErrorV1` plus that reason, instead of a stack trace after a misleading "runs alone" line.

## Fix B: the alone path (`🧵️job-slots/🟦️.ts`)

A pass runs alone only when the grant carries something beside the controller. When the grant carries nothing:

- the growth ask timed out in the queue (`waitedOut`): keep waiting (a wider grant may still come), as before;
- the growth ask was refused for any other reason (authentication, no answer): refuse at once with `ParentComponentMemoryRequiredErrorV1` (`required`, `allowance`) instead of setting `state.alone`;
- the grant cannot grow at all (no growth port, exact grant without `acquire`, or beyond the ceiling): refuse at once.

`reserve` stays strict (the warden stays the safety net): an alone pass with a positive remainder books `min(required, remaining)`, which never exceeds the remainder.

## Tests

- New `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/🧵️job-slots/🧪️tests/🚫️zero-grant/` (`🔣️.json` vectors plus `🟦️.ts`): refused authentication, timeout then granted, a grant that cannot grow, and an alone start of a grant that carries 512 MB. The vectors are language-agnostic; the expected asks, routes and alone events are the decision table of this note. There is no third-party library that models this admission, so the cross-check is the table itself.
- `🧪️tests/📈️unit-growth` (library `host-capacity`): the forged-plan and missing-plan refusals now also assert the bilingual reason text.
