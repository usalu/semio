# Fleet setup wait: why 600 s, and the fix (2026-12-15)

## Cause
`fleetInstallAcquireV1` (fleet-fetch/install) waits when `POST claim/nx/<key>` answers `held`. The reply carries `by` (owner `<host>:<pid>:<nonce>`) and `untilMilliseconds` (lease end), but the loop read neither. The only exits were: server answers `stored`/`lapsed`, a transport error (`undefined`), or the 600 s bound (`installWaitMaximumMilliseconds`).
- A holder that is a dead or same-process owner on this host is still `held` while the server lease lives. A live-but-stuck holder keeps renewing (20 s beats, up to 90, lifetime up to 30 min).
- A server that does not expire its lease (frozen journal replica) answers `held` with an unchanging `untilMilliseconds` for ever.
- A gateway error (502) on claim parsed as `state:""` and was treated as `held`; an unknown await state (e.g. `unavailable`) looped every 1 s until the bound. Neither emitted a notice.

## Fix
- Schema: `installClaimStaleMilliseconds` (90000) in fleet-fetch schema Policy; setup schema gets `Fallbacks` (detail to text) and bilingual texts `fallbackHolderDead`, `fallbackHolderSelf`, `fallbackHolderStale`, `fallbackUnreachable`.
- `fleetInstallHolderGoneV1(by)`: `holder-self` (pid is this process) or `holder-dead` (this host, pid gone) end the wait at once.
- Lease not advancing for `installClaimStaleMilliseconds` -> `claim-stale`.
- Claim answered without a known state, or await answered an unknown state -> `fleet-unreachable`.
- `fleetSetupOutputV1` maps every fallback detail through `Fallbacks`.
- Limit: a live holder that renews and never delivers still waits to the 600 s bound (cannot be told from a slow build).

## Tests
`install/tests`: `claim-fallbacks.json` (+schema) corpus, scenario test and holder-judgement test. No third-party oracle for pid liveness (spawned-and-exited process is the independent fixture).
