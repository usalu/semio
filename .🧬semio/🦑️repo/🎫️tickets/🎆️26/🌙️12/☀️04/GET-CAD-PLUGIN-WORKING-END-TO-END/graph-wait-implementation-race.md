# Graph client waits forever on an implementation tag nobody serves

## Evidence (2026-12-14 01:57 CET)

- Clients `repo run os-hub-ts:test-authenticated-cad` (13569) and `repo run @semio-tech/cad-cad-rs:test-browser-acceptance` (15302) print `Waiting for the repo graph service (N ms); it is in source.served.` every 2 s for 43+ min.
- Client implementation: sealed digest `58f6603b...` = tag `9dfa02dd6654`. No `h-9dfa02dd6654.sock` exists; only `host-9dfa02dd6654.log` (written by door 15528).
- The door (15528, digest 58f6) spawned loader 16992, which booted the sealed pointer: 17007 runs digest `68a4c6d5...` = tag `95810ffef44d`. Its socket `h-95810ffef44d.sock` answers (`busy 0`, status OK, identity root/state equal to the client's); it serves other plans ("graph: plan answered" in the log).
- The store pointer is `68a4c6d5...` with `previous: [58f6603b..., ...]`. `sealedServiceRevisionV1` is identical for both digests (equivalent service code).
- Probe: `hostReloadIdentityV1(root, {SEALED_DOOR_DIGEST: 58f6}, 58f6)()` answered `{implementation: 58f6}`.

## Root cause

1. `hostReloadIdentityV1` returns the running digest when the pointer's service code is equivalent. The client's follow logic (`verifiedHostSuccessorV1` via `identify`/`settled`) therefore never learns that the service came up under the pointer digest, while a loader always names its service by the pointer digest, not by the digest the client asked for.
2. The client polls only tag 9dfa (and live-revision candidates). Stall detection (600 s) never fires because the door log is shared with the successor service; plan traffic lines of other clients count as boot progress. Only the 3600 s ceiling would end it, as `timeout`.

## Fix

- `hostReloadIdentityV1` reports `published: pointer.digest` in the equivalent branch (service-side use ignores it).
- `verifiedHostSuccessorV1` follows `published ?? implementation`, still only when the answering host names the same implementation, root and state (blocked, foreign root, foreign state, absent are refused as before).

## Tests

`resident/tests/handover`: `successor.json` gains `equivalent` rows (answering accepted; absent, foreign root, foreign state refused) checked against a SQLite oracle; new client test starts a real socket only under the published tag and asserts `connectHostV1` attaches to it through `startupHostImplementationV1`.

## Not changed

Plan-traffic log lines still count as start progress; the 3600 s ceiling still ends an unverifiable wait as the typed localized `timeout`.

## Follow-up: prompt typed refusal when the awaited tag never boots

- Gap: stall detection counted every non-heartbeat line of the shared door log, so other clients' plan lines kept an unbootable wait alive up to the 3600 s ceiling.
- Policy (schema-first): `HostPolicy.startHandoffStallMilliseconds` = 120000 in `resident/schema`.
- `createStartProgressV1(path, from, {phasesOnly})`: with `phasesOnly` only a changed `[repo] still working ... last phase started: X` mark counts. `connectHostV1` tracks this for the awaited tag's own log (`phaseAt`) next to the old tracker.
- `connectHostV1({answering})`: when the awaited tag showed no boot phase for the window and `answering()` names a verified host (same implementation, root and state) that is not a followed candidate, it throws `HostUnavailableErrorV1("handoff")` carrying `handoff={awaited,answering,seconds}`; `notice(language)` renders the text; the message is en / de and names both tags (texts `handoff` in the client plan schema).
- `requestInvocationPlanInnerV1` supplies `answering` from the live generations of the checkout, verified through `requestHostStatusV1`; `refusalOfPlanV1` turns it into `graph.host-unavailable` as before.
- Tests: `resident/tests/start-identity/handoff.json` (+ schema) with a SQLite oracle: frozen own phases plus an answering host gives `handoff`; no answering host or advancing own phases keeps the existing `timeout`. Both languages checked to contain both tags.
