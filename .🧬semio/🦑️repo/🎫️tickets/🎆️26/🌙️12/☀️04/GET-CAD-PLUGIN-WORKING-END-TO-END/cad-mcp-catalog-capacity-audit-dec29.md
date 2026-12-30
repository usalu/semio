# MCP catalog receipt capacity queue, December 29

At 17:11 UTC, seven live OS MCP stdio launchers had independently queued `mcp catalog receipt` requests. The queue summary cited the first three as blockers. Each underlying request specified 2,048 MiB fixed, 1,024 MiB minimum, batch priority and a retained reservation. The seven PIDs had active `root:dev mcp stdio` grants and belonged to Fleet agent/session `codex-be2c287b / a3fba9d52db0.a2ah9i6ilog`. Each used the same configured OS catalog target and folder, had a separate living `repo` parent, and ultimately belonged to Codex PID 98994.

| Owner PID | Launcher PID | Capacity request | Enqueued UTC |
| --- | --- | --- | --- |
| 41876 | 41874 | `qyWuyIHPavcpEmy3vCItaQ` | 17:01:54.737 |
| 6086 | 81750 | `FenK7vbt_vAavwGOMuuftg` | 17:01:54.854 |
| 54695 | 99233 | `VK4KLdCF2kHadlAwtfuxEA` | 17:01:55.003 |
| 89497 | 5568 | `hEOGOvUN-uTamZX6eK-OmQ` | 17:01:55.020 |
| 3771 | 37442 | `bKQ3nWYqAenRaQvmntuM6w` | 17:01:55.070 |
| 62276 | 57151 | `M4Edzj4dZdiVwn9f0bClfQ` | 17:01:55.122 |
| 59311 | 83808 | `1gwlSFldKVCS7Ws9jTUw7Q` | 17:01:55.150 |

The shared scheduler preparation `5eea00f7-0270-4ab3-8faf-ff0745c4914c~1` ended successfully at 17:01:54.731 UTC with 45 attached tickets. The seven receipt waits appeared 6–419 ms later. A fresh eighth receipt waiter, PID 86354, arrived at 17:12:06.213 UTC. The seven synchronized records follow the per-caller post-flight receipt check. `mcp-catalog-stage.ts:17–22` shares preparation through the scheduler and separately verifies the receipt for each released client. `🛠️dev/🟦️.ts:370–373` wraps each check in the retained command grant. `🎟️capacity/🟦️.ts:33–50` serializes calls within one launcher process only.

`repo scheduler cancel <ticket>` accepts scheduler tickets. The seven post-flight waits are capacity request IDs, with no pending scheduler ticket for them. The capacity CLI exposes status and run. The gate removes a wait when its owner's signal aborts or its recorded requester process disappears. All seven original requester processes were alive, parented and retained when inspected, so there is no verified orphan to clean up. No requests were cancelled.

Read-only evidence includes repo runs `20261229T171140117Z-3484-z5buoy` (queue and PIDs), `20261229T171200805Z-4464-zqm82l` (request details and Fleet grants), `20261229T171229544Z-7428-k54lbs` (parent chains) and `20261229T171303190Z-10866-aris62` (scheduler terminal receipt and exact waiter timestamps).

## Shared receipt verification source fix

The direct prototype MCP launcher already shares preparation through `runScheduledInvocationV1`. Its previous callback could publish scheduler success after a refresh before verifying the resulting receipt. Every follower then ran the same governed freshness check independently. The 17:01:54 completion and queue timestamps above show that fan-out in the live system.

`mcp-catalog-stage.ts` now verifies the current catalog within the single scheduled owner callback. When current, one exact verification serves all attached tickets. If the receipt is stale, the same owner runs the existing bounded refresh attempts, performing the exact check after each refresh before publishing scheduler success. The verifier still checks required files, generator identity, every published output byte and recorded source observations. The producer root check, release/held-checkout dispatch, physical catalog observation and executable admission remain on their existing paths.

The flight fingerprint now includes the verification protocol so updated callers cannot attach to an older live preparation whose success does not prove a verified receipt. The scheduler command and serial lane are still shared across the protocol change. Finished scheduler results remain reachable only by the attached ticket. Completion removes the active lookup by key, and a later request starts a new verification. Live prototype sources or outputs can change after the last exact check, so the shared result describes the catalog at that check rather than supplying immutable filesystem custody.

The caller signal is checked before submission and after the scheduler returns. The existing scheduler cancel protocol owns the live work signal. A follower cancels its own ticket, while remaining followers resubmit if the runner loses ownership or is cancelled. Verification checks the runner signal before reading and after the result. Exhausted retries throw before a successful scheduler terminal receipt exists.

Files changed were `🛠️dev/mcp-catalog-stage.ts` and `🛠️dev/🧪️tests/mcp-catalog-stage.test.ts`. The latter exercises four concurrent warm callers with one check and four concurrent cold callers with one shared refresh and two checks, stale refresh recheck in the same flight, bounded refusal with no terminal success, follower cancellation, and a fresh check for a later caller.

The five new regression expectations failed with the earlier source at `20261229T171534953Z-25932-kkm492`. All 24 focused Bun tests passed at `20261229T171615432Z-30194-pg5d5h`, three existing real scheduler cancellation tests passed at `20261229T171558907Z-28660-eupiil`, and the targeted worktree diff check passed at `20261229T171615345Z-30193-iqicql`. These are source tests. No executable was rebuilt, no service was restarted and no live waiters were cancelled.

The existing physical receipt observation law also passed at `20261229T171625822Z-31024-e5y0yb`.
