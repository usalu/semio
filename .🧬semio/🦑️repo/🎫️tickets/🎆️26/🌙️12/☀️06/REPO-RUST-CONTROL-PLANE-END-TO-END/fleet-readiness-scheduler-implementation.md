# Fleet Readiness Uses Scheduler Registration

`repo fleet why-not-ready` now requires fresh, verified local setup and one exact scheduler registration. The Rust command uses the physical named setup projection and the native placement platform decision. The retained command uses the same sidecar liveness rules and retained placement decision. Concrete setup blockers retain precedence.

The command reads the authenticated `GET /status` roster once when at least one selected worker clears local setup. The selected origin must match exactly. The report records the scheduler observation time and distinguishes a missing registration, multiple registrations, invalid platform properties, an invalid roster, and an unavailable observation. Missing, multiple, and invalid-platform results exit 1. Invalid or unavailable observations exit 2. A valid exact registration reports ready at the instant of observation. Capability, claim, and work authorization remain owned by dispatch.

The scheduler observation uses endpoint-scoped credentials. The retained transport skips credential refresh, client counters, refusal holds, and retry after a refused credential. Both transports use the named admission deadline and bound the read to 16 MiB. The native reader uses only the scheduler response to project registration.

## Verification

- The 768 MiB narrow Rust probe passed the shared scheduler-ready corpus, native named-placement decisions, setup freshness, and bilingual blockers in `20261217T090843261Z-8414-9rrkly`. It compiles live readiness and placement with retained Serde and schema-validation artifacts and the matching Rust linker. A native loopback test covers the missing submit credential and the signed scheduler GET. That test and the exact physical setup read await a compatible dependency build. [Probe](fleet-readiness-scheduler-probe.py)
- All eight Bun readiness tests passed in `20261217T090533720Z-5421-5elzy5`. The suite exercised the SQLite and Python oracles, validated command reports with Ajv, and checked a single bounded GET, cancellation, endpoint-scoped credentials, refusal handling, and POST rejection using fake transport responses.
- The same run passed the adjacent named-placement Ajv/SQLite corpus. Its existing localized worker-name test failed on the unrelated `Known workers` wording, and its launcher-bound dispatch test was skipped.
- The normal Rust test run `20261217T090319122Z-3300-zgyzxo` stopped before native compilation with `stale-binary-contract` because the installed tool registry reader rejected the checkout's newer Cargo declaration.

Verification used local fixtures and retained archives. Fleet dispatch and enrollment were outside this work.
