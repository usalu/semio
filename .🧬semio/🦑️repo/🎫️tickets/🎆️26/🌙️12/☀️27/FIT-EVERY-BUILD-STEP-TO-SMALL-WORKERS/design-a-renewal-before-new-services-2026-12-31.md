# 🚪️ A tool renewal before new services: design (31 December 2026)

Design only. Code after the refusal and the removal of joining are handed over. Read by the coordinator; the one change (new services only) and three points are in.

## The rule, as I would build it

A **turn** of the renewal starts when all of this holds: the machine has been behind for more than 30 minutes (counted from `behindSinceMs` alone), a renewal is asking, what it asks for can come free (`reachableMegabytes`), and the last turn started at least 30 minutes ago. A turn lasts 5 minutes, served or not.

**A turn puts the renewal before new services only** (decision of the main session), not before the whole line. A new service is a waiting request of the operation `interactive-service` that is not the growth of a running one. During a turn:

- a new service starts only if it fits **beside** what the renewal needs;
- nobody else is held up: every other request, older or newer, is decided as today, and so are running work and its growth.

`tooling` already goes ahead of the older line in today's replay, so no other change of order is needed. A call that starts ahead of the renewal today still does, and may take the room.

**A turn begins when a renewal asks**, not at the 30-minute mark. Nothing happens at the mark itself: the promoter tries when the inputs have stood still for 90 s, at the latest 10 minutes (plus 0 to 3 per machine) after the machine fell behind, again no sooner than 60 s after a failed try, and a try ends after at most 300 s for the check and 300 s for the full size. The first ask after the 30 minutes starts the turn. A renewal started by a command names the time too: the promoter reads it from a local file of its own that survives restarts (read by worker-readiness; the gate reads no such file).

A turn starts only when the renewal **waits for memory** (its own reason is `memory`, or `queue-order` behind others): not for a lease or an exclusive key (`occupied`), not for load, swap, pressure, open files or the warden. A renewal that has not yet reached the gate, because it waits for a lease or the custody of the ledger, has no waiter row and starts nothing. If its reason changes to one of those during a turn, the turn has no effect while it lasts.

A renewal whose need cannot come free at all starts no turn.

## The field

`behindSinceMs`: whole milliseconds since 1970, optional, on the request the promoter hands to the gate (`reserveRootCommandCapacityV1`), for all three forms (check, growth, full ask). Absent, not a whole number or in the future: the rule does not apply. Same name and meaning as in `promoted.json`. It is the time the machine fell behind, not the time of the renewal's first try.

- **It is never written into a queue row or a grant.** Both have a closed schema (`additionalProperties: false`), and an older reader (installed program, a process that started earlier) skips a row it cannot validate: the renewal would vanish from its line and be overtaken. That is worse than today.
- **Can the grant keep it?** Not without a contract change, and it does not need to. A quiet booking's full request is built in the same process from the same input and passed as `upgrade`; the field comes with it. No label is judged, and the `batch` on the ledger row does not matter.

## The memory

Needed: the turn must outlive a request and a process. The gate has no record that fits (`top-marks.json` is read by the native program; `tooling-publication-place.json` belongs to the promoter). One small record of the gate's own, in the ledger directory, written under the gate's lock:

`renewal-turn.json` = `{version, startedMs, waiter}`

The renewal's own waiting process (first ask and growth) starts a turn and puts its request id in `waiter`. Everyone else only reads the record: the turn works while `now - startedMs < 5 min` **and** a live waiter row of that id waits for memory. So the others need neither the field nor a label.

**A renewal that is gone ends its turn at once for the others.** They already read only live rows (`readWaiters`: the process and its requester are alive, and the row was touched within 30 polls). A killed or ended renewal is missing from their next reading; a hung one after 30 polls (30 s). Nothing has to be written, and nobody waits out the 5 minutes. `startedMs` stays, so the next turn comes no sooner than 30 minutes after this one started.

When the renewal gives back its small booking and asks anew, the new request writes its id into the record under the same lock that queues it, and the same turn goes on until its 5 minutes are over. Between giving back and asking again a service can slip in. Its schema and the words go into files of their own: no change to `🧬️schema/🔣️.json`, so no contract change.

