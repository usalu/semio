# A long wait as a small waiter (30 December): one page, no code

**Recommendation: do not build it. Wait for the native waiter, and put into the next native release that it stays switched on.**

## 1. Figures

| | footprint | source |
|---|---|---|
| waiting call today: native `repo` + live door + sealed door + command kernel | 10 + 66 + 20 + 133 = 229 MB | measured, hub |
| bare bun, idle | 5 MB | measured, hub |
| bun with the queue code of the gate, waiting (plain files, scratch queue) | 29 MB (peak 31) | measured, hub |
| a 126 MB bun replacing itself by a bare bun (`execve` through `bun:ffi`) | 5 MB after; same pid, same start time; no second copy at the peak | measured, hub |

- Only the top bun can shed the chain: the kernel would end and hand the wait up (the live door already takes a restart request with arguments from its worker, read), and the live door replaces itself. Saved: 66 + 20 + 133 - 29 = about **190 MB per call** (inferred: sum, not run as a chain). Replacing only the kernel saves about 100 MB.
- 13 calls: about 2.5 GB. 15 calls: about 2.8 GB (inferred).
- Published now (`waiters.json`, resident memory, which misses swapped and compressed pages): `g1-m17` 2 calls, 385 MB resident; `g1-m22` 2 calls, 359 MB; `g1-m21` publishes no file. The 13 and 15 calls could not be read again.

## 2. The place in the queue

- Read: a waiting request is a file `queue/<arrival>-<id>.json` with `pid` and `startMs`; readers drop it when that process is gone (`🎫️gate`, `readWaiters`; stale after 6 h). `execve` keeps both (measured), so the gate and the warden go on seeing the same call.
- Read: the gate has no call to take over a waiter. The new image would rewrite the same file (same id and arrival). A newly filed request with `queuedSinceMs` keeps its age for at most 3 h.
- Read: there are two queues. A call that still waits in the **scheduler** needs its ticket heartbeated (timeout 90 s), bound to pid and start as well.
- Between the two images nothing writes; the start takes under a second against limits of 90 s and more (inferred).

## 3. What the old process holds (read unless said)

- Standard streams survive `execve`. Every other descriptor must be closed on purpose or be close-on-exec (not checked for Bun).
- Record of the run: the directory is in the environment and the record names the native parent; the copying of output is code inside the process and must be set up again.
- Signal handlers fall back to default: a SIGTERM before the waiter listens kills it without cancelling its ticket (the request then falls away with the pid).
- Children and watches: there must be none at that moment; handles are lost while processes live on.
- Locks and claims: never inside a ledger or scheduler transaction. The pin on the sealed snapshot and the warden claim must be given back first.
- Joined callers: others can wait on the result of this very run. If the ticket is not heartbeated they see the runner as lost and start the command again.

## 4. The way back

- On the grant the waiter replaces itself by `bun 📜️script.ts capacity run …` with the same arguments, directory and environment, carrying the grant. A hand-over of a grant to a successor exists (`🤝️handover`, `SEMIO_HOST_CAPACITY_HANDOVER`, read); whether it fits here is not examined.
- If `execve` fails, the waiter is still there: it gives the grant back and ends with an error. If the new program dies at boot, the grant falls away with the pid.
- Carried over: arguments, directory, environment, arrival time. Everything else is judged anew by the normal start: sealed implementation, input fingerprint, scheduler key and whether to join another run.

## 5. Windows and Linux

Linux has `execve`. Windows has none: a child would be started and the parent would stay, so staying as today is the answer there.

## 6. Against the native waiter

- Measured earlier today: with the native route a waiting call holds about 20 MB. It is off on the hub because the installed `repo` does not contain the current `🗄️cas/🧬️schema/🔣️.json`; `Scope::from_source` then gives up (read).
- So the second way would live only until the next native release. Without a change there, the next edit of that schema switches the native way off again (inferred): compare what the native side reads, or a version number, not every byte.

## 7. Recommendation

- Wait for the native waiter: 20 MB against 29 MB plus 10 MB of the native parent, no second queue code path, no hand-over to get wrong.
- Build this only if the native release cannot come within about a week **and** machines keep five or more calls waiting for hours (from five calls it frees about 1 GB). Both numbers are judgement, not measurement.
