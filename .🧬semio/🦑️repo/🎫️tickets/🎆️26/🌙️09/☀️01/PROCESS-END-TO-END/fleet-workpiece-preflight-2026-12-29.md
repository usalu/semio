# Fleet Workpiece preflight — 2026-12-29 13:06 UTC

No test dispatched. Both conditions were not established at the same time.

- Local native replica status reported ready and a 744 ms daemon beat age at 13:06:33 UTC. Read-only cut observation 20261229T130643799Z-23340-6iqr01 at 13:06:45.509 UTC found wallMs 1798549604586, 923 ms old, with own g1-m03 cursor segment 130 byte 542225. This is a fresh applied lower-bound record, not proof that every current local edit has been published.
- The installed consumers could not establish authenticated execution eligibility: repo remote-execution status exited 1 because the installed repo binary rejected the checkout policy enum at $.server.refusalScopes.not-ready. Fleet status --section=fleet exited 1 because scheduler load-table validation rejected $.machines[13].refusals[0].cause. The host telemetry view listed free machines but its scheduler source was invalid, so free host telemetry is not admission evidence. Fleet why-not-ready returned a last-known answer 63237 seconds old and does not establish current readiness.
- This is a local repo binary/policy and scheduler schema compatibility refusal, not a Workpiece test result or a worker-specific runtime failure. The repo CLI automatically triggered its background reinstall on invocation; it subsequently reported failure to obtain memory. No explicit install was requested.

No local fallback, remote dispatch, Release command, cleanup, or service mutation was performed. Re-evaluate the supported scheduler and fresh cut together after the responsible infrastructure owner resolves compatibility.

## Authenticated scheduler observation

The authored checkout reader readRemoteExecutionFleetLoadV1 succeeded with its signed transport and closed schema in run 20261229T130730519Z-25067-azadb4. Scheduler wallMs 1798549652152 (13:07:32 UTC), expiry 15 seconds, machine ages 1–6 seconds. No machine had claimable=true. g1-m07 and g1-m16 reported no-headroom and width zero; g1-m21 was idle with width one but claimable=false; g1-m14 had width four but was explicitly drained, and g1-server was explicitly drained. Thus no eligible worker coincided with the observed fresh cut, and no remote-only Workpiece dispatch was made. These are transient observations, not proof of test behavior.

## 13:43 UTC bounded recheck

Signed and schema-validated scheduler read and local cut observation in 20261229T134343857Z-16157-u2to2x: observed at 13:43:46.343 UTC, scheduler wallMs 1798551826330, machine ages 1–3 seconds, expiry 15 seconds. The cut wallMs was 1798551820606, age 5.737 seconds, own g1-m03 cursor 130:542225. A fresh cut remains an applied lower bound, not proof that every current local edit was published.

No machine was claimable. g1-m07 had no lending headroom and width zero; g1-m16 had eight local waiters, no lending headroom and width zero; g1-m21 was busy, width one, but claimable=false. g1-m14, g1-m17 and g1-server had width one but were explicitly drained. No remote test or local fallback was dispatched. This is a point-in-time scheduler refusal, not a Workpiece test result.

## 14:39 UTC bounded recheck

Signed and schema-validated scheduler read and local cut observation in 20261229T143956266Z-70959-xvfpwt: observed at 14:39:58.079 UTC, scheduler wallMs 1798555198070, machine ages 2–4 seconds, expiry 15 seconds. Cut wallMs 1798555197040 was 1.039 seconds old, with own g1-m03 cursor 130:542225. This remains an applied lower bound, not proof all live edits are published.

No machine was claimable. g1-m16 was idle with width one but claimable=false; g1-m07 was idle with width zero; g1-m21 refused no-headroom due to five local waiters; g1-m14 had width three but was explicitly drained. No remote test or local fallback was dispatched. This is a point-in-time scheduler result, not a Workpiece test result.

## 15:27 UTC bounded recheck

Signed and schema-validated scheduler read and local cut observation in 20261229T152710227Z-95666-tfeno1: observed 15:27:12.311 UTC, scheduler wallMs 1798558032278, machine ages 1–4 seconds, expiry 15 seconds. Cut wallMs 1798558029813 was 2.498 seconds old, with own g1-m03 cursor 130:542225. This remains an applied lower bound, not proof all live edits are published.

No machine was claimable. g1-m07 and g1-m16 refused no-headroom, with width zero; g1-m21 refused no-headroom for two local waiters, width zero. g1-m14 had width four and g1-m17 width one, but both were explicitly drained. No remote test or local fallback was dispatched. This is a point-in-time scheduler result, not a Workpiece test result.

## 16:17 UTC bounded recheck

Signed and schema-validated scheduler read and local cut observation in 20261229T161708128Z-34636-whhic0: observed 16:17:11.592 UTC, scheduler wallMs 1798561031573, machine ages 0–5 seconds, expiry 15 seconds. Cut wallMs 1798561031585 was 7 ms old, with own g1-m03 cursor 130:542225. This remains an applied lower bound, not proof all live edits are published.

No machine was claimable. g1-m07 and g1-m16 refused no-headroom, with width zero; g1-m21 was busy, width one, but held by a nine-second memory class cooldown and claimable=false. g1-m14, g1-m17 and g1-server had nonzero widths but were explicitly drained. No remote test or local fallback was dispatched. This is a point-in-time scheduler result, not a Workpiece test result.

## 17:24 UTC signed scheduler recheck

The installed fleet status still rejected the scheduler's newer refusal enum. The authored signed scheduler reader independently succeeded in `20261229T172428047Z-660-l1zpma` with wallMs 1798565069566, expiry 15 seconds and reporting worker ages 0–10 seconds. No machine had `claim.claimable=true`. The machines with reportable nonzero width were g1-m14 (3), g1-m17 (1) and g1-m22 (1), all explicitly unclaimable in that table. g1-m16 had a worker report without a claim row. There was no remote dispatch and no local duplicate. The current Release snapshot is separately witnessed at generation 845; a fleet execution binding to that snapshot was not established.

## 18:14 UTC signed scheduler recheck

The authored signed scheduler reader succeeded in `20261229T181404980Z-27846-0ow2hm` at scheduler wallMs 1798568046707 with a 15-second expiry. No machine had `claim.claimable=true`. The machines with reported nonzero width were g1-m14 (3), g1-m17 (1) and g1-server (1), all explicitly drained. No remote action, policy change or local duplicate was started.
