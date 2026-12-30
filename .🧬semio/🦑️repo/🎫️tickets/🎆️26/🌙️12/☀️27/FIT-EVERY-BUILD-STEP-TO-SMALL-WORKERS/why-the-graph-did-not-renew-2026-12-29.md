# 🕸️ Why the graph did not renew on 29 December (state 20:30)

| Time | What stopped it | State |
|---|---|---|
| all day until 13:13 | the guard ended the read after 25 minutes: the package step was not counted as progress | repaired (15:02) |
| 17:42 | nearly the same again: setting links moves no counter | limit 45 minutes (17:34); the step should count itself |
| about 18:16 | the switch of links stops when a folder on the way changes; `.cache` changes at almost every start of `repo` | repaired (18:36) |
| 18:16:58, 19:32:04, 19:49:28 | **our graph service ended the read's own processes as "surplus helpers"** | repaired (20:12); the third case is inferred |
| since 19:49 | the service pauses until 01:49 after three failures | lifted once a file of the read's own 542 program files changes |

**The main fault:** under memory pressure the service took the largest process of the tree for the reader and everything below it for helpers. While a command replaces itself, the largest one is its small supervisor, so the fresh replacement was ended. Now only processes whose command names a farm worker may be ended.

## Still open
1. **The booking is not handed over at a restart:** the offer names the process that ended, but the new one is started by its supervisor, so it is refused and queues again, while the old booking stays for up to two minutes.
2. The control of the main repair on the old text (waits for memory since 20:00).
3. The link step reports no progress of its own.
4. `.consent-probe` belongs into a folder of its own (native text).
5. After failures with "the same inputs" the service does not see that its own fault was repaired: its own files should count as inputs, too.

## Why the fleet hardly helped (21:15, found by remote-cache-exec on the workers)
1. The server's read was published with the priority of a background read, so eight older plans went first. Repaired: `fleet-graph-is-served-first-stage`.
2. A measured small price for a helper process does not count, each machine begins at 2,100 MB again and many start none. remote-cache-exec repairs it: the small price counts for the first child, further ones only after eight measured projects.
3. m03 and m08 waited for their own work, m10 swapped.
- Large projects were stopped at 1,400 MB and repeated. Repaired: `farm-worker-starts-with-what-it-needs-stage`.

## Later
- The 30 minutes after which a background read gives way count from its start; 16 of them are preparation. Count from the graph part.
- A plan whose reader is gone stays open for three hours. It should close with its reader.
- Raising a number in `🔖️stamps` makes about 6,000 finished projects stale at once; that needs a deliberate decision.
