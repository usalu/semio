# 🎟️ The place of the tool renewal (proposal, 30 December 2026)

Asked for by the main session; **agreed by worker-readiness at 22:07**, with two additions (points 4 and 5). By reading; nothing built, nothing tried.

**The question.** The renewal of the tools gives up after a while and queues again. Should it keep the time of its first try, so that it does not lose its turn?

**The answer.** It can, with a few lines, and it is right to do. **But it would not have helped g1-m15 tonight.** There the renewal does not lose its turn, it finds no memory.

## What holds today (read)

- The renewal asks with the priority `tooling`. That class carries `outranksLine: true`: it stands before the ordinary line already (`🌡️host-capacity/🧬️schema/🔣️.json:147`).
- It asks in steps: its full size, then one smaller section, then it gives up (`SEMIO_PUBLICATION_DEFERRED`) and is asked again later (`🏛️sealed/🔁️promoter/🎟️capacity/🟦️.ts`, `degradingV1`). Each try is a new request with a new time.
- The gate knows a request that queues at an earlier time: `queuedSinceMs`, at most 3 hours back (`🎫️gate/🟦️.ts:466` and `:499`). The promoter does not use it.

## What a new time costs

Within its class, and for the rules that begin after 5 minutes of waiting (`agingMilliseconds`, `headOfLineMilliseconds`), every try begins at zero. On m03 two renewals waited at the same time, so the order inside the class is not only theory.

## The rule

1. The first try of a renewal writes its time beside the promoter's own stops, together with the digest it wants to publish.
2. Every later try for tools that are still behind passes that time as `queuedSinceMs`.
3. A finished renewal, or one that finds nothing to do, removes the entry. A newer wish does NOT set the time back: the machine has been behind since the first one.
4. A refusal of the CONTENT (not of memory) leaves the time as it is, so that a machine like g1-m20 does not begin at zero after its cure (wish of worker-readiness).
5. An entry from before the last successful renewal is ignored, in case a crash left it lying (wish of worker-readiness).
6. The gate's own bound of 3 hours stays. No new place, no new priority, no memory kept free.

**Test:** a renewal that gives up twice and asks a third time stands before a renewal that came after its first try. Red today. A finished one leaves no entry; an entry older than the last successful renewal is ignored; a refusal of the content keeps the time; a clock that was set back does not give an earlier time than the bound.

**Risk:** small. If the entry is damaged or in the future it is ignored, which is today's behaviour.

## What m15 needs instead

At 21:41 nothing could be granted there: 3,595 MB free, floor 2,457, 989 wanted. Eight resident services book 2.8 GB, about 11 GB are used by programs outside our bookings. Possible cures, none of them this rule:
- fewer or smaller resident services (light front, or question 5f: is the server `semio` needed at all);
- the renewal in smaller sections: 989 MB is already less than its full size, how small a section can be is not known;
- g1-m20 is explained and is another matter (worker-readiness, 22:07): its renewal is refused by its content; cure `the-site-packer-is-declared-stage`.
- At 22:06 nothing could be granted on m15, 14 calls waited for 23,679 MB together. It also writes no received file since 20:36, because it still copies the new git pack; landings reach it from about half past midnight on (inferred by worker-readiness).

**How much it matters:** worker-readiness has seen no renewals that lose their turn to each other or time out just before memory comes free, and has not searched for it either. So the rule is tidiness, not a cure.

**Proposal:** build the rule (small, clean, helps where two renewals or long waits meet), but do not expect it to bring m15 up to date.
