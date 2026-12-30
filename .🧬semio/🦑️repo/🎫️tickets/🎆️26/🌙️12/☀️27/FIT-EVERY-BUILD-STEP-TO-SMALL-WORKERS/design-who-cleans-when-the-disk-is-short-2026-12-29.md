# 🧹️ Who cleans when the disk is short (design, 29 December, 22:50)

**In short:** the store refuses new entries before the memory guard starts to clean. The guard's number must follow the store's number, never the other way round.

**Kurz auf Deutsch:** Der Speicher verweigert neue Einträge, bevor der Wächter aufräumt. Die Zahl des Wächters muss der Zahl des Speichers folgen, nie umgekehrt.

## The order of the numbers
| Number | Hub today | Where it comes from |
|---|---|---|
| Store refuses writes | 27.8 GiB (3 % of the disk; its size limit also keeps 28 GiB free) | derived from disk size and role |
| Memory guard starts cleaning | 25 GiB | fixed number |
| Memory guard cleans hard | 15 GiB | fixed number |

**Rule:** guard's soft mark = the larger of its own number and the store's floor plus a margin (proposal: 4 GiB, so about 32 GiB on the hub). The store's floor leads because it is derived from the disk and the role. On a worker of 256 GB the store's share is 4 % (about 10 GB), so the 25 GiB stay and nothing changes there.

**What must go with it:** the guard's soft level cleans only `unit-cache`, `cargo-store` and `source-snapshots`, and pauses while memory is short. Moving the number alone would not have removed one run record.

**Already right:** the cache service looks at the volume every few minutes and began before the store refused. It ran the wrong collectors.

## The four other collectors with the dead word `backingFloor`
Each decision on its own. Ages by the top folder only; the real rule also looks inside, so the counts are upper bounds.

| Collector | What it would delete on the hub | Room | Proposal |
|---|---|---|---|
| `task-views` | nothing, the folder does not exist | 0 | switch on |
| `test-scratch` | up to 33 of 38 test folders older than one day (`.cache/scratch`) | 1 MiB in all | switch on, for tidiness |
| `land-overlays` | set-aside `trash-` folders at once; stage overlays without a write for 3 days (up to 65 of 119 `st-agent`), after rescuing files only they hold | little, see below | with fast-landings, whose folders they are |
| `source-snapshots` | quiet snapshot lanes, until the target is reached | not measured | last; rebuilding them costs time |

## What the `trash-` folders really hold
Measured read-only with `private-bytes.py` (bytes no other clone shares), each cut off after 45 seconds:

| Folder | Files seen | Looks like | Really its own |
|---|---|---|---|
| `trash-warm-0-fcc733` | 45,066 | 3,500 MiB | 102 MiB |
| `trash-pool-2-e6927f` | 129,557 | 4,487 MiB | 85 MiB |

So they are almost entirely shared with other copies. Blocks shared only among folders deleted together are not counted, so deleting many at once can free more.

## Addition, 30 December, 00:35: freed room goes to the store, not to the build that needs it
*Measured:* at 00:25 there were 30.0 GiB free after we had removed 0.5 GiB. Ten minutes later 28.1 again. Swap had not grown. The hub's store had: from 4.8 GiB to 7.5 GiB in that time. It may take everything above 28 GiB, so free room always settles there.

*Read:* the store does not know the room a build has booked; I found no place where it asks for the bookings.

**Consequence:** a build that wants more than about 28.3 GiB free finds it only in the minutes right after a removal.

**Proposal:** the store's limit counts booked room as used. A build that books 1 GiB makes the store give way by 1 GiB before it starts. Belongs together with the rule above (the guard's mark follows the store's floor). Needs remote-cache-exec's view, because the store is theirs.

**Confirmed by remote-cache-exec (00:36), who builds it on 30 December.** The limit today is store + free - reserve, so the store may take whatever we free. Three conditions: count only what is booked and not yet written; a booking whose process is gone or that is too old counts for nothing; the store never goes below what its running jobs need (about 2.2 GiB this night) plus the records of listed plans (1 GiB). Red test: "a build books 2 GiB, the store gives way before it starts".

## A small reserve below the floor for the sources of checks (30 December, 03:15, by reading only)
**There is an ordinary place for it, one line:** `🗄️cas/🚦️guard/🟦️.ts`, function `admitting`. The guard already gets told whether a write is *transient*: sources and inputs of a running check carry a lease (header `x-semio-lease`), results do not. Transient writes may already go over the store's size limit, but not into the reserve. Proposal: for them the reserve counts as 512 MB smaller (`intoReserve` compares with `reserve - allowance`); for results it stays as it is. A forerunner exists: very small control writes are let into the reserve there already.

**Why it is safe enough:** the lease ends with the check (at the latest after 30 minutes, one minute of grace), then the room comes back. The allowance is measured against the free room, not per write, so many checks together cannot take more than 512 MB either.

**What to look at before building:** (1) a source of 311 MB arrives in many pieces; each is judged alone, so the last one can still be refused when others wrote meanwhile. (2) The floor of the memory guard (25 GiB) stays far below. (3) It cures the refusal by 40 MB, not the cause; that is the booking rule above. It belongs to remote-cache-exec, who changes the same function's limit on 30 December: one stage, not two.
