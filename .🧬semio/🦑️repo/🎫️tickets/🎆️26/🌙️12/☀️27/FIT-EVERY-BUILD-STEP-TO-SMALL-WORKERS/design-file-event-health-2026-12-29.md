# 🩺 Every machine checks its own file event service (design, 29 December, 16:45)

**In short:** every 5 minutes each Mac writes 20 small files into a folder of its own and counts how many are reported back. If some are missing twice in a row, the service is ill: our journal is not used there, the status shows it, and the memory guard restarts the service if it is allowed to. Nothing is built yet.

**Kurz auf Deutsch:** Jeder Mac schreibt alle 5 Minuten 20 kleine Dateien und zählt, wie viele gemeldet werden. Fehlen zweimal hintereinander welche, gilt der Dienst als krank: Das Journal wird dort nicht benutzt, der Status zeigt es, und der Speicherwächter startet den Dienst neu, wenn er darf.

## Why (measured today)
| | Lost | Answer time | Size of `fseventsd` |
|---|---|---|---|
| g1-m21, healthy | 0 of 240 | 8 to 11 ms, slowest 19 ms | 7 MB in memory |
| hub | 99 of 240 | 1.3 to 2.7 s, slowest 105 s | 21.5 GB |
| g1-m10 | 237 of 240 | 16 s | 19.5 GB |

The gap between healthy and ill is wide, so a simple rule is enough.

## What exists and why it is not enough (read in the code)
| Part | What it does | What it misses |
|---|---|---|
| Watch canary (`💓️watch-liveness`) | one file every 15 s; two misses in a row: all watches of the program subscribe again | asks one program at a time, tells nobody else, then starts trusting from zero |
| Journal (`deafProbe…`) | one file every 60 s; two misses in a row: the journal stops as "deaf" | the next start is trusted again |
| Memory guard (`🩻️system-daemons`) | every 5 min, restarts a service above 4 GB if permitted, at most once an hour | looks at size only |

They find a service that is DEAF. The hub loses about 4 of 10. If losses fell at random, two in a row would come only about every 8th probe, and in between everything counts as good. (Inferred; real losses may come in runs.)

## The check
1. The memory guard does it, together with its reading of the sizes every 5 minutes. No new service, no listener that stays open: it opens one watch on a fresh folder, waits 1.5 s, writes 20 files 50 ms apart, waits at most 5 s, closes the watch and deletes the folder. This is the same pattern as today's measurement.
2. The folder lies on the same volume as the checkout, outside the repository.
3. All 20 reported: a good round. Anything missing: a second round one minute later.

| State | Reached when | Meaning |
|---|---|---|
| unknown | at start, or the last round is older than 15 minutes | not trusted |
| good | 3 good rounds in a row | may be trusted |
| ill | 2 rounds in a row with something missing | not trusted |

One bad round alone changes good to unknown, not to ill: a machine may be out of breath for a moment.

## Who uses the answer
One small file per machine, `file-event-health.json`: state, since when, last round (written, reported, slowest), restarts today.

1. **Journal:** answers only on "good". Otherwise it refuses with a reason of its own (`event-service`), and the caller walks the tree as it does today.
2. **Status:** a line per machine, EN and DE: "File events: ill since 14:10, 8 of 20 lost" / "Dateiereignisse: krank seit 14:10, 8 von 20 verloren".
3. **Memory guard:** restarts on "ill" OR above 4 GB, with the same permission and the same pause of one hour. If two restarts on one day do not lead back to "good", it stops trying and reports that.
4. **Recording:** size and loss side by side for each machine. That shows for the first time whether losses begin before or after the service grows, and which day it starts.

## What it does NOT give
- **No proof for the time between two rounds.** A service that falls ill just after a good round is noticed after 5 to 10 minutes. Answers of the journal in that time may have been wrong. So "good" is enough for hints (what to look at first), NOT for proofs: landings, stage tests and the seal keep walking the tree.
- It does not name the program that causes the illness.
- Without the permission line of the user the guard still only reports.
- Whether a restart cures the service has not been shown yet; the try on g1-m10 comes first.

## Cost
Estimated, to be measured before it lands: about 8 s every 5 minutes, almost all of it waiting; 20 files written and deleted; no reading of the repository. For the landing: memory of the guard before and after, and the list of what it opens (one folder, one watch, both closed after each round).

## Steps, each a stage of its own
| Step | Content | Proof |
|---|---|---|
| 1 | The rule alone: rounds in, state out. Schema first, texts EN and DE | shared cases; the same answers from a second program in Python; cases from today's three machines |
| 2 | The guard runs the check and writes the file; nobody uses it yet | g1-m21 says good; hub and g1-m10 say ill |
| 3 | Status line and recording | shown for all machines |
| 4 | Journal refuses unless "good" | a made-up service that loses 4 of 10 is refused; one that loses nothing answers |
| 5 | Restart on "ill" | only after the hand try on g1-m10 has helped and the user has given the permission line |

Turning the journal on again as the normal way is NOT part of this. That needs some days of records from step 3 and a decision of its own.
On Linux and Windows the check is the same with their own watches; steps 2 and 5 begin with macOS, where the illness is.
