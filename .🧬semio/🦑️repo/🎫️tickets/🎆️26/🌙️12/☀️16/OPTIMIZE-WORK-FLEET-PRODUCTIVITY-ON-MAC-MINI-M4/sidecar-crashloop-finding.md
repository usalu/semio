# Sidecar crash-loop finding and policy-file test

Incident: a schema migration removed `attaches` from `refusalScopes` in the remote execution schema while `📚️library/🏗️build/🔣️policy.json` kept it; every worker sidecar crash-looped for 80 minutes and `repo fleet status` stayed quiet.

## Fleet status
- Before: a per-origin warning `worker-sidecar-crash-loop` existed, but a worker with a stale readiness beat was reported as plain `worker-silent`, and N workers meant N warnings.
- Now: one alert `worker-sidecar-crashloop` per role + refusal text. Subject `role: refusal`, text lists count, all origins, the refusal and the likely fix (`workers.crashloop.fix.policy` when the refusal mentions a policy: policy and schema disagree after a migration; otherwise `workers.crashloop.fix.other`). EN and DE.
- A silent worker that has fresh crash loops no longer raises `worker-silent`; it is classified by the crash-loop finding (it still counts in `workers-missing`).
- Implemented in the three twins: `🚢️fleet-status/🟦️.ts`, `🧮️aggregate/🔎️findings/🦀️.rs`, `🧪️tests/🐍️.py` (oracle); texts in `🧬️schema/🔣️.json`, compact runtime schema regenerated.
- Test: `🚢️fleet-status/🧪️tests/🟦️.ts` ("groups sidecar crash loops ...", equal to the Python oracle).

## Policy-file test
- Existing: workers and host capacity policies were validated in their module tests; remote execution and remote cache policies were only loaded implicitly.
- New: `🏗️build/🧪️tests/🔣️policy-files/🟦️.ts` loads `🔣️policy.json` through `readRemoteExecutionPolicyV1`, `readRemoteCachePolicyV1`, `readWorkerPolicyV1`, `readHostCapacityPolicyV1`, cross-checks with Ajv, and proves the validators are closed (unknown or missing scope refused). Registered in suite `build-workspace-phase-laws`.

## Not verified
- Rust twin not compiled in this session.
- Via `repo test-file` the fleet-status TS suite was skipped on this machine (managed uv/python unverified); it was run with `bun test -t "crash loops"` instead (passes, includes Python oracle).
