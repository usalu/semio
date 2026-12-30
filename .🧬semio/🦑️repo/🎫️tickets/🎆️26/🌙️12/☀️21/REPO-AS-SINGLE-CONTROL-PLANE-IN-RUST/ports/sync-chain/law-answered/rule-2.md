# Which version counts: rule 2 (replaces the time limit and the `base` comparison of rule 1)

Why rule 1 falls. All five points were found by reading table and model, and each needs a case.
1. A version that arrives late takes back a head everyone accepted. X; then e1 (over X, 10:00, arrives only at 11:30); H (over X, 11:00). Rule 1 finds, once e1 is there, that H stands on a version replaced for more than 900 s: H is held, the whole fleet falls back to e1.
2. take-theirs is asked again as soon as the other side edits on (`took` names exactly one head).
3. A held version still asks after its machine has published again over the head.
4. `base: null` means both "I knew no file" and "I knew the deletion". An old file can thereby bring a deleted path back, and nobody is asked.
5. An old content more than 16 versions back wins.

## Event
- `over` (required on every put, delete, deleteFile, deleteLink, link): hlc of the version of this path the writer knew when it wrote (applied or published last); `null` = it knew none. Only a version whose content the writer itself had verified on its disk may be named (its record by R1); a register row that only took over the hash of the head writes `null`. Otherwise 22 December comes back with `over == H`. `base` stays, for merging only; no verdict reads it.
- `answer: true`: only from the answer path or a person's order to send again; `over` is then the version SHOWN. Never set automatically.
- The new store root starts without old events, therefore `over` is required without exception.

## Line of a path
Events sorted by hlc; H = head so far; e = the next one.
- e COUNTS if: there is no H; or `e.over == H.hlc`; or `e.answer`; or its content is the content of H; or it is a deletion or a link; or its content is NOT old. Old means: the FIRST event of the path with this content has an hlc <= `over` (compared as hlc; whether `over` itself is still known does not matter); `over` null: such an event exists anywhere before e. (So two machines that write the same new bytes at the same time do not hold each other: case A.)
- Otherwise (an old content, not written over H, no answer) e is HELD. That is 22 December, whatever the time and whatever `over` says.
- No time, no receiver clock, no mode, no arrival order.
- Earlier contents: all contents of the path before e, shortened to 8 bytes, each with the hlc of its first event, at most 256, the oldest dropped first. More than that: e counts, and the replaced machine is asked.
Known and accepted, its machine is asked and nothing is lost: (1) a deliberate revert is held when another version arrives late between it and the version it was written over; (2) three machines create the same path without knowing each other, two of them with the same bytes, and the first arrives late; (3) a writer returns to a content that, unknown to it, another machine had written before the version it was written over, and a third event between arrives late.

## Question of machine M for a path
m = the LAST event of M on the path.
- m is head, or has the content of the head: none.
- m is held: question.
- m counted: it was SEEN if any later counting version has `over` = m or = a counting version LATER than m with the content of m (an earlier one with the same bytes does not count, otherwise an answer is lost when two answers cross). Seen: no question. Otherwise question (case B).
- A machine keeps "settled" for its own event once it judged it seen or answered (state, survives restart and jump; if it is missing, it asks) (case D).
- M took the other side at a head later than m: closed for good, until M publishes on the path again.
- "theirs" is always the present head. At most one question per path and machine.
- m or n is no longer known (jump, more than 16): question, unless the content is the head's.

## Manifest entry
Head with `over` and `answer`; `past`: the last 16 events before the head, counting AND held (`held: true`), each with hlc, sha256 or null, over, answer; `contents`: the shortened earlier contents before those.
A late event inside the window is judged again exactly as with full journals. One older than the window changes nothing on a machine that started from the snapshot; on a machine with full journals it can only turn a revert. The path is then named in the status, and the next snapshot comparison asks.

