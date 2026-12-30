# Memory warden: source list, handover, double claim (23 December 2026)

Status: patch `warden-double-claim.patch` tested on a copy, **not applied**. It needs an explicit go.

## 1. The running warden cannot replace itself (most serious)

- The source list in `🛡️warden/🧬️schema/🔣️.json` names three files that do not exist: `📓️alarms/🟦️.ts`, `🗂️directory-count/🟦️.ts`, `🔖️identity/🐧️linux/🟦️.ts`. The code digest therefore fails.
- Effect: the running warden (pid 35323, started 20 December) never notices new code. A warden that ends would, from the code, not be started again; two "ensure" tests fail on the live files for this reason.
- Origin: the entries came on 21 December at 19:54 (commit f7277870b18d). No commit and no cache I searched contains the files. The alarm code is still inside `🔁️loop/🟦️.ts`, so they look like planned extractions whose code never arrived. Whether it was lost or never finished is not known.
- Nothing imports them. Patch: the entries are removed.

## 2. One tree charged twice

- The warden books a growth claim for a process that exceeds its run's grant, although the grant's own row already measures the whole tree.
- Patch: no growth claim below a grant whose heartbeat measures its whole tree. Services keep their claims.

## 3. `🛡️grant-covers-life` did not load

- It imports `wardenAdoptionDispositionV1`, which no commit ever contained. Patch: written to the test's own vectors, and used by the claim itself.
- Once it loaded, the suite showed one more fault: an explicit grant did not replace the warden's claim for the same process, because the two start times are read with different precision. Patch in `🎫️gate/📖️status/🟦️.ts`.

## Tests on the copy

| Check | Live files | Patched |
|---|---|---|
| Main file, 86 tests (limit 40 s) | not run with this limit; 5 fail at 5 s | 86 pass |
| 50 further warden files | `🧬️sources` and `🛡️grant-covers-life` fail | all pass |
| `accounted-grants`, one schema test of the gate | fail | fail the same way |
| Type check of warden and two tests | 22 errors | 21 errors, none new |

The further files ran before the last change to the gate's status file; `🛡️grant-covers-life`, the main file and the gate's tests ran after it.

## Handover test

Own directory, two real warden processes, no signals sent. Process sizes were simulated.

| Case | Result |
|---|---|
| Old warden with a running grant and claims is replaced | new one in charge after 3.4 s |
| Protection without a gap | no state report for at most 1.3 s at the change, 4.1 s once shortly after |
| Bookings during the change | the lone process had no booking for about 0.3 s |
| The double claim | dropped, not booked again |
| A process outside any grant | booked again |
| A process that detaches from its granted parent | booked within 0.2 s |

The three earlier failures came from the test itself: an ended parent was not cleaned up, and two runs shared one directory.

Not tested: the real warden's own change. It runs code of 20 December; the test started from the live files with a corrected list.

## Applying it

1. No build is running. Note pid and code from `~/Library/Caches/semio/host-capacity/warden/state.json`.
2. `patch -p1 < warden-double-claim.patch` in the checkout. All files must change together.
3. The running warden should notice the readable list within about a minute and hand over by itself.
4. Check: `state.json` shows a new pid and code, `atMs` keeps moving, `handover-status.json` says "released".
5. If the old one stays: leave it running and change nothing by hand. It keeps protecting with its old code.
6. Then promote the sealed commands under the usual conditions.

Way back: `patch -R -p1` with the same file. That restores the faulty list too, so the new warden would keep running with the new code.
