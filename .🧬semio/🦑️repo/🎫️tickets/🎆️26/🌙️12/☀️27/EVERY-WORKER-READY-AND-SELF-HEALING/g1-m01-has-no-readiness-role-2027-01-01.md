# 🔕️ g1-m01: the records of 17 and 22 December

1 January 2027, 23:00. By reading only, nothing changed. Marked: **measured**, **read**, **inferred**.

## Short
**It is no fault and nothing hangs: the roles are switched off on purpose.** The build agent of g1-m01 logs at every start: `ready`, `graph` and `pool` "switched off by SEMIO_READY=off in the service environment; a restart cannot start it" (also SEMIO_GRAPH_SERVER, SEMIO_OWNER_POOL). Our briefs since 22 December call it **the user's switch** and forbid to go round it. Why the user set it I found nowhere.

## Your five questions
1. **Is `ready` alive?** No, it is off. `ready.json` of 22 December is the last word of a role that no longer starts; the refused SIGTERM in it is not the cause of the silence.
2. **Guard and roles:** the agent runs, and of the roles `spool` (measured, `roles.json` 22:45). `memory.json`, `grants.json` and `waiters.json` are published by `ready` alone (read). So their age says nothing about the guard. Each call through the gate starts a guard if there is none (read); whether one runs there now is published nowhere.
   Two more things in the log: the agent runs on old code, since its hand-over to the new one has failed for 18 hours; and the cache scheduler refuses it with 401 (its key; nobody of ours renews it).
3. **Tools of the people's commands:** not published, and the place where it would stand (`.cache`) is closed. By the source an ordinary command runs the last version taken over on that Mac and takes over a newer one in the background. So old tools since 22 December are possible, but not shown.
4. **What would bring it back:** only taking the switch out, and then a restart of the agent (the fleet's own words: `repo fleet why-not-ready g1-m01`). The agent is a child of the sync's service and takes its environment (inferred), so **it probably cannot be done without a new start of the sync.** Smallest step first:
   a. Ask the user why it is off, and whether it may go.
   b. Until then count g1-m01 as "no figures", not as "calm".
   c. Take the switch out on the day the new sync program is laid; then the sync starts anew anyway. One start instead of two.
   d. Not all three at once: `ready` alone first. It is a 16 GB Mac on WLAN with rounds of six minutes.
5. **Did anything of ours ring?** No. I had the 373 hours in my own output this morning and this evening and passed over it. The bell runs since 22:53: `stale-records-bell.py`, records older than an hour on a Mac whose `attest` is fresh, two looks in a row.

## Found with the same look, and larger
**On eight of the nine Macs whose sync we switched off, the readiness role is silent as well** (measured 22:50): m02, m03, m06, m08, m11, m20, m22 for 8 to 17 hours, m12 since 22 December. Only m17 still has it.
- On m08 and m20 the log ends with the agent ending itself ("worker stopped", exit 0), at 06:04 and 10:54. Since then the sync's list of helpers says "backoff" and does not start it again (measured 22:53).
- **Confirmed in the source:** while the sync is off, its helpers count as "held" (`🔁️replica/🏃️daemon/🦀️.rs:635`, `if !synced { Held }`), the same as on a retired Mac. Who runs goes on; who ends once is not started again. An agent ends regularly by itself to take over new code.
- **What it costs:** no clearing by the readiness role, no figures on memory and waiting, no remote work. That is a part of the answer why the disks of m02, m03 and m08 fill.
- **g1-m21 is next:** its agent still runs; once it ends, it will stay away.
