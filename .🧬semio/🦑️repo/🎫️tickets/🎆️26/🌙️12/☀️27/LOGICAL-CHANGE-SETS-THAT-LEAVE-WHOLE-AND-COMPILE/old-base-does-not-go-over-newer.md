# 🕰️ A change on an old base does not go over newer texts (design, 1 January 2027, 14:05)

Question of fast-landings, direction of the coordinating session. Real case: 13:38:41, g1-m01 93611040 on 213ecfce (09:56), eleven newer versions gone; 27 such sendings in 24 hours. Read in the source of the second program; the trial `stale-base-trial.py` decides what is true.

## What is there already
- **Sender** (`📮️publish`): joins its change with the newer version when its own manifest KNOWS that version. It does not look whether the journals hold one it has not read yet.
- **Receiver** (`🛬️engine-follow`, `stale_writer`): RECOGNISES the case ("its author never saw the version applied here"), writes a line into a local conflict file, and lays the arriving text over the newer one all the same.

## Two mends
| | Sender looks first | Receiver joins |
|---|---|---|
| what | right before sending, the newest entry of this path in the kept journal index; newer than the manifest's: not sent in this round, read first, then joined as today | where `stale_writer` says yes: join base, text here, arriving text; clean: lay and send the joined one; not clean: keep what lies here, arriving one beside it, both authors get the line |
| protects | EVERYBODY, old programs too, against new senders | Macs with the new program, and through the sent joined text all others, against old senders |
| leaves open | two sendings within the same seconds | Macs with today's program, until a joined text comes |
| size | one place, uses the join that exists | the join exists too; new: who sends the joined text |
| risk | a changed file waits one round longer | many Macs sending the same joined text |

**Recommendation: both, the sender first.** It is the smaller one, and it removes the danger that is new (a long queue emptied at once). It belongs INTO THE PROGRAM BEFORE THE FIRST MAC if the trial shows a loss. The receiver second, before the program goes to more Macs.

## Who sends the joined text (receiver)
All compute the same text from the same three, so two sendings are equal and harmless; eighteen are noise. Rule: the Mac whose version would have gone sends it; if nothing has come after 30 seconds, the hub does.

## Protection of today's Macs meanwhile
1. fast-landings' bell (`older-base.py`, `stale`) and `join-stale.py` on the hub: everything passes the hub, and a text joined there reaches all. It is the receiver's mend by hand.
2. The time limit for sending shortens how long a Mac is behind.
3. No Mac with a long queue and unsent changes is started anew without the list.

## Tests
Red today: `stale-base-trial.py` (four pairs of programs, off and slow). In the engine: (a) a journal entry not read yet, own change on the older text: joined, both kept; (b) the same place changed by both: the newer stays, the other beside it, both named; (c) 1,000 such files at once: no newer line goes; (d) no newer entry: sent at once, no more than one question to the store per round; (e) receiver: an old sender, joined text leaves once.

## Also there already, and silent
`dropping_put` beside it recognises the OTHER loss (a base named rightly, but lines of the newer version are missing: item 16, 31 December, 17:17): the version here is kept under `.cache/f/lost`, a local event "dropped-lines" is written, and the arriving text is laid. So both losses are NOTICED on every receiving Mac and told to nobody. The cheapest step of all: these two local events become a line to both authors. `stale_writer` is in today's program of 21 December too.

## The rule that is there: 15 minutes (14:12, found by fast-landings in the journals, read in the source)
`StaleWriterPolicy`, `graceSeconds` 900, in today's program and the second, at the SENDER and at every RECEIVER alike: a sending on a superseded base is held when the newer text is at least 15 minutes older than the sending (by the time of sending). Younger than that it counts as "written at the same time" and is taken WHOLE, without a join. So an emptied queue carries old bases only over texts of the last quarter of an hour. MEND: inside the 15 minutes join instead of take; outside tell the author what was refused.

## Apart for good (fast-landings read nine files of g1-m01, 14:12)
Refused by all others, g1-m01 goes on from its own text: none of the nine has the newer lines of the other author, four were written on since, almost none of its lines stand on live. Reason, by the rule: everybody else judged its sending by a version it had not read; when it reads that version afterwards, its own sending is the later one by time, so it keeps its own and never learns of the refusal.
THIRD PART of the mend, at the sender, afterwards: when a foreign version is read that is OLDER in time than an own sending of the same path, and the own sending did not name it: the others have refused it (15 minutes) or taken it whole. Then join base, own and foreign text, and send the joined one on the newest version; not clean: hold, both on the list, both authors told. This also heals the Macs that stand apart today, once they run the new program.
Test: the state of g1-m01, nine files: after the next round both texts are in one, everywhere.

## Beside Macs with today's program (by reading, 14:33; shown by trial tonight)
New first, old edits the same place: the later one wins everywhere, as today. Old sends on a base 15 minutes old: it keeps its own, all others have the newer (two truths, as today). Old deletes without having read our sent edit: the edit goes. All three are mended only by the receiver's part, which comes before the program goes to more Macs.
