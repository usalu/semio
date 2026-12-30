# Service reds

`sh apply.sh` checks, `sh apply.sh --apply` writes; name patches to take only some.

## 1-service-capacity
a) The test predates `serviceCapacityCoordinatorV1` (a4148354808). Behind it a product fault: `rebuild()` answers false when the grant is not serving, the coordinator threw "rebuild refused" and never left that state, so every later plan failed until a restart.
b) A refused serve leaves the grant booked; a rebuild with nothing to take back never refuses a plan.
c) Cases `🛎️service-capacity/🔣️.json` and one on the real grant. Before: 4/3 on live. After: 12/0.

## 2-reload-stale-contract
a) `drainCutDueV1` (law `🚰️drain-consumers`): a superseded or reloading service waits for its consumers however long it takes. The two reload reds still expected a cut after `drainStallMilliseconds`, which now only logs.
b) Test, cases and Python oracle follow the law: waits through replayed detail, lets go when the consumer leaves.
c) Before: 12/2, twice alone on a loaded machine with the same numbers (4007/4033 ms is the test planner's 4000 ms sleep, so not load). After: 14/0.

## 3-stop-reaches-draining
a) Product: `drainAndExit` returned at once when a drain was already running, so `stop`, SIGTERM, SIGINT or `memory` never reached a reload or superseded drain. A stuck plan with a waiting consumer kept the old service alive (a second SIGTERM kills it without cleanup, because the handler is `once`).
b) The later explicit end is remembered and cuts after the usual 5 s grace; the call returns when the service has closed.
c) `🚰️drain-consumers/explicit-end.test.ts`: fails without the fix, passes with it.

## Open
Follow-up (after the install): named outcomes for serve and rebuild (`booked`, `serving`, `lent`, `released`). Until then a lent or released grant lets a plan run without a booking of its own.

## 4-host-heartbeat-pid
a) Stale test: the pool adds `workerPid` to the heartbeat detail (a4148354808).
b) The expectation names it. Note: nothing reads the field; the service probes a quiet worker only from its slice report, so without a report the notice says `unknown`. Not changed here.
c) `🌐️host`: 43/1 before, 44/0 after.

## 5-host-log-short-runtime
a) Test: the runtime folder came from `tmpdir()`, which the test preload moves into `<checkout>/.cache/scratch`; the socket path there is 103 bytes (limit 96), and the second folder counted as part of the checkout.
b) Both folders lie below `/tmp`, as in the other resident tests (a root inside the checkout also resolves to the checkout itself).
c) `🪵️host-log`: 2/1 before, 3/0 after.

## 6-idle-grant-durations
a) Stale test: the status lines take durations as words (`30 min`, from `spanV1`); the test still passed bare seconds and expected the old wording.
b) The test formats through `spanV1` and expects today's lines in English and German.
c) `💤️idle-grant`: 8/1 on live, 9/0 after.
