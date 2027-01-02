# Why three Macs stand on "hold" nearly all day, and why calls wait there for hours (1 January 2027, 18:30 to 18:40)

Reading only: published records, the metrics history of the Macs (7 days), the pages of worker-readiness, and a replay of today's queues with the real decision function. Nothing was changed or restarted.

## 1. What sets the hold
| Mac | Since when | Trigger the warden names (about 18:33) | Swap | `fseventsd`, whole | of it in memory |
|---|---|---|---|---|---|
| m15 | 31 Dec midday (pressure 85 % of the time, today 99 %) | pressure | 14.5 GB | **20.5 GB** | 3.1 |
| m16 | 31 Dec midday (84 %, today 97 %) | swap-churn, or pressure | 8.2 | **14.3** | 2.2 |
| m21 | today midday (81 %) | swap-ceiling | 32.3 | 4.7 | 1.3 |
| m07 | today, 43 % of the afternoon | pressure | 4.7 | 9.5 | 2.3 |
| m17 | not on hold at that moment; swap 0.6 to 7.9 GB since 06:00 | none | 7.6 | 12.3 | 4.7 |
| m10, m14, m18 | hardly ever | none | 1.9, 0.7, 2.1 | below 4 | not listed |

**A correction to the numbers used so far:** the list `others` counts only the part of `fseventsd` that lies in memory. The whole, with the compressed and swapped part, is in the field `daemons`, from 4 GB on. So 3,206 MB on m15 is really 20,480. Its swapped part is larger than m15's and m16's whole swap in use, as far as the two counts can be compared. On m15 and m16 it is the main load; on m21 it is the AI app with 152 programs and 8.4 GB, whose swap jumped from 4 to 24 GB today.

## 2. `fseventsd`: what is known and what is not
- **It can recover.** m10 had 23.5 GB and pressure 93 % of the time on 30 December. At 18:58 to 19:01 its swap fell from 17.9 to 1.9 GB and the Mac has been healthy since. Our own programs did not go away then, they grew (35 to 40). What did it is recorded nowhere that I found. A person may have restarted the service; that is a guess.
- **Growth:** m15 15.4 GB (31 Dec 19:33) to 20.5 in 23 hours, m16 12.3 to 14.3. Not since the start of the Mac: m15 had a swap of 0.4 GB as late as 29 December, 20:00.
- **When it begins:** on m16 (30 Dec 17:00), m17 (today 06:00) and m07 (today 06:00) compressed memory jumps in the same hour in which our programs go from 2 to 5 up to 11 to 21, so when sessions begin to work there. On m15 no such step is seen. Healthy Macs have such hours too, so this is an occasion, not a cause.
- **Number of changed files:** all Macs take in the same changes of the sync, m10, m14 and m18 stay small. So that alone is not it. What agents write on each Mac is not published.
- **Ruled out earlier by worker-readiness:** slow rounds of our sync (two of the three large ones had the fastest), our watching roles (started anew six times, nothing shrank), the AI app alone.
- **Not excluded:** the tool servers of the sessions, other programs, and the one stream of the sync itself, which has never been closed while the service was large.
- **Who listens cannot be read without an administrator.** git's own monitor is a striking sign, now as on 29 December: among the large programs only on healthy Macs (now m10 and m18), on none of the five with a large service. It may be a consequence.
- **No way of ours is known to bring the memory back.** The warden tries the restart and macOS refuses it ("refused" in the record).

A time series every two minutes runs until 2 January, 18:00 (`hold-why.py`, outside the repository).

## 3. Why others get past those who wait
On m15, 15:10 to 18:25: 20 grants given, 16 of them to tool servers of sessions (300 MB each), towards the end one every 150 seconds.
- The **native** gate (`repo cargo`, `capacity run`, native `test-rust`) asks the warden and lets nothing in while it holds (`🎫️gate/🚪️selection/🦀️.rs:399`). The **TypeScript** gate does not ask it for tool servers and growth of running builds (the rule lost on 22 December). So on a Mac that always holds, people's calls wait for hours and the servers pass.
- **Second effect, from the replay:** who is held by the warden still counts as admitted to the light lane for everybody behind. On m15 that is the call of 25.6 hours: in the decision it has its yes (1,024 MB), but does not take it. Without it the next would get the lane at once (9.2 h, then the person's 768 MB and the `tooling` 256 MB).
- My first guess, that the rule for heavy requests turns the lane's yes back, was wrong: on these Macs it does not apply.
- Shown by replay and reading. Not seen on a Mac: that exactly these calls are held by the warden.

## 4. Smallest rule, second version (18:38; accepted by the coordinating session with conditions)
**A Mac that was on hold for at least 80 % of the last 30 minutes says no at once to new and waiting requests of persons and batches:** not started, this Mac's memory guard has held for so long, for this reason, and that Mac has room. Exit code 69.
- The first version said "30 minutes without a break". That was wrong: the longest unbroken hold in 200 minutes was 63 minutes on m15, but 19 on m16 and 22 on m21, with gaps of seconds, although they hold 98 and 86 % of the time.
- The warden keeps the time and writes it into its record; no gate needs a clock. Whoever asks again at once gets the same no at once and does not fill the queue.
- The part "who is held does not count in the light lane" is dropped: while the warden holds, a freed lane goes only to those who do not ask it, the tool servers.
- Why a no and not a turn: letting it in would weaken the guard on a Mac that is really short of memory.
- Without a native program: the field, and the no for the preparations at the front door. With one: `repo cargo` and `capacity run`, where most of the long waits are.

**Conditions of the coordinating session:** a no only while the hold stands at that moment; one flag "wait all the same", named in the no; the Mac with room with the complete command that runs it there, or the plain word that this call cannot run elsewhere; never g1-m14, a Mac without jobs, or one above 6 GB compressed; words an agent cannot read as a failed test ("not started, nothing was tested").

**The count decides first:** of the calls that waited more than 30 minutes on a held Mac, how many got room in the end, and after how long? No Mac publishes that and there is no history of it, so it is measured from 18:42 on (`wait-ends.py`, outside the repository, until 2 January, about 16:40).

**The field lies in a file of its own** (`lasting-hold.json` beside the warden's state), not in the state: the installed native `repo` checks that state against its built-in form and would read NO hold at all from one with a new field (`🎫️gate/📖️status/🦀️.rs`, `warden_state`). Stages `the-warden-keeps-how-long-it-holds-1-stage` and `-2-stage`.

## 5. The sign that a Mac is about to go on hold
Compressed memory, not swap. Seven days, nine Macs with 16 GB, 1,476 hours, share of the time under pressure: below 4 GB compressed 0 to 2 %, 4 to 5 GB 6 %, 5 to 6 GB 16 %, 6 to 6.5 GB 45 %, 6.5 to 7 GB 71 %, 7 to 7.5 GB 82 %, above 92 to 99 %. g1-m17 went on hold at 18:37, with 7.6 GB of swap and 6.7 GB compressed.
