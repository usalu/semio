# 👀️ The watchdog looks again (held, 30 December 2026)

Stage `~/.local/share/semio/the-watchdog-looks-again-stage`, sum `68ce6dbe070a3aedaf415accd0f5bc796974b26bba18aae44d197436dbc4f5e6` (6 files). Nothing landed, installed or restarted.

## Open before landing: the version number
The staged program still says `bootVersionV1=57`, so it cannot be installed as it is. 59 and 60 belong to held stages. **Which number does this get, and does it go before or after 59?**

## What changes
- **Last look.** Stack sample, then the beat is read again, then the kill. A newer beat of the same process, at most 30 s old, keeps the daemon, with one line in English and German.
- **A blocked loop had the same fault** and gets the same look: kept when the newer beat shows a lag below the limit (native: or progress).
- **Silence counts only while the start program can write beside the beat.** It writes `.cache/f/boot/watch.json` once a second, never two at once. Not counted: a write of 5 s or more (also while it hangs), a failed write until one succeeds, and a time in which the start program itself did not run.
- **Record.** `loop-blocked-restart.json` is written only when the daemon is ended, right after the kill (before: ahead of the sample). A kept daemon leaves `count`, `streak` and `wallMs` as they were. A daemon that ends by itself during the sample is recorded as before; one stopped on purpose during it is not.
- **Upper limit: 900 s** (`SilencePolicy.silentMaximumMilliseconds`). After that a silent daemon is ended whatever the writes did. Proposed because it equals `readyMs`, the stage's bound for its other long waits, and stays below the 25 minutes of the native stall limit. It is a judgement: how long the volume can stand still has not been measured. An early kill costs a lot (the pause of deletions), a late one little while nothing can be written.

## Unchanged
A dead process, 30 s of silence on a healthy volume, the start limits, the native stall limit.

**Script daemon:** under the installed start program it is watched by the same `launch`, so all of the above applies to it. The watch inside `🛟️supervisor/🟦️.ts` (the supervisor run as a stage of its own) is **not changed**: it still decides, samples and kills, and has no write of its own.

## Measured
On a link mirror, live writes refused by the kernel, scratch `HOME`, stand-in daemons only:

| Run | Result |
|---|---|
| new `🧪️tests/👀️looks-again/🟦️.ts`, live program | exit 1, 0 pass, 10 fail |
| the same, staged program | exit 0, 10 pass |
| `🐍️.py` (independent oracle, `jsonschema`) | exit 0; first run exit 1 on one wrong expected value of the new fixture, corrected |
| `🔁️restart-in-place`, `💧️hydrate`, `📌️last-good`, `📡️boot-channel`, staged | exit 0: 3, 8, 6, 13 pass |

Of the ten red ones, three fail on the behaviour itself in the boot loop (kill although the beat is back, although the lag is gone, although the own write fails). The others fail because the functions or the declared times do not exist.

## Not run
- `🟦️.ts`, `🐕️liveness.ts`, `🧬️native.ts`, `🔬️real-module.ts` (banned list). `🐕️liveness.ts` holds the older silent and blocked cases: run it before landing.
- Typecheck; gate, enrol, dead-recovery and the other entry tests; Windows and Linux.
- A real standstill of the volume. The integration test makes the own write **fail**; a **hanging** write is tested only with an injected port.
- This stage together with another one.

## Inferred
- That the standstill of 30 December made the beat silent (see `old-packs-removed-by-a-restart-2026-12-30.md`).
- That the start program's small write stands still under a whole-folder clone like any other write.

## Against it
- A sync that is really dead while the volume or the write is stuck stays up to 15 minutes instead of 30 s. The same with a full disk, where every write fails.
- The own write is asynchronous and shares the runtime's few file threads. Store reads that hang can delay it, and then silence is excused although the volume is fine.
- A small write in the folder can succeed while the sync is stuck on something else (for example one large file). Then nothing changes against today.
- If the start program dies between sample and record, that end is not counted.
- It does not cure the lost pause: any justified restart of the installed sync still loses it.
- One more small write per second on every machine.

## Other stages
| Stage | Against this one |
|---|---|
| `entry-guard-stage` (59) | same 4 files; program, schema, oracle merge without conflict; `🟨️.d.mts` one conflict (line `EntryLimitsV1`: keep its `stallMs` and the two new fields) |
| `mesh-41-2-CHECK-ONLY-stage` and its four `-aside` copies | carry 59, same result; never to land |
| `promote-hold-stage` (58) | program and types merge without conflict |
| `WAY-BACK-from-the-new-start-program-stage` (60) | merges as text, but it is the old program: landed, it removes this change. Make it anew afterwards |
| `way-back-60-LAND-ONLY-AFTER-59-stage` | the same, bases are not live's |
| `admission-width`, `rebaseline-fix`, `m03-lost-27-december-rescue` | hold the program without a readable base: not merge-tested |

Suggested order: after `entry-guard-stage` and `promote-hold-stage`, joined by hand on top of them, with the next number.

## The `liveness` test before a landing (plan, nothing run; 30 December, 21:00)
- **Why it is banned:** it starts the entry program with the real home folder (list of banned tests, row 17). It is allowed only with a scratch `HOME` inside the proven closed box (`trial-59-41/box.sh`).
- **Why it is needed:** it holds the older cases of this watch: a daemon with a blocked loop is ended, the next start gets the doubled limit, several ends in a row are recorded. This change must not break them.
- **When:** only after the user's yes to the start program, on the word of the main session, alone on the hub, after 58 and 59 are joined in, because the text that is tested must be the one that lands.
- **How:**
  1. A copy of the joined text laid with `gentle-copy.py`.
  2. The box with scratch `HOME`, no network, no `launchctl`, writes only in its scratch folder. First its own proof that these are refused; without that nothing starts.
  3. Before and after: process number of the hub's sync, list of its services, the age of its beat file. Any difference ends the run.
  4. First on live's text (which cases are red there already?), then on the new one. Only a case that is green on live and red here speaks against the change.
- **What to look at:** the test's stand-in for a blocked daemon goes on reporting the block, so the second look must still end it (expected by reading, not run).

## For the user: why this change
On the evening of 30 December the hub's sync was ended twice (20:19 and 20:23), although at least the second time it was already working again. The restarts let 96 deletions out that were waiting for a decision, 15 old git packs among them; two Macs were without a complete git history for about ten minutes. With this change the start program looks again before it ends the sync.
