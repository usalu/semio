# 🌙️ A Mac becomes free: what happens by itself, what needs a hand (31 December 2026, 18:17)

Aim (word of the user, 18:15): the moment a Mac becomes idle it gets work without any session, and gives it back at the first need of its own people. Rank of work: own people, proofs of the mechanisms, checks of the sync for g1-m14, everything else, play last.

## By itself today
| Step | How | How fast |
|---|---|---|
| Senders offer their units | unit cache wrapper, every Cargo build | at once |
| A free machine is lent again | `stay-lent.sh`, one run per machine: g1-m22, g1-m18, g1-m07 | looks every 30 s; 180 s pause after a lend has ended |
| A lend is renewed | `lend-for-units.py`, every 60 s for 4 minutes; ends by itself if the program dies | - |
| A lend ends at own need | second watcher: somebody of the machine waits for 60 s without a break | 60 s + up to 10 s + age of the record (5 to 30 s seen) |
| A carried job ends at own need | `one-watched-job.py`: an own request has waited 120 s | 120 s + 5 s + age of the record |
| The priority proof outlives a restart of the agent | sum of the priority module and its uses (`open-next.py`) | no new proof |
| Queued whole jobs start when nobody waits | `job-queue.py` for g1-m21 and g1-m17, with a pass per job | looks every 20 s, two good readings |

## Still needs a hand
| What | Why | Cure | State |
|---|---|---|---|
| Starting and restarting the scripts | they run on the hub outside the product; gone after a restart of the hub, end after 40 hours | a standing lend, decided by the scheduler at every load report | stage in work: `a-standing-lend-follows-the-machine` |
| 30 s of polling, 180 s of pause | scripts look at files | same stage | in work |
| Own people wait up to a minute before lending stops | limit of the scripts | same stage: nothing new starts as soon as one waits | in work |
| First opening of a machine | word of the coordinating session, on purpose | stays; then once and for good | - |
| First priority proof of a machine | a small carried job with a pass | scheduler could do it once per machine and per sum | later |
| A pass per whole job; "any" uses it for the first try only | safety of marked machines | a queue in the scheduler that waits for a free machine and holds its own right to start | later, after the standing lend |
| A cancelled job can go on computing during a handover | the cancel was dropped with the old agent | `a-cancelled-job-ends-on-a-restarting-worker` | in the running block |
| Inputs of lent units fill small disks | bound was 12 GiB | `a-worker-keeps-few-inputs-on-a-full-disk` | in the running block |
| Unfinished results of a cancelled job are lost | files are collected only at an orderly end | a stage of its own | not begun |

## The three numbers (to measure on a really free Mac)
| Number | Now | How it will be measured |
|---|---|---|
| "free" to the first running unit | not measured; by the table above at worst about 210 s + age of the record | time of the first record without waiters until the first `job` line of the lend |
| Time per small unit besides its own computing | **about 2 to 2.5 s in the median** for a lent unit (inferred from 1,321 units of g1-m22 since 17:40 and a sample on the hub), not the 6 s written before; 0.12 s for a restored one with up to 10 at once (614 units in 76 s, g1-m17, 18:06), 0.29 s one at a time (g1-m10, afternoon) | steps and numbers: `way-of-a-lent-unit-2026-12-31.md`; a stage that records the missing steps and shortens two is in work |
| Second run, all from the cache | **60 to 65 s for 614 units** side by side (up to ten at once), 176 s one at a time: 2.7 to 2.9 times as fast | measured, g1-m17, nobody waiting there, 18:38 to 18:47: the check of `semio-framework-repo-cli`, same source, three runs (many 65 s, one 176 s, many 60 s); 612 or 613 units from the machine's own store, 1 from the fleet's, no unit compiled. glTF could not be repeated, its source was deleted |

## Observed today
- g1-m22 and g1-m17 were lent at 17:40 and took 367 units until 17:50, from six machines; the quarter of an hour before, nobody took any.
- What makes a carried job build side by side is leaving out `--parallelism=1`: `repo cargo` begins with one job token and grows to ten by the observed CPU load. The stage of 17:06 (at most six, two while somebody works there) did not show in the job of 18:06; to be cleared up, because "two while somebody works" must hold for the growth too.
- Correction, 18:46: the 6 s of the way is only explaining text. What decides whether a small unit stays at home is one fixed bound: units that last compiled at home in under 2 s stay (`⏳️unit-wait/🔣️.json`). A shorter way sends no unit more by itself. Of 34,435 small units kept at home at most 3,998 (12 %) had waited 2 s or more. The bound stays until the new `trips` numbers exist.
