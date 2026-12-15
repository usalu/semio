# Root grant gating (2026-12-14)

## Cause
1. `dev playground` is a resident row, so its root asks for its grant in the background ("answers first"). The root nevertheless ran the heavy phases (source admission, plugin registry catalog refresh, source cut) inside its own process before the grant arrived. It reached 3403 MB against a grant of 3978 MB that was still queued.
2. The learned root reservation (3978 MB) was above what this host can ever give out (about 2530 MB, other programs hold the rest). The request was fixed-size with no minimum, so it queued for ever (launch 17: waiting 394 s) and the root ran unbooked for its whole life.
3. The warden exempted any pid with a queued request from `unadmitted` without a size bound, so a "waiting" root was either unjudged while it ran heavy work, or judged unbooked when the queue read missed it. The two rules contradicted each other.

## Design
- Elastic root request (first fix, `🌡️host-capacity/🟦️.ts` `reserveRootCommandCapacityV1`): a root booking more than the flat command grant sets `minimumMegabytes` to the flat grant. The gate then admits it shrunk with the free memory (verdict `shrunk`, existing bilingual line) and refuses only a minimum that can never fit.
- Heavy phase gating (schema first): row field `heavyPhases` in `🛰️resident-servers/🔣️.json` (`source-admission`, `catalog-refresh`, `source-cut`) for `dev playground`. Pure `rootCommandHeavyPhasesV1`, `rootPhaseVerdictV1` (run / wait / refuse); runtime `awaitRootPhaseGrantV1` publishes progress and awaits `withScriptInvocationCapacityReadyV1` (cancellation by the invocation signal, rejection of the gate propagates). Call sites: `🛠️dev/🟦️.ts` (before source admission), `🎮️playground/🟦️.ts` `ensurePlaygroundCatalogV1` (before `GenerateScript`), `🎮️playground/📸️prepared/🟦️.ts` `withPreparedPlaygroundCutChildV1` (source cut). The notice text now says only the light startup runs meanwhile (en, de).
- Warden: `unadmittedWardenRootsV1` shelters a queued root only while its footprint is within `unadmittedWaitingLightMegabytes` (1024, warden schema Policy). Above it the tree is judged like one that never asked: claimed for and ended when refused and the host lacks memory. The loop passes the policy value.

## Files
`🛰️resident-servers/{🔣️.json,🧬️schema/🔣️.json,🟦️.ts}`, `🌡️host-capacity/🟦️.ts`, `🛠️dev/🟦️.ts`, `🎮️playground/🟦️.ts`, `🎮️playground/📸️prepared/🟦️.ts`, `🛡️warden/{🟦️.ts,🔁️loop/🟦️.ts,🧬️schema/🔣️.json}`.

## Tests (JSON fixtures, Python twin)
- Resident corpus: `heavyPhases` per row and 11 `gates` cases (corpus schema updated), oracle modes `heavy` and `gates` in `🐍️oracle/🐍️.py`; new tests in `🛰️resident-servers/🧪️tests/🟦️.ts` (heavy phases and verdicts equal Python and authored expectation; learned 3978 MB root is admitted shrunk on a host with 5000 MB available): 11 pass.
- `🚪️root-command/🟦️.ts`: new test (heavy phase waits while the grant is queued, light startup runs, refusal propagates, cancellation observed, undeclared phase throws) passes. Two failures in that file are not from this change: `retryArtifactCompilerTempfailV1 is not defined` (the test's hand-built bindings lack a function another agent added to native-build) and `foreground admission queued-cancelled`.
- Warden: 8 new `unadmitted` fixture cases (light waiter sheltered, 3403 MB waiter unadmitted, edge 1024/1025, worker waiting below a heavy tree, own policy value); oracle `unadmitted` mirrored with the same threshold. Test "roots of unadmitted heavy trees" passes; grant-covers-life 7, door-capture 2, victims-and-backpressure 10 pass.

## Open
- Not run: the full warden main file and the rest of the capacity suite; no cargo builds, no launch.
- The shrunk grant may be below the root's real peak; the heavy phases now start only after admission, and the warden's grant law governs a root above its grant (cancelled only in severe danger).
- Cause 3 (why the queued root was ended in launch 17) was derived from the code, not reproduced.

## Addendum: a head of the line no host state can serve (coordinator follow-up)
Launch 18: a `typecheck compiler` request of 4096 MB behind a host that gives out about 2530 MB held head-of-line for over 120 s and blocked every smaller request.

Cause: the decision had two independent blocking paths for such a waiter. (a) It could become the head of the line (`head`, `line`). (b) A waiter that did not fit and could not drain even after every run of ours ended set the `reserved` flag, which barred every later request while anything of ours ran (`queue-order`), until the waiter aged (300 s). The `hold()` barrier was also installed for it.

Rule now (`📏️decision/🟦️.ts`, mirrored in `📏️decision/🎫️queue/🦀️.rs`): a waiter whose least need exceeds `min(drainedRoom, drainedBudget)` (what the host can give out even after every run of ours ended) is never the head, installs no barrier and no longer sets `reserved`; the `reserved` flag was removed from both evaluators. Refusal stays with the existing rules: `hostRequestNeverFitsV1` refuses at arrival what exceeds the static budget, and `hostRequestUnreachableV1` refuses after `unreachableMilliseconds` with the existing bilingual message; clamping with `minimumMegabytes` is the root rule above.

Twins and fixtures:
- New test `🧪️tests/🚧️unreachable-head/` (TS, Python oracle `🐍️.py`, Rust `🦀️.rs` registered as `unreachable-head` in `📏️decision/📦️packages/🦀️rust/Cargo.toml`, JSON fixture with 4 cases at waits of 70 s and 200 s): TS and Python pass 2 of 2. The Rust test is written but not built (no cargo builds while the launch runs).
- The oracles that carried the old `reserved` rule were changed: `🔼️upgrade/🐍️oracle/🐍️.py` (shared model), `⛓️hold-and-wait/🐍️oracle/🐍️.py` (rule 3 and the scenario text of `unsatisfiable-request`: smaller requests run beside it), `🔮️sqlite/🟦️.ts` (SQLite oracle). Stored worlds were regenerated by running the oracles (`🔼️upgrade`, `🌱️grow`, `🌤️followup`, `🧾️blockers`; the agents worlds come with `🔼️upgrade`). `🌱️upgrade-grow/🐍️oracle` fails to start on a wrong relative import (pre-existing) and was not regenerated.
- Results: host-capacity tests directory plus `📏️decision` and `🎫️gate`: 133 pass, 2 fail. The failures are `🎟️lane-loan/🌱️growth.test.ts` (idle host growth wait/memory instead of lane-loan; it still fails with my head and hold changes removed, and `reserved` removal only loosens) and `🦀️cargo-grant/selection-quote.test.ts` (ask pricing); I did not find them caused by this change. Rust fixtures shared with regenerated worlds were not rebuilt.
