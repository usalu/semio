# 🛑️ A switched-off sync does not bring the build agent back (1 January 2027)

**Seen:** g1-m22, sync off 06:08:02, agent stopped 06:10:01. g1-m08, sync off 05:51:32, last records 06:04:45. Both show `build-agent: backoff`, no process. g1-m12 has no agent since 22 December by its records. g1-m02 and g1-m11 still have theirs (06:31).

**Later:** g1-m02 at about 06:38:49. g1-m11 at 07:15:31: its own person had edited a file of the agent's code (`📥️published/🟦️.ts`); the agent ended for it, a new launcher (34022) started and was gone at once. So any edit of the tool's code on a paused Mac costs its agent some minutes later. g1-m06 at 09:15:31, the same way: two files of the type check had been edited there (`🔬️typecheck`). Still there at 09:18: m03, m17, m20.

**Why (read):** with the sync off the supervisor judges `held`. The table `Retirement` of the sidecars' schema starts only children marked `run` then (`fleet-mesh`, `fleet-host`). The agent is `execute-only`, which starts only under `record`. A running agent stays; one that has exited does not come back.

**What is gone:** remote work, the graph server (so `repo run`, `affected` and `test` are slow or fail), taking over new tools, `ready`, `pool`, the sweeping of left-over uploads, the cache relay, and the published memory, waiting and grant records. **These Macs look calm to everybody and are not:** the records stand still at the last minute of the agent. **What stays (read, not tried):** the gate starts the memory guard itself (`ensureHostWardenV1`), and the wrappers reach the cache directly.

**Never on g1-m02, m08, m11, m12, m22:** `restart-ready`. It ends a living agent and relies on the supervisor to start another.

**Checked by remote-exec (read, not tried):** admission, cache and uploads of a person's `repo cargo` work without the agent. No allowed order starts it; starting its script by hand goes round the supervisor and would collide with its lease later.

**Smaller cure, not native (remote-exec):** the agent does not end for new code while the gate says `parked` (`createSidecarRestartV1` in `🛰️sidecar/🟦️.ts`). Goes into the stage "agent asks again". It protects Macs whose agent still runs; it cannot reach the five by landing.

**Not done: widening `held`** (`"execute-only":["record","held"]`, my first proposal, withdrawn after the objection of change-sets). `held` also covers the time in which the program does not know yet whether the Mac is retired, so an agent could take work it should not take; and it builds from that Mac's own tree, which grows older while the sync is off. The second build stays without it.

**Proposal of remote-exec, for the stage after the second build:** under `held` the agent starts with `graph`, `ready` and `spool` and reports memory and waiting, but does not register as a worker and pulls no owners of the graph. In the topology `onRetired: "run"`, and the agent reads `parked` from the gate. To be checked before: whether `ready` writes into the checkout when it prepares tools; the mode `run` promises that nothing does.

**Time limit of the shared cache (remote-exec, read):** the wrappers read the cache's address from `.cache/f/cache-facts.json`, valid for seven days from `fetchedAtMs`. The agent renews it; otherwise only an offloaded command does. Without an agent it ends at the latest on 8 January, about 06:00, on g1-m22 and g1-m08. g1-m12's agent has published nothing since 22 December: its address may have run out already (inferred, not seen).

**Until then nobody moves the cache server of the hub** (address or port): these Macs would go on using the old one.

**What brings the agents back:** the end of the open reset without replacing (second build), then the sync goes on again.