## What a held service says

A service that fits beside the renewal's need **starts**, and says nothing about a turn. So when there is room for both, both start: the decision counts the renewal's need first and admits the service from the rest, in the same reading.

Only a service held because the two do not both fit says, after its usual wait line:

- "A tool renewal goes first: this service waits for it for at most {seconds} s more."
- "Eine Erneuerung der Werkzeuge geht vor: dieser Dienst wartet darauf noch höchstens {seconds} s."

`{seconds}` is the rest of the 5 minutes. The wait reason stays `queue-order`.

## Alternatives

- **Also ask that the renewal has waited 5 minutes** (dropped by the main session). Counted per request it would practically never hold, because a renewal changes its request and gives up after 300 s. It could only be counted from the renewal's first try, which the gate would have to remember too.
- **No record at all:** fixed slots, `behindSinceMs + 30 min × k` to 5 minutes later. It survives everything, but a try that falls between two slots gets nothing, and I do not know how often the promoter tries.

## Where it acts

- The rule for services is in `📏️decision/🟦️.ts`, so **not on m02, m08 and m12**, which hold their own.
- **m15** gets it only after its next renewal, which is the thing that is stuck.
- A resident service host keeps the text it loaded until it restarts, and services wait there.
- **Installed native programs** do not know the record: their callers keep their order during a turn, and a native renewal starts none. The Rust twin of the rule would be written and marked not compiled.

## m15, and what the proof can show

Today's decision on the records of 31 December 00:06 (`renewal-age.ts`; assumed: 8 cores, normal pressure, no swap, load 3):

| Free above the floor | Today | With a turn |
|---|---|---|
| 600 MB | one service of 486 starts, renewal (989) waits | no service starts, renewal waits |
| 1,000 to 1,300 MB | two services of 486 start | renewal starts, services wait |
| 1,800 MB | one service of 1,536 starts | renewal starts, one service of 486 beside it, 1,536 waits |
| 2,600 MB | 1,536 + 486 + 486 | renewal starts; services only from the 1,611 left, so 1,536 alone or 486 + 486 |

The right column is the rule applied by hand, not run.

**Not answerable from the records:** when m15's renewal would have got its memory, and the minutes sessions would have waited longer. The published records hold only the latest state, not the course of free memory. The bound is: services are held at most 5 minutes in 30, plus the time the started renewal keeps its memory, which I have not measured. The stage's test will run a made-up course of free memory, red on live and green on the stage.

## Lands in steps

The sync brings changed files before new ones, so no step may need another changed file that is not there yet.

| Step | Files | With the other half not yet there | By meaning |
|---|---|---|---|
| 1 | new module with the pure turn rule and the record, its schema, its words, its tests | nobody reads them | no effect |
| 2 | `📏️decision/🟦️.ts`: an optional in-memory mark on the waiting renewal | no caller sets it: decides as today | services are held only when a mark is given |
| 3 | `🎫️gate/🟦️.ts` and the growth: write the record, read it, set the mark; late import inside a `try` | gate without the module: admits as today | a gate at step 3 beside one at step 2: the old one ignores turns, so its services may start during one |
| 4 | the promoter names `behindSinceMs` (worker-readiness) | a gate before step 3 ignores the field | no turn until both are there |

## Tests to write with the code

Language-neutral cases with an independent reading, each red on live:

- **The turn begins at the ask:** behind for 31 minutes with no renewal waiting: services start as today. A renewal asks at minute 44: the turn begins at 44, lasts to 49, and the message counts from there.
- Behind for 29 minutes, the field absent or in the future: no turn.
- A second ask within 30 minutes of the last start: no turn; after them: one.
- The renewal gone in mid-turn: services start at the next reading.
- Waiting for a lease, load or swap: no turn.
- Room for both: both start, no message. Room for one: the service waits and says so in both languages.
- Running work, growth, non-service waiters: decided as today.
- m15's figures as in the table above.

## Open

- m15's published `behindSinceMs` is 30 December 17:11 (read 31 December 00:30): by this rule it has qualified since 17:41.
- A turn lasts 5 minutes and a try up to 10: a full-size ask that begins after the turn has no turn until 30 minutes after the start. Whether that is enough shows only in use.
