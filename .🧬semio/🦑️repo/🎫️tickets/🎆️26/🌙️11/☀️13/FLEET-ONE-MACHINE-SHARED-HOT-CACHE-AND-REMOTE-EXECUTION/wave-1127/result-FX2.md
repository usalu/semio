# FX2: worker readiness and refusal cool-down (implements FX1a, FX1b, FX1c)

Ids: FX1a/b/c are the proposal names in result-FX1.md; the stages are queued as FX2a, FX2b, FX2c (unique in queue and train.log). Stages: /Users/ueli/semio-wave-sp/1207/FX2/{a,b,c}. Queue lines 8-10 (directly after GR1a): `FX2a ... RX3f`, `FX2b ... FX2a`, `FX2c ... FX2b,FX2a`. Precheck: FX2a, FX2b, FX2c OK.

## FX2a (FX1a): a worker with a refusing launcher is not Ready
- Sidecar ready loop (`sidecar/ready`): new typed `ReadyCodeV1` `stale-launcher` (schema Texts en/de). A gate-action preparation refused for the launcher or implementation (the worker writes the refusal where the loop reads it, `agent/launcher-refusal`, via the new `refused` hook of the checkout-test worker) drops Ready until healed. `refreshKeepingFailureCodes` does not keep Ready for this code.
- The ready loop re-sends native after a bounded growing backoff (`launcherResend` policy in the ready schema) instead of once.
- Eligibility law (`replica/eligibility`) refuses with the same code; python oracle `eligibility/🐍️.py` and a second oracle `ready/tests/stale-launcher/🐍️.py`.
## FX2b (FX1b): typed longer per-worker cool-down
- `RemoteExecutionRefusalV1` and `policy.json` carry the cause `implementation` with its own, longer cool-down declared in the schema; scheduler `cooldown` persists it per worker (survives scheduler restart). `revalidate` on a fresh load report of the same unchanged worker does not end it; only another reported implementation/launcher code or the end of the time does (`cooldown/pins`).
- The worker answers an implementation refusal with the typed reason `implementation` (was `not-ready`).
- Oracle: `scheduler/tests/pinned/🐍️.py`.
## FX2c (FX1c): the failing condition is named
- Need report (`load/need`, schema) gains `inadmissible` (typed code, en, de); the agent fills it from the readiness state; placement standing text and fleet JSON carry it; the scheduler DECLINED message carries the typed code before the worker text, so land logs are not cut at ~80 chars before the cause.
- Oracle: `tests/need-inadmissible/🐍️.py`.

## Proofs
- Red: overlay with the code files on their bases: 13 new tests fail on the old code (a0/b0/c0 stages hold the tests only).
- Green: combined stage (RX3f + a + b + c, rebased onto the changed RX3f ready line) run with `repo stage test`; the only failure is the live-red "fleet load exposes only the optional physical available memory" (cooldown tests, fails on live too, not touched).
- The worker test of FX2a was made stage-neutral (`kind:"refuse"`) because FX2b changes the worker reason to `implementation`.
- Rebase note: RX3f changed `ready/🟦️.ts` and its schema (plan-busy code) after my first staging; merged by three-way merge, stage-launcher added next to it, bases re-derived, precheck OK.

## Caveats
- The launcher rebuild does not change the agent code digest, so the pinned cool-down caps at its time limit (30 min).
- The Rust fleet status renderer was not changed; only JSON and placement text carry `inadmissible`.
- Operator note: g1-m11 and m07 keep a stale launcher until their launcher is rebuilt on the machine (machine-local repair); after FX2a they stop being offered gate work instead of refusing every ~80 s.
- FX2a depends on RX3f (currently in the queue after RX3a); if RX3f is refused again, FX2a/b/c need a restage on its new tree.
