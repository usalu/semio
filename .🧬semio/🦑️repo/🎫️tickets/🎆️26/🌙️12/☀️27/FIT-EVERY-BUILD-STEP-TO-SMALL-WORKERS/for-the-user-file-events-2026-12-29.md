# 🙋️ For your decision: the hub loses file changes, and its event service is overloaded (29 December, 07:00)

**Kurz auf Deutsch:** Auf dem Hub meldet macOS einen Teil der Dateiänderungen nicht, ohne es zu sagen. Der zuständige Dienst `fseventsd` läuft seit zweieinhalb Tagen, braucht dauernd gut einen Kern und 15 GB Speicher (10:51; die früheren 5,5 bis 7,5 GB zählten nur den Teil, der gerade im Speicher lag). **Anleitung für den Neustart: `for-the-user-restart-2026-12-29.md`.** Was wir selbst tun können, ist vorbereitet. Drei Dinge kannst nur du entscheiden: (1) den Dienst oder den ganzen Hub neu starten, (2) die Dateiüberwachung von git im Checkout abschalten (sie wird von unserem eigenen Sync eingeschaltet, also geht das nur mit einem neuen Sync-Programm), (3) die Reparatur unseres eigenen Beobachters landen lassen.

## What we know
- **Changes get lost silently.** Of 60 new files, 21 were never reported; three independent readers missed exactly the same ones, two of them contain no code of ours. It swings between 2 of 75 and 51 of 60. (`file-events-lost-2026-12-29.md`)
- **The service `fseventsd` is busy all the time:** 1.05 to 1.22 cores in each of 60 minutes, 5.5 to 7.5 GB of 32 GB lying in memory, 15 GB in all with the compressed part (10:51). Running since 26 December, 18:22.
- **Why, nobody knows yet.** Three guesses of ours were tested and are wrong: the replays of our watcher (1.08 cores in 49 minutes without a loss, 1.14 in 11 minutes with), its streams of closed folders (all gone at 06:16, nothing fell), one loud folder.
- **g1-m10 is nearly deaf (measured 12:28 to 12:34):** of 240 new files 3 were reported within 15 seconds; whether the rest came later was not measured. Its `fseventsd` is as large as the hub's (16.4 GB, compressed part included). The other 13 reporting workers list no large one. So "large service" and "lost changes" go together on two machines; g1-m21, where it is small, is being tested as the counter-check.
- **What that means for edits made on such a machine:** they should leave late, not get lost. The sync has four ways without file events (read in the code; times from m10's own report): folders written to in the last 6 hours are listed again every 1.5 to 30 seconds, 12 of at most 96 a round; new, deleted and renamed files are found about once a minute; an edit in a file untouched for long after 6 to 7 minutes at worst; a full walk about every 6 minutes. **A weak spot:** it calls its events "alive" when one marker file a minute arrives, so it does not notice that others get lost.
- **The danger:** a test or a build may run on old text and report "passed". This night 35 of 37 stage runs on the hub compared everything themselves; the other two are named to the main session.

## What we do without you
From 18:00 today (if its tests and the price are all right) our tools no longer take "nothing was reported" for "nothing has changed". Until then every proof runs with `SEMIO_REPO_CHANGES=off`.

## 1. Restart the service, or the hub
**Newer and complete, with the steps and the pause of the healers: `for-the-user-restart-2026-12-29.md` (11:00).** What follows is the state of 07:00.

**Nobody knows whether it helps.** It is a cheap try with a clear reading: the losses can be measured before and after in a minute.

| | Only the service | The whole hub |
|---|---|---|
| Command | `sudo killall fseventsd` (macOS starts it again by itself) | restart from the Apple menu |
| Interrupts | file events for all programs for a moment | everything: sync, builds, the cache for all workers, open sessions |
| Better when | you want to know quickly whether it helps | you want a clean state, at a quiet hour |

Order for the service alone:
1. Ask the main session to set the hub's queue to quiet and to land nothing for 15 minutes.
2. Measure: `python3 -I file-events/both.py` in this ticket folder, one minute.
3. The command above, in a terminal, with your password.
4. Measure again, at once and an hour later. Look at memory and processor time in the Activity Monitor.
5. Look whether the sync still answers (`repo fleet status`). It also goes through folders and files by itself and probes its event stream (read in the code), so it should not lose anything; that has not been tried with a restart of the service.
**Way back:** none is needed for the service, it runs again anyway. If the sync should stay silent, the main session restarts the sync. For the whole hub: before it, save what is unsent and let builds end.

## 2. Switch off git's file monitor in our checkout
On the hub it slows git down, because it waits for marker files whose events get lost: `git status` took 16 s without it, 46 s with it once, and once it had not finished after 200 s. It is one line in `.git/config` (`core.fsmonitor=true`).
- **The shortest proof: two files, more than two minutes.** In a scratch folder with two files `git ls-files -s` had not finished after 120 s with the monitor on; with it off the same command took 0 s, twice (hub, 29 December, 08:34 to 08:42; measured by the session for change sets, not by me). So neither the size of our repository nor the load is the reason. It also means that every folder our sync has touched has this setting, scratch copies included. / **Der kürzeste Beleg: zwei Dateien, mehr als zwei Minuten.** Mit Überwachung war der Befehl nach 120 s nicht fertig, ohne sie brauchte er 0 s.
- **Who set it: our own sync, not a person.** It writes the value on every Mac and Windows machine, with a good reason of its time: on a loaded host `git status` went from 27 s down to 7 s. That holds only where no events get lost.
- **So `git config core.fsmonitor false` by hand would not last:** the sync puts its value back when it checks the settings (read in the code, not tried). To switch it off for good, the sync has to change; that is a new sync program, so it needs your yes twice.
- **Without you, already in work:** our own commands leave the monitor out for themselves. For git by hand there is a line that switches it off for one command.
- **Planned by change-sets for the sync version after the next one, if you agree:** the sync no longer writes this value at all, and what stands there stays. The `true` that it wrote on every machine is then taken out once by hand, on your word; no program does that, because it could not tell its own old value from one of a person.
- **Way back:** set `true` by hand; then nothing changes it any more.
- What speaks against it: our source copies before tests ask that monitor too; without it they list everything themselves (read), which may take longer.

## 3. The repair of our own watcher
`watcher-replay-has-a-brake-stage`. It does **not** promise less processor time or memory. It repairs two real faults: after a loss the watcher reads the history again and again, and on macOS streams of closed folders live on.
- 18 of 18 of its own tests are green, among them an invented source with 780 patterns of losses. **Against the real macOS it is not proven:** several tests fail on the hub with the old program as well, because changes get lost there.
- Every machine compiles this small program itself; on the hub that took 8 seconds. That is why it waits for you: with the landing every machine would start a new native program.
- **Way back:** land the old source again, then every machine uses its old program, as long as that is still there, or compiles it once more.

## Beside it: memory of the native sync on the workers
| Machine | Report of | Memory | Available | Swap used | Native sync | fseventsd |
|---|---|---|---|---|---|---|
| g1-m02 | 06:05:34 | 16384 | 6263 | 391 | 2662 | < 106 |
| g1-m03 | 06:05:35 | 16384 | 6120 | 759 | 2487 | < 115 |
| g1-m06 | 06:05:29 | 16384 | 6387 | 641 | 2008 | < 56 |
| g1-m07 | 06:05:31 | 16384 | 7166 | 1126 | 2438 | < 114 |
| g1-m08 | 06:05:28 | 16384 | 7207 | 478 | 3198 | < 66 |
| g1-m10 | 06:05:25 | 16384 | 4521 | 2002 | 3355 | 5753 |
| g1-m11 | 06:05:30 | 16384 | 8389 | 881 | 2051 | < 108 |
| g1-m14 | 06:05:35 | 16384 | 6957 | 333 | 2885 | < 82 |
| g1-m15 | 06:05:32 | 16384 | 4209 | 1626 | 3436 | < 119 |
| g1-m16 | 06:05:34 | 16384 | 6557 | 2191 | 2818 | < 115 |
| g1-m17 | 06:05:35 | 16384 | 8667 | 965 | 2109 | < 85 |
| g1-m18 | 06:05:27 | 16384 | 6883 | 387 | 2422 | < 74 |
| g1-m20 | 06:05:32 | 16384 | 7031 | 693 | 2058 | < 104 |
| g1-m21 | 06:05:36 | 16384 | 5854 | 1800 | 3336 | < 98 |
| g1-m22 | 06:05:24 | 16384 | 5722 | 1624 | 3189 | < 128 |
| g1-server | 06:05:29 | 32768 | 9030 | 2981 | 3416 | 5803 |

MB, from each machine's own report. The values swing: g1-m16 had reported 4,268 ten minutes earlier. "< n" means: not among the five largest foreign programs. change-sets looks at this for the next sync program.
