# Fleet readiness worker timeout

The fleet host summary reported six free machines on December 26. The origin-scoped status query for g1-m12 still failed because its worker and rate readers panicked in the schema-backed numeric accessor. The current reader calls `limit("originMilliseconds")`; `WorkerReadPolicy` omitted that field. This is separate from the roster deadline.

The shared schema now takes its 1,500 ms per-origin value from the established slow-origin contract vectors. The existing concurrency test now checks the schema-backed `patience()` value as well as running the slow and nonresponsive origin vectors. Ajv reproduced the missing field in run `20261226T232730534Z-7817-j0pqe9` and passed the corrected policy in `20261226T232745352Z-8145-s554yc`, validating every numeric key called directly by the worker reader. The updated native binary and a live authenticated source cut remain unverified. Local compilation remains the Note release route.

Fleet blocker `g1-m12-1306` tracks native and deployed verification.

The independent fleet graph probe through enrolled admission still returned `no-cut` for g1-m12 in run `20261226T232849456Z-9548-d51fn1`. Its recorded source cut was old, stale, or missing. This refusal is independent of the worker-read schema fix, and a fresh readiness binary by itself would not establish a live cut.

A fresh direct graph request to free worker g1-m14 also refused before dispatch with no live cut in `20261227T002330476Z-4239-wuusm1`. The current local replica status reports synchronization enabled and its store reachable, while the daemon is not running. It reports incoming backlog and stale-base holds. Existing blocker `g1-m12-1285` covers the source cut refusal. The Note build continues through local managed Cargo. No held writes or deletes were confirmed.

## Roster policy panic in installed executable

The reported read-only `why-not-ready` invocations for g1-m21 and g1-server both exited 101 at `bounded roster observation`. That panic text is absent from the current `why-not-ready/🦀️.rs`: `roster_deadline_from` reads `/policy/roster/deadlineMilliseconds`, requires a positive unsigned value and a representable `Instant` addition, and returns typed missing or invalid errors. The current policy supplies 15000 ms. The observed installed executable therefore differs from the current source implementation; the panic alone does not establish its exact generation or whether its embedded field was absent or not an unsigned integer. Current-source native behavior has not been built or run in this audit.

The closest authored fixture is `why-not-ready/🧪️tests/🦀️.rs:269–280`, covering the valid 15000 ms policy, missing field, null, zero, negative, fractional and string inputs, and both bilingual error codes. The separate roster fixture tests batched ordering and timeout. No executable, process or source code was changed.
