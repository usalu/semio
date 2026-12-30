# 🧺️ Plan: a second store on g1-m21 for what the hub refuses (30 December, 07:13)

**In short:** the hub stays the only cache the machines talk to. When it has no room for a file, it passes the file on to a small store on g1-m21 instead of answering 507, and fetches it from there when somebody asks. If m21 is away, everything behaves as today. The machines need no change.

**Kurz auf Deutsch:** Der Hub bleibt der einzige Cache, mit dem die Rechner sprechen. Hat er keinen Platz, reicht er die Datei an einen kleinen Speicher auf g1-m21 weiter und holt sie von dort, wenn jemand fragt. Ist m21 weg, gilt alles wie heute. Die Rechner müssen nichts ändern.

*No code. "Read" means seen in the code today, "open" means nobody has checked it.*

## Why through the hub and not directly

| | Hub passes on (proposed) | Machines write to m21 themselves |
|---|---|---|
| Changes on the machines | none | two separate clients: the uploader of compile results and the content client of remote jobs (read) |
| Reading | the hub knows what lies on m21 | every miss at the hub becomes a second question; there were about 59,000 misses between 04:00 and 05:00 |
| m21 away | one place decides | every machine finds out by itself and waits |
| Way back | one switch on the hub | new facts for all machines |
| Price | each such file crosses the hub's network twice | none |

The price is about 7.5 MB/s more in the worst case (the server's own average of all arrivals over a day), once in and once out. The hub's processor is crowded; what the passing on costs there is **open**.

## What has to be built

1. **The store on m21.** The existing cache server (`startRemoteCacheServerV1`) with its own folder, for blobs only, limit 12 GiB, and never below m21's own reserve. It accepts requests from the hub alone, signed as today.
2. **Passing on.** Where the hub's cache would answer "capacity" for a blob, it sends the stream to m21 and answers 200 once m21 has checked the digest. Only blobs; the small action results stay on the hub.
3. **Knowing where.** The hub keeps a list "this digest lies on m21", saved like its index. Without it, a result whose blob lies on m21 counts as incomplete and is dropped (`stale`, read).
4. **Fetching.** A question for such a blob is answered from m21 as a stream. A pattern exists: the read-through to other groups (`🧭️peers`, read). It holds a whole answer in memory, so it cannot be used as it is for large files.
5. **m21 away.** At most 1 second for the first byte. After three failures in a row the hub stops asking for 30 seconds, then tries one request. During that time: writes get 507, reads get 404, exactly as today. Nobody waits for m21 twice.
6. **Leases.** Inputs of running jobs are leased on m21 as well, or they are not passed on. Proposal: first version passes on **results and inputs**, because inputs are 2.5 of 3.05 GB; that needs the leases too.

## What would run on m21

- One process of the kind that runs on the hub now. There it holds 534 MB with an index of thousands of entries and up to 280 requests at once; a small store should need less, **open**.
- **How it is started: answered by reading (07:19).**
  - *Not* as a new service beside the sync. The sync reads its list of services (`🗺️topology/🔣️.json`) once, when it opens (`🏃️daemon/🛟️supervise/🦀️.rs`, `load_sidecars`; it reads again only when it had none). A new entry would need its restart, which is not allowed.
  - *Possible:* as a child process of the build agent. The agent is a process of its own, renews itself when its code changes, and leaves the sync alone while doing so. It already runs a small cache relay (`👷️agent/🟦️.ts` 158). A switch by machine name in our TypeScript would start the store on m21 only.
  - To be tried before anything else: that the agent's renewal ends the store cleanly and starts it again, and that its memory counts in the agent's booking on m21.
- m21 at 07:09: 82.6 GiB free, but 35 to 70 between 02:45 and 06:45; 4.3 GB of memory available, 3.3 in its lowest tenth; memory guard at work 17 % of the hour. It would also have to stay open for jobs, or be closed for them.

## Way back

Switch off on the hub: it stops passing on and forgets the list. Files on m21 are only copies of rebuildable output; the folder is removed later. One landing, no change on any other machine.

## Risks

- m21 becomes a second single point: while it is away, everything it holds is missing, and units compile anew.
- A second machine stores build results of the fleet. That is a change of the set-up: **the user's yes is needed before anything is switched on.**
- It is worth least when compression works and the hub's swap is freed.

## Order and tests

1. Start as a child of the build agent (see above), tried with a scratch store. If the sync turns out to be touched in any way: stop, plan A is off.
2. Red tests: passed on and fetched with the same digest; m21 away before, during and after a transfer; a slow m21; the hub's restart keeps the list; a blob that m21 has dropped counts as a miss; nobody but the hub may write.
3. Trial with a scratch store on m21 through a job, one hour, one machine: time per file through the hub against direct, memory on both.
4. Only then the switch.

**My advice:** do not start before the compressed store has run for an hour. If it holds 5 GiB of content or more, A can wait for the user.
