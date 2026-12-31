# While a worker copies a large git pack, it writes no other file (30 December, 21:57)

## Measured
| Worker | Last write of a received file | State of the new pack (9.3 GiB) |
|---|---|---|
| g1-m15 | 20:35:42 | copying |
| g1-m18 | 20:41:01 | copying |
| g1-m07 | 21:22:30 | done at 21:14; the files that were missing came by 21:22 |
| g1-m21 | 21:52:57 | done at 20:42 |
| g1-m16 | 21:49:07 | done; has 1,410 of 1,410 files sent since 19:30 |

- The logs of m15 and m18 agree: their last "Applied" lines are of 20:36 (1,428 files) and 20:41 (507 files). Rounds went on after that.
- No file is lost on m15, m10 and m21: every file whose message was read and that is missing stands in the published waiting list, as far as the list reaches (255 of 255, 125 of 125, 206 of 206). The list is in path order and ends after 256 texts, so it does not cover the product files. On m18 it is full of old git objects and shows nothing; there it is inferred.
- The full text of the 85 missing files looked up for m15 and m18 is in the store.

## Cause (read)
`🔄️engine-refresh/🛬️follow/🦀️.rs`, `follow_within`: the plan of a round is kept for the next one (`follow_plan`). A pack that is only partly copied is put back at the front of the plan (`pinned`). A new plan is made only when the old one is empty. So from the moment the plan has come down to the pack, no file that arrives later is chosen until the pack is whole. The order "files before a missing pack" exists, but is only looked at when a plan is made.
- In the source since the commit of 20 December, 04:04; the installed program is of 21 December. That it contains this text is inferred from the dates; the behaviour fits.
- `next-binary-rounds-stage` does not cure it.

**Why nothing else fits into the round either (22:30, read):** one step of a pack is 256 MiB (`chunkBytes`), and a round has 500 ms for applying. The pack comes first, uses the time up, and the round ends. 9.3 GiB are 37 steps, about one per round.

## When it ended
- g1-m18: pack done at 22:16:42, after 95 minutes; its waiting list fell from 2,383 (22:07) to 954 (22:24). My estimate of half past midnight was wrong for it.
- g1-m15: pack done at 22:35:41, after about two hours.

## Cure for the next sync program
`next-binary-pack-stage` (5 files, on top of `next-binary-rounds-stage`, held): files first as long as the round has time, then exactly one step of the pack. **Not compiled, its Rust test never ran**; change-sets builds it after `next-binary-rounds`. An independent model agrees with the three cases of its vectors.
Seen on the way and not mended: also without a pack, new messages wait until the present plan (up to 65,536 files) is used up.

## Corrected
I had reported that new files arrive on m15 and m18 "newest first" (35 of 36). Wrong: these files lay there before with the same text; none was written.

## Where such a pack comes from, and when the next one (22:12, read and from the hub's logs)
- Git packs nothing by itself here (`gc.auto 0`, `maintenance.auto false`). It was our own `🧱️consolidate`, called once an hour by the hub's relay (`tech.semio.fleet.relay`, running since 16:22:32).
- **A pack of everything (9.3 GiB)** is made when more than 16 kept packs exist, or, looked at once a day and at every start of the relay, when at least 1 GiB of the packs is waste or a `tmp_` rest lies there. Today 17 packs were replaced by one (relay log: "consolidated", count 17). Now there is 1 pack; the hub made about one small pack a day before, so more than two weeks (inferred).
- **A small pack** (so far 19 to 88 MB) is made at 10,000 loose objects, or when the oldest is 24 hours old. Now: 1,639 loose, the oldest of 30 December 16:55. So the next is due on 31 December at about 17:00, earlier only if many commits come.
- Way to switch it off without a git command: the relay's option `--consolidate-minutes=0`. That needs a restart of the relay.

## The new pack was already checked by git before it was put in place
- The same program writes the pack to a staging name, runs `git verify-pack` on it and puts it in place only when that ends with 0 (`🧱️consolidate/🟦️.ts`, since 15 November). The run ended as "consolidated", so this check passed (the log has no line of its own for it).
- The pack's own last 20 bytes, the checksum its index names and its file name are the same: 917a03c9… (read, 22:12).
- What this does not show: that the bytes did not change afterwards. For that it is enough to compute the pack's own SHA-1 once and compare it with those 20 bytes: one reading of 9.3 GiB without unpacking a single object.

**The text the relay ran.** The relay (process 66721, started 30 December 16:22:32, working folder the live tree) loads `🧱️consolidate/🟦️.ts` from there. That file has not changed since 20 December 13:25:26 (both file times), its SHA-256 264cbc8c… is that of the commit of 15 December, and no journal has an event for it after 20 December. So today's text is what ran:
- line 147: `const verified=await new Promise<boolean>(done=>{const child=spawn(executable,["-C",options.worktree,"verify-pack",`${staged}.idx`],…);child.on("error",()=>done(false));child.on("close",code=>done(code===0));});`
- line 148: `if(!verified){await discard(directory,"tmp_consolidate_");return {...base,outcome:"failed",…};}`
- lines 153 and 154, after it: the `.keep` with "semio-consolidated" and the `rename` of pack, rev and idx to their places.
- The check is skipped only with `verify:false`; the relay's call (`⌨️command/🟦️.ts`, `refreshConsolidationV1({worktree,storeRoot,minutes})`) does not pass it. That file is of 28 December.

**The reading on 31 December, 00:45:** `pack-unchanged.py`. Tried on a small pack: intact exit 0; one place changed in the pack or in the index exit 1; `git verify-pack` judges the same three the same way.

## Result of the reading (31 December, 00:45:01 to 00:48:22): bytes unchanged since the pack was checked
```
00:45:03 pack-917a03c9….idx 97473364 bytes, computed 165daf6d1e26976cb00529c0afd560a3d9e9f6fe own last 20 bytes 165daf6d1e26976cb00529c0afd560a3d9e9f6fe EQUAL
00:48:22 pack-917a03c9….pack 9948497255 bytes, computed 917a03c90c16a06938948ecf7364a2ce3fab13ad own last 20 bytes 917a03c90c16a06938948ecf7364a2ce3fab13ad EQUAL
00:48:22 index names this pack: True | seconds 202 | oldest beat 1.9 s | least free 32.7 GiB
```
Exit 0. This is not a new `git verify-pack` of tonight. It says: git checked the pack on 30 December before it was put in place, and these are the same bytes.

## On the list for the relay (ordered by the main session, 22:14)
A full pack never again goes out during the day without a person knowing:
1. It is announced before it is made: size, reason, number of machines that will copy it.
2. It is made only when every machine that takes part has fetched the last one.
3. Test: 17 kept packs and one machine that still copies: nothing is made, the finding names the machine; when it is through, the announcement comes first, then the pack.
