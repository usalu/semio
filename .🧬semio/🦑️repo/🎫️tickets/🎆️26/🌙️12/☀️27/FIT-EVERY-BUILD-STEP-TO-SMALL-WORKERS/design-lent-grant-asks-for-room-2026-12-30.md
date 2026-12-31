# 🤲️ A lent grant asks for room before the run goes on

30 December 2026. Stage `a-grant-is-lent-while-the-lease-queues-stage`, fault g1-m03-621. **State: written, not tested** (hub freeze); one gap below is still open in the code.

## The fault

The launcher holds the memory grant; a child queues for a lease. Today the holder neither lends (the child publishes no sign), and where it does lend (inner gates) it charges the grant again as soon as the wait ends, without asking. A lease can take 75 minutes, so the room is often gone.

## Choice: going on asks (way 2), not lease first (way 1)

Way 1 is rejected:

- The launcher does not take the lease and does not know it. The child takes it, from seven entry points (cache, cache ledger, task, runtime, dependencies, graph query pinned and current).
- A shared lease held by the launcher does not count for the child (re-entry is per process). With a writer queued, the child's shared request waits behind it, the writer behind the launcher: deadlock.
- A reader that holds the lease while it waits for memory stalls the writer, and behind the writer every new reader (writer preference is unbounded), including readers that hold the memory it waits for.

Way 2 keeps the order of locks as it is.

## Protocol

1. The child queues for the lease with its wait sign (`bindHostCapacityWaitMarkerV1`). The holder lends the grant (`lentSinceMs`, charged nothing).
2. The lease is granted. If the row is lent, the child writes `grants/<id>.takeback`, **then** withdraws the sign, and holds still. The order matters: the holder never takes a grant back unasked while the file exists.
3. The holder sees the file and queues for the whole reservation like a growth, under the original arrival time.
4. Admitted: the row is charged again and the child goes on. The child removes the file.

Only a process that writes the file is made to wait for room. Every other end of a wait behaves as today, so no run goes on longer on uncharged memory than before.

## Memory is never booked twice

- A lent row is excluded from the active grants, so the ask is for the whole reservation and counts it once. Memory the lent tree still holds resident also lowers the available memory: the ask may wait longer than needed, never shorter.
- Admission happens under the ledger lock, against all charged rows.
- While the ask is queued the holder neither resumes unasked nor lends again (`takingBack`).
- **Open gap in the stage:** `upgradeHostGrantV1` publishes a non-rebuild upgrade with `lentSinceMs` kept, releases the lock, and only then does `resume()` charge the row. Another process can take the room in between. Fix before testing: `placeInPlace` takes a flag for a take-back whose `publish` drops `lentSinceMs` (and adds the lent time), so the row is charged in the same locked write. The rebuild path already does this.
- Inherited from growth, unchanged: the override rule may admit the only working grant without the full budget check.

## When the room is not back

- After `wait.deadlockMilliseconds` (120 s) the holder stops asking and charges the grant again: the run goes on as today, over-booked.
- Each case is appended to `unbooked-take-backs.jsonl` in the capacity directory and printed in English or German with its number on this host. `repo capacity status` does not show it yet.
- The child gives up after twice that time, in case the holder is gone.
- The lease is held at most these 120 s longer. The queued ask heads the line for that time and can hold others back.

## The two proving tests

`🎫️gate/🤲️take-back/🧪️tests` — two real holders in one ledger, outcomes from an independent Python oracle.

1. **B lends.** A holds the lease and waited; B took A's room and now waits for A's lease. B lends, A is booked, nothing is counted.
2. **B cannot lend.** B holds its room and publishes no sign. A goes on after the limit; one case is counted and printed.

Two controls: room beside B (booked at once); a holder that is not asked (takes back at once, as today). To add with the gap's fix: the admitting write of the row has no `lentSinceMs`.

Both must be OFFICIAL yes on the stage and OFFICIAL no on its tests-only twin.

## What stays open

- A native holder ignores the file and takes its grant back unasked: the hole remains there until the binary is renewed. The Rust twin is not changed.
- B can only lend if its own wait publishes the sign. Lease waits outside `withRepositoryCommandDiagnosticsV1` (ticket build) and waits inside the launcher process do not; such a pair ends at the 120 s limit.

## For `a-service-grant-names-its-standing-stage`

In the lender of `🎫️gate/🟦️.ts`, a resident service is never resumed unasked:

```ts
else if(verdict==="resume"&&!takingBack&&state.operation!=="interactive-service")resume(at);
```

Its `rebuildInPlace` already asks, and no plan runs on a lent booking. It should use the same take-back flag of `placeInPlace` in place of dropping `lentSinceMs` afterwards: it has the same gap. Land this stage first, or merge the lender lines by hand.
