# 🪙️ The hub's store keeps its own share of the disk (design, 30 December, 05:20)

**In short:** today everything else on the hub's disk may take the store's room, down to nothing. From now on the store holds a share that nobody else can take. The free room it does not use yet is held by a placeholder file; writing an entry shrinks the placeholder by the same amount. The reserve stays as it is.

**Kurz auf Deutsch:** Heute darf alles andere auf der Platte dem Speicher den Platz nehmen, bis nichts übrig ist. Künftig hält der Speicher einen Anteil, den ihm niemand nimmt. Was er davon noch nicht braucht, hält eine Platzhalterdatei frei. Wird ein Eintrag geschrieben, schrumpft sie um denselben Betrag. Die Reserve bleibt unverändert.

*Read in the code and measured; the placeholder tried on a small disk image (below); nothing built.*

## The question of the main session

*Does a landed setting reserve a minimum for the store?* **No.** (`🗄️cas/🌡️partition/🟦️.ts`)

- One rule applies: limit = what the store holds + free room - 28 GiB (`keepFreeBytes`).
- `minimumCapBytes` (1 GiB) is only the lowest value of that limit. Writes into the reserve are refused all the same, so it guarantees nothing.
- `casRoleFloorBytesV1` is called a floor (62 GiB for the hub), but it is cut to the room that is there.

## How large must the share be? (measured, whole fleet, per hour)

Store = median in that hour; offloads that worked; fallbacks to local for `infrastructure`.

| Hour | Store GiB | Offloads | Fallbacks |
|---|---|---|---|
| 29 Dec 14:00 | 15.9 | 97 | 3 |
| 29 Dec 20:00 | 11.8 | 735 | 11 |
| 29 Dec 22:00 | 11.5 | 554 | 176 |
| 30 Dec 00:00 | 7.0 | 621 | 195 |
| 30 Dec 01:00 | 5.0 | 374 | 292 |
| 30 Dec 02:00 | 2.7 | 77 | 674 |
| 30 Dec 03:00 | 2.1 | 9 | 458 |
| 30 Dec 04:00 | 1.1 | 12 | 614 |

- At 2.1 GiB and below remote execution stops (0 to 12 offloads), and fallbacks rise from below 5 GiB on.
- With 5 GiB or more there were 97 to 735 offloads. The 97 came with 15.9 GiB and only 3 fallbacks, so demand was low then, or machines were closed; the store was not the brake.
- **Proposal: 12 GiB.** The work differed from hour to hour, so this is a hint for the size, not a proof.
- More is welcome when there is room: above its share the store behaves as today.

## The rule

> share held = store + placeholder, up to 12 GiB

1. **Growing:** the placeholder grows only from room above the reserve, never into it.
2. **Writing:** a write up to the share takes its bytes from the placeholder. Free room does not change, so the reserve is not touched and the write is admitted even when others have pushed the disk below the reserve.
3. **Clearing:** when the store removes entries inside its share, the placeholder takes the room back.
4. **Emergency:** at the guard's hard mark (15 GiB free) the placeholder is given up first, and one line says so. A Mac without disk is worse than one without cache.
5. **Counted once:** the placeholder counts as the store's own in every sum: limit, bookings, "who fills the disk".

**Why not only "others clean first"?** Tonight there was little to clean. The size ledger lists 71 GiB, but it is stale: of its 26 largest rows I checked the 16 below `.cache`, and 15 folders no longer exist. What filled the disk was at least partly swap (26 GiB), which no collector can take back. A rule that asks others to give way would have come too late.

**Why not a separate volume or image?** Checkouts take files out of the store as clones, which works only on the same volume.

## Others still clean first

Belongs to `design-who-cleans-when-the-disk-is-short` of lean-builds. Its mark becomes:

> soft mark = the larger of 25 GiB and (reserve + 4 GiB + what the store lacks of its share)

So the collectors for the other rebuildable areas start while the store is still short, not at 25 GiB, which is below the point where the store already refuses.

**Rule of the main session (30 December):** the share never starts a plain `repo cache gc` and never the class `leaked-images`; it may only ask for named classes. The plain one lets `.cache/f/lost` expire and may delete lost and held work. The rule of step 1 starts nothing.

**The store must keep answering (main session, 30 December, 05:56):** a worker's sync ends itself when the shared store is stuck for 10 minutes, and on six machines a restart could send old texts over newer ones. So step 2 may neither walk the store in one piece nor leave a gap: small bounded steps, and the cache service hands over as today (the switches measured on 29 December took 30 to 41 s). Step 1 is not loaded by the cache service.

## Open questions

- **Linux and Windows:** the same idea with `fallocate` and its Windows counterpart, not tried. The hub is a Mac and is the only machine with the role.
- **Swap:** the trial used another writer of files. That swap is held off in the same way is inferred, because it takes its room from the same volume group.
- **Calling it: solved (06:15).** Bun reaches `F_PREALLOCATE` through the system library: 10 MB in 2.5 ms, shrunk in 0.2 ms. On Apple silicon the argument has to go onto the stack; the plain call fails. In the stage as `🪙️share/📌️hold`, its tests are green in a scratch copy. The Intel branch has not been run. Open: several writers and processes at once (red test 4), which belongs to step 2.
- **The start.** The share can only be filled when 12 GiB are free above the reserve. Today there are none, so this cures the next time, not tonight.
- **Workers:** role `cache-host` only so far. The same fault exists there in small: with 8 GiB in its store a worker's limit is 5.3 GiB at 20 GiB free and 1.0 GiB at 12 GiB free (computed with the live rule, 228 GiB disk). To do: a lower bound for workers, its size measured first. Until it stands, lean-builds leaves `content-store` out of the unattended clean-up.

## Step 0, tried at 05:16 (`placeholder-trial.py`, APFS images of 200 MB)

| Question | Answer |
|---|---|
| Can room be held without writing it? | yes, 100 MB in 1.2 ms (one run) |
| Can another writer take it? | no, it stopped at a full disk and the placeholder kept its 100 MB |
| Does shrinking give the room back at once? | yes in 5 of 5 runs, 0.1 to 0.7 ms, **if the file's length was set when it was made** |
| And without that? | no: the room came back only after 3.8 s |
| Did the store then write on the full disk? | yes, 35 of 35 MB, in all these runs |

Not tried: a disk of real size under load, many writers at once, swap.

## Red tests, before any code

1. Others fill the disk below the reserve; the store is under its share and has a placeholder: the write is admitted, free room unchanged.
2. The same without a placeholder: refused, as today.
3. The placeholder never grows into the reserve.
4. Two writers at once: together they take no more than the placeholder holds.
5. The cache process dies between shrinking and writing: at the next start store + placeholder is right again.
6. Hard mark reached: the placeholder goes before anything else, once, with one line.
7. A build books room: the store gives way down to its share, not below.
8. Swap grows by 1 GiB: the share is unchanged.

Rules 1 to 5 as a table of cases that a second implementation in Python computes too; tests 1, 5 and 8 also on a small disk image.

## Order

| Step | What | Proposal: who |
|---|---|---|
| 0 | trial: does APFS keep preallocated room? | done on small images |
| 1 | the pure rule with its table | remote-cache-exec |
| 2 | the store uses it | remote-cache-exec |
| 3 | the guard's soft mark follows the store (after 1) | lean-builds |
| 4 | bookings: the lower bound of the store becomes its share | as agreed in the booking design |

Agreed with lean-builds at 05:20: this split. The rule of step 1 and its reader are written (`store-share-rule-stage`, 6 new files), tests queued.
