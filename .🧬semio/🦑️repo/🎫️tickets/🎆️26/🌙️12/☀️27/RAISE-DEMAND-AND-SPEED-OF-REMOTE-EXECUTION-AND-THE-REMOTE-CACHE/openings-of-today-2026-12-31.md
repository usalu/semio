# 🚪️ Which marks can go today, and in which order (31 December 2026, 14:25)

Figures of 14:21, from each machine's own records. Nothing here opens anything: each opening needs the word of the coordinating session.

## Needed once, for all
1. Live: sandbox stage (steps 2 and 3), priority stage, `an-opening-ends-with-its-watcher`.
2. The hub's scheduler runs the new code (it starts anew by itself for new code; `open-next.py` checks it).
3. `python3 -I open-next.py --look` names for every machine what is still missing (tried 14:22).

## Needed for each machine
- Its agent runs live's code, and the green proof came AFTER that agent's start: `sh prove-lent-work-is-lowered.sh <machine>` (about a minute, one job; send the source anew once before, `--send-only`).
- Then `python3 -I open-next.py <machine>`: checks all limits again, lends the machine for 4 minutes at a time, renewed every minute, with both watchers. If the app or the hub ends, the machine is shut within 4 minutes.

## Order
| | Machine | Free disk, memory | Why here | Before it |
|---|---|---|---|---|
| 1 | g1-m10 | 32.8 GiB, 8.5 GB | live code, red side measured there | proof |
| 2 | g1-m18 | 31.1 GiB, 8.5 GB | live code, 50 units taken this morning within all limits | proof; first units of g1-m10 came back |
| 3 | g1-m07 | 23.2 GiB, 8.3 GB | reason of its mark was memory and slow rounds; now 3.8 s | proof; one calm hour above 5 GB, as its mark says, measured before the opening |
| 4 | g1-m16 | 20.6 GiB, 5.5 GB, swap 4.5 GB | its mark's condition is above 15 GiB for 15 minutes | proof; those 15 minutes measured; watched closely, its disk fell before |
| 5 | g1-m21 | 84.5 GiB, 6.4 GB | most room of all; for the large jobs first, then units | second lane-image stage, dry run, real run below 32 images; proof |
| 6 | g1-m14 | 37.7 GiB, 7.8 GB | good figures | unsaved folders of its owner below `.cache`: secured first, and shown that no collector takes them |

Between two openings: until the first units of the one before came back and its watcher has reported once (about 10 to 15 minutes).

**g1-m21 has NO mark today.** It is shut only by its 32 images. The moment one is let go it takes units, tests and all, with nobody watching. It needs a mark before the real run of the lane images.

## Not today
| Machine | Reason |
|---|---|
| g1-m11, m17, m20 | cannot seal their tools, so old agent code: neither sandbox nor priority works there |
| g1-m02, m03, m06, m08, m22 | agent runs code other than live's; unsent work; m02, m03, m06 also have 8 to 11 GiB |
| g1-m15 | swap 5.7 GB, 349 files stuck in sending |
| g1-m01, m04, m05, m09, m12, m13, m19 | no record for days: switched off or away. Their marks stop nothing and stay |

g1-m22 is the next candidate after these (36.2 GiB, calm), once its agent runs live's code and its unsent work is secured.

## Class marks (tests, type checks, cargo)
- `class.cargo`: after the priority proof, one real carried job per machine through `one-job-past-a-mark.py` (renderer on g1-m10 first). Off only when three jobs on two machines came back whole and `a-carried-job-takes-its-lane-with-it` is live.
- `class.typecheck`, `class.test-file`: not today. They wait for the fence, its trials, and fifty runs in the shadow.
- The two openings for g1-m16 (tests, type checks) end by themselves at 16:37 and 16:40; I would let them end.