## Four additions (questions Q1, Q3, Q4, Q5 of the Rust plan)
- **Held events after the head** are stored in the manifest entry as well (`after`: same rows and same bound as `past`). An older one that fell out changes nothing: a later event that names it as `over` counts if its content is new, and the replaced machine is asked.
- **A deletion never expires entirely.** 90 days after the deletion its entry shrinks to `gone`: the path hash (8 bytes), the hlc of the deletion, `contents` and `after`. An event on such a path whose hlc is 90 days or more after the deletion counts only with `over` == that hlc (the head) or with `answer`; otherwise it is held, whatever its content. (`over` >= the deletion is not enough: a machine could bring old bytes back over its own held version.) That is measured hlc against hlc and applies to every machine, also to one that still has the full history, so that warm and cold agree. A writer that creates the path anew takes `over` from its own `gone` row and is therefore not held.
- **A guard of the receiver never decides which version is head.** Quarantine of a mass deletion, ignore rules, publish gate and missing contents decide only whether THIS machine applies the head now; until then the path is named in the status or asks. An event from the future is not read yet, and is judged like a late one afterwards. Retirement is part of the line: a retirement record carries an hlc; events of that machine with a later hlc are held on every machine that has the record, until a rejoin record with a later hlc; the record arriving later judges again like a late event.
- **Clean merge:** `over` names the head whose bytes went verified into the merge.
- **The writer looks before it writes.** Before every publication a machine judges its change against the manifest as it stands at that moment, including what another machine published a moment before. If a head is there that it has not applied, it publishes nothing on that path and asks. Two machines that publish the same path one after the other are therefore not a race: the second one asks and sends nothing. Only two machines that judge before either has written are a race, and then the line of the path above decides.

## Change sets
- Heads are judged per path, always. A set with at least one held member is applied by no machine, not in part either; its members wait like a set behind a question, and only what meets their paths waits with them.
- The question on the machine of the set is ONE question for the whole set. Keep-local: that machine publishes the held members again as an answer (`answer: true`, `over` = version shown); the set is then whole and lands. Take-theirs: the whole set is withdrawn; for every member whose head is still the event of this set, the same machine publishes the version before it as an answer (or the deletion if there was none), its own bytes go to lost/. A member whose head is another version by now needs nothing.
- A set waits only while a held member is unsettled AND at least one counting member is still a head. A held member is settled when a later version of its machine counts on that path or the head has its bytes. While the set waits, its machine has exactly one open question.
- A machine that applied the whole set before an event arrived late that holds a member KEEPS what it applied: no file is taken back. Until the answer the paths of a waiting set belong to an open question and may differ between machines; after the answer everything is equal, because either answer is a new event for every member that is still a head. New content of another machine on such a path counts by the ordinary rule and replaces the member.
- An answer names the version of the machine it answers (`mine`), so take-theirs also closes a held version that is newer than the head.
- The entry keeps `before`, the last counting version in front of `past`, when `past` holds only held events.
- **What may leave the entry:** a row of `past` or `after` and a content of `contents` leave only once they lie behind the compaction floor, the position every live machine has read and no live machine can still write before. Nothing that can change a verdict arrives behind the floor any more: an event cannot, and a retirement or rejoin record is a line of the journal under the same floor. The numbers 16 and 256 are how much is KEPT behind the floor, not a limit in front of it. The writer keeps this true: before every publication a machine compares its cursors with the floor; if one lies below it, whatever the reason (silent, sync off, retired, never attested, jumped over a gap), it publishes nothing and joins again receive-only. An unreadable floor counts as unknown: nothing is published. So warm and cold end equal without an exception.
- A path keeps a member of a waiting set that its machine already applied, until something newer may be shown; every other path shows the newest counting version that no waiting set brought.
- `contents` keeps the first AND the last hlc per content; the entry with the oldest last hlc drops out beyond 256, so that the choice does not depend on the order of arrival.

## Falls away
Release by age, the receiver ring as a verdict, the exception while rebaselining, and `reassert` as an automatic answer to a held put (nobody has to republish the head any more: everyone holds the same).

## Properties the model checks on random small worlds (2 to 4 machines, up to 8 events, one or two paths, snapshot at any place, also not a prefix of the hlc order)
1. All machines, warm or cold, have the same heads and the same held events once they have the same events, in every arrival order (cold: late events inside the window).
2. Every content that is not the head's and that no later writer had seen has an open question on its machine, or an answer was given there.
3. No old content without `answer` and without `over == H.hlc` ever becomes head.
4. A late event never takes back a head that is not old by the definition above, except in the three accepted cases; the model lists every exception it meets and fails on a fourth kind.
5. If every question is answered in any order and nobody edits, no question is left after finitely many answers, and all machines hold the same.

## Settled on 23 December
Proven by `model.py` with `table.json`: 47 cases, 6266 arrival orders, 4000 random worlds. Changes from here on only with a smallest case that shows a loss or a contradiction. A version may be held for a moment on a machine that has it before the version it was written over; it counts as soon as that arrives, therefore a question is opened only on the machine the version came from.
