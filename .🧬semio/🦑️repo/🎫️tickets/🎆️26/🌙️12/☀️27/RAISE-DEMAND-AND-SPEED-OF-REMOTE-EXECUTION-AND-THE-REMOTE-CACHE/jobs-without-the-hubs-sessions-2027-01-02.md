# What keeps jobs running without a session on the hub (2 January 2027, 02:20)

**The smallest useful step is to move the waiting jobs and their results into the store and let each Mac fetch its own work. The role for that exists on every Mac; it has been switched off since 28 December.**

## What hangs on one session today

| Part | Where it lives | If my session ends | If the hub restarts |
|---|---|---|---|
| Waiting jobs | one file on the hub | stay | stay, nobody starts them |
| Starter (five quiet minutes, disk, memory) | programs on the hub, detached from the chat | goes on until its end time | gone |
| Copy of live for a job | laid by hand, on the hub | no new ones | no new ones |
| Reading a result, telling who must act | the session | nobody | nobody |

Measured on g1-m10, 1 January 23:28 to 2 January 02:02: 24 jobs, 27 of 154 minutes at work, 17 %. Most of the rest was waiting: each runner counts five quiet minutes for itself, and our own jobs reset the count for the others.

## What exists already

- `compile-health` is a role on every Mac with a sidecar: it judges its own Mac, takes crates nobody has checked, gives way, writes one record a Mac and opens a ticket for each broken crate. Every Mac with a current record reports each minute that it may not start: `unfitLoadPerCore` is 0, set on purpose on 28 December at 01:26 after a memory jump on g1-m06 whose cause is still open.
- It also could not finish: every landing starts its plan of about 800 jobs again (`why-no-worker-sweeps-the-crates-2026-12-31.md`).
- The store holds leases already (`v1/fleet/heal/leases`).

## Steps, smallest first

1. **Results on the board.** The starter writes each red result to the blocker board itself: crate, first errors, time of the copy, Mac. No landing on the Macs; only the hub's starter changes. Then a result is not lost with a session.
2. **One worker per Mac instead of one per row.** One count of quiet minutes for all waiting jobs. Hub only. Expected: clearly more than 17 % at work; not measured.
3. **The queue in the store.** One small record per job (crates, action, memory, digest of the source) and a lease with an end; a Mac that vanishes loses the job after 15 minutes, as `compile-health` has it today. Any Mac or session may add a job.
4. **Each Mac takes from that queue itself**, in the existing role and not in a second one: only named crates, one at a time, no full round, so the plan cannot start over. First on g1-m10 alone. The brake stays for the old full round.
5. **The source from the Mac's own sealed state** instead of a copy from the hub. Only then does live's present state get checked without anybody laying folders.

Steps 1 and 2 need nobody's release. Steps 3 to 5 change programs on all Macs and belong into the later release.

## What stays open

- The store itself stands on the hub. Steps 1 to 5 make the fleet independent of the hub's SESSIONS, not of the hub. A second store is a question of its own.
- Before step 4: the memory jump of g1-m06 must be explained or bounded. One crate at a time and a booking in advance bound it by design, not yet by proof.
- Tests may only run where the fence is.
