# What took 3.5 GB of free memory from each small Mac?

2 January 2027, 09:40, lean-builds. Read from what the Macs publish; nothing was touched on them.

**In short:** macOS' file-event service `fseventsd` is the only large item that is clearly new since 28 December. Next come the AI app with its programs, and our sync. Waiting calls of ours are a fourth, in bursts.

## The fall
| Mac | Free 18-24 Dec | 26-27 Dec | 30 Dec - 1 Jan | Change |
|---|---|---|---|---|
| g1-m15 | 7.1 GB | 4.9 | 3.9 | -3.2 |
| g1-m16 | 7.1 | 6.2 | 4.3 | -2.8 |
| g1-m10 | 7.5 | 5.4 | 4.9 | -2.6 |
| g1-m21 | 6.8 | 5.3 | 4.6 | -2.1 |
| g1-m07 | 7.2 | 5.3 | 5.3 | -1.9 |
| g1-m18 | 7.1 | 5.9 | 5.3 | -1.9 |
| g1-m17 | 7.5 | 5.5 | 5.7 | -1.8 |
| **g1-m14** | 7.0 | 6.4 | 7.2 | **+0.2** |

Averages; the 3.5 GB are between the best and the worst single day. **g1-m14 is the control:** it has the same sync, but no large `fseventsd`, no such AI app in its records, and none of our jobs. It lost nothing.

## Who holds it now
Middle values, 1 January 18:35 to 2 January 09:35, in MB. The rows do not add up to the loss: part is compressed or in the swap.

| Mac | Free | `fseventsd` in all / in memory | AI app / its programs | Our sync | Swap used |
|---|---|---|---|---|---|
| g1-m15 | 3,486 | 24,576 / 4,131 | 2,300 / 46 | 3,065 | 16,778 |
| g1-m21 | 3,895 | 4,924 / 1,267 | 5,971 / 92 | 2,308 | 3,115 |
| g1-m16 | 4,341 | 15,360 / 4,796 | 1,967 / 42 | 3,162 | 8,002 |
| g1-m18 | 4,486 | below 4,096 / 1,379 | 2,785 / 58 | 4,386 | 2,211 |
| g1-m07 | 4,761 | 11,264 / 5,552 | 2,269 / 53 | 3,348 | 3,207 |
| g1-m17 | 4,956 | 13,312 / 4,968 | 1,265 / 21 | 2,989 | 7,575 |
| g1-m10 | 6,387 | below 4,096 | 1,832 / 42 | 3,509 | 1,067 |
| **g1-m14** | 7,612 | below 4,096 | none | 2,980 | 668 |

At 09:32 on the six Macs still publishing, in MB: our other roles (agent, graph, pool, spool, ready) 590 to 1,180; our guard 130 to 340; tool servers 0 or 1 per Mac, 215 to 436 each; all runs of ours together 80 to 1,319.

## The three largest, and the fourth
| | What is new | Cheapest mend | What it gives back |
|---|---|---|---|
| **1. `fseventsd`** | On 29 December, 06:05, below 120 MB on m07, m15, m16 and m17. On the 30th 12.3 GB on m15 and 9.5 on m16; now 11 to 25 GB on all four | Restart the service. Our guard already tries; macOS refuses without permission | On the hub the user did it on 30 December, 15:01: swap files from 47 to 5 GB, and it holds **14 MB after 2.8 days**. Free memory on a small Mac: about 1.4 to 2 GB, by comparing m07, m16 and m17 with m10 |
| **2. AI app and its programs,** probably also behind 1 | Before 30 December not recorded | It is the user's, so we end nothing. Ours to change: fewer and smaller tool servers per session | When it ended on g1-m07 (01:13): free +0.7 GB, compressed -2.0, swap -1.8, although the sync grew by 1.5 GB at the same time |
| **3. Our sync** | 2.1 to 3.4 GB on 29 December, 2.9 to 4.7 now. It rises by about 1.1 GB and falls again within minutes, most often on m18 and m10 | The new sync program | 1 to 1.3 GB: your figure, not measured by me |
| **4. Our calls that wait for memory** | In bursts: 2.8 and 3.1 GB on 30 December (m17, m21), 5 GB on 1 January (m21) | The clear no after 30 minutes, already on my list | Up to those amounts at such times, nothing on a calm Mac |

