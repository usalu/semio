# Host root identity in the resident tests (2026-12-15)

Production fix kept as is: `requestPlanV1` passes `root` to `connectHostV1` and `retireHostServiceV1`.
Tests built the service runtime from the working directory while the client looked up the endpoint of the tmp workspace root.

## Rule applied

- A test service listens on `hostEndpointsV1(implementation, env, undefined, undefined, root)` where `root` is the root the client calls use. Where the runtime was created before the root, the code was reordered (the root directory must exist before the runtime is derived, or its spelling differs from the canonical one).
- Several workspaces served by one service (host, reload, cancel, supersession-drain, load-outlives-idle): the temp base holds a `.🧬semio` marker, so every workspace below it belongs to one checkout; the runtime and the status/hold/connect calls use `base` as root.
- Services that derive their identity from the working directory (`runHostForegroundV1`, spawned `host-main.mjs`): started with the working directory set to the root (`cwd: base` for spawns, `startedIn(root, start)` for the in-process synchronous start), as the production spawn does.
- Where the service log now lives under the root's `.cache` (lost-start), the test creates `dirname(runtime.log)`.

## Second bug of the same kind (production)

`🧭️invocation/🛰️plan/🟦️.ts` derived identities from the working directory:
- `settledHostImplementationV1`: `hostEndpointsV1(wanted, environment)` (directory) and `requestHostStatusV1({implementation: record.settled, environment})` without `root`.
- `followImplementation`: `requestHostStatusV1({implementation: next, environment})` without `root`, so the verified-successor check asked the endpoint of the working directory and never found a successor of another checkout.
All three now pass `root`.

## Independent test-isolation defect (fixed in tests)

Under `repo test-file`, `SEMIO_SEALED_DOOR_DIGEST` is set in `process.env`; `hostPlanAllowsFallbackV1` then disables the client's follow of a successor. Tests that spread `process.env` into the client environment and expect a follow failed (handover, quiet-service hold/follow, capability-token forged-follow, supersession-drain hand-over). They pass in a plain `bun test`. Fixed by `SEMIO_SEALED_DOOR_DIGEST:""` in those test environments.

## Regression test

`🧪️tests/🧭️start-identity/🟦️.ts`: "a plan request for a root other than the working directory attaches to the service listening on the endpoint of that root, not on the one of the working directory". The service listens on `hostEndpointsV1(..., root)`, the client runs from another working directory; asserts the plan is answered, one spawn, the root endpoint exists and the working-directory endpoint does not.

## Results (`repo test-file`, pass/fail of the bun run)

See `🗑️generated/host-root-tests-dec15/counts.json` and the logs `before/all.log`, `after/all.log`, `after2/all.log`.

| suite | before | after |
|---|---|---|
| 📐️booking | 8/1 | 8/1 (unrelated) |
| 🤝️handover | 7/1 | 8/0 |
| 🌐️host | no summary (420 s, over budget) | 42/1 (unrelated) |
| 🔁️lost-start | 4/6 | 10/0 |
| 💓️keepalive | 3/5 | 8/0 |
| 🛡️consent-service | 24/7 | 31/0 |
| 🤝️late-attach | 0/1 | 1/0 |
| 🧯️failure/🔁️same-cause | 5/1 | 6/0 |
| 🛟️key-keeper | 7/1 | 8/0 |
| 🚪️client/🔇️silence | 1/0 | 1/0 |
| 🫥️quiet-service | 2/12 | 14/0 |
| 🔄️reload | 8/6 | 14/0 |
| 🔐️capability-token | 2/4 | 6/0 |
| ⏳️load-outlives-idle | 0/3 | 3/0 |
| 🧽️plan-answered | 0/1 | 1/0 |
| 📌️snapshot-read | 0/3 | 3/0 |
| 🔀️supersession-drain | 5/4 | 9/0 |
| 🛑️cancel | 18/19 | 37/0 |
| 🧭️start-identity | 9/0 | 10/0 (regression test added) |
| ⌨️command, 🌱️boot-phase, 🩺️status-deadline, 🪦️abandoned-start, 🪪️owner-idle, 🛟️older-service-fallback, 🚪️client/workspace-root | pass | pass |
| 🪵️host-log | 2/1 | 2/1 (unrelated) |
| 🆔️host-identity | 8/1 | 8/1 (unrelated) |

## Remaining failures, not caused by the root identity

- 📐️booking: "a task selection reads under the kind tasks" (worker pool booking, other work).
- 🌐️host "a full disk reaches the client as the typed disk refusal": the failure refusal reports the machine's real `leases` cache image (53 MiB free of 63 MiB) instead of the host disk text; `root` there is `access.root`, unchanged by this work.
- 🪵️host-log and 🆔️host-identity: `/tmp` versus `/private/tmp` spelling and a socket path above 96 bytes under the test-file scratch directory; no client call involved.