**What remains after the new sync:** of 3.5 GB about 2.2 to 2.5. `fseventsd` is the larger part of that on m07, m15, m16 and m17; on m10, m18 and m21 it is the AI app with its programs.

## `fseventsd`: it grows while the AI app works (corrected 09:55)
**Correction.** This page first said the service grew on at the same pace after the app had ended on g1-m07. That was wrong: above 10 GB the record knows only whole gigabytes, and I took one such step for growth.

| Mac | While the app had 40 to 160 programs | Afterwards |
|---|---|---|
| g1-m07 | +1.7 GB in 6.8 h | app gone at 01:13: no step in 8.4 h |
| g1-m17 | +1 GB in 4.6 h | app down to 21 programs: no step in 10.6 h |
| g1-m16 | +2 GB in 7.9 h | no step in 7.4 h; the app fell to 21 programs at some point |
| g1-m15 | +4 GB in 3.6 h | 17 programs by 02:13: no step in 3.7 h, then silent |
| g1-m10, 30 December | 23.5 GB | app gone: 4.2 GB within seconds (worker-readiness) |

- **Without the app:** g1-m14 never grew. The hub has stayed at 14 MB or less since its restart; only the Claude app is open there now.
- **Not proven:** it was also night, so all work went down together. And g1-m10 has the app again and is still small. So the app seems to be needed, but something must come with it.
- **Which part of the app asks is not known.** Our tool server below it contains no listener for files (read in its source); it does not run on the hub at present, so the hub proves nothing about it.

**Tried on the hub and ruled out at that size:** a listener that is suspended (20,000 events); a request for past events, up to 650,000; a request for past events that is then not collected. The service stayed below 15 MB each time.

## The one thing that needs the user
Restarting the service takes an administrator's permission on each Mac. No program of ours can or should give itself that. Prepared on `proposal-file-event-service-heals-itself.md`: **once per Mac,** one line that allows exactly this one command; from then on the guard does it alone.

- **Order:** g1-m16 first, g1-m15 only after half a good hour there, then g1-m17 and g1-m07. The order of the first two, and the look at unsent files before, come from `what-a-restart-of-fseventsd-does-to-the-files-2027-01-01.md`.
- **Not a restart of the whole Mac:** that page warns against it while today's sync program runs.
- **The guard would act at any hour once it is allowed to.** That page asks for a fresh look at unsent files and a pause in the person's work before every restart of the service. So the permission alone is not enough: the guard must first learn to wait for that.

## Which Mac had 4 GB to give most often?
Share of seven days with 4 GB above the 15 % floor:

| g1-m14 | m17 | m20 | m03 | m06 | m02 | m22 | m07 | m11 | m10 | m18 | m08 | m16 | m21 | m15 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 69 % | 26 | 21 | 20 | 18 | 17 | 16 | 15 | 15 | 14 | 14 | 11 | 10 | 6 | 0 |

- **g1-m14 by far,** but the user has closed it to our jobs.
- **Of the others g1-m17,** nearly twice g1-m10; its sync is off, so whether play can run there I do not know.
- **Of the Macs that receive now,** m07, m10 and m18 are equal (14 to 15 %). Moving play among them gains nothing; freeing memory does.

## Not known
- Programs by name before 29 December: nobody recorded them. So about 1.5 GB of the fall, up to 26 December, has no name.
- Mounted images and builds without a booking: not shown as memory in the records.
- From now on `who-holds.py` keeps the largest programs per Mac every 15 minutes until tomorrow afternoon.
