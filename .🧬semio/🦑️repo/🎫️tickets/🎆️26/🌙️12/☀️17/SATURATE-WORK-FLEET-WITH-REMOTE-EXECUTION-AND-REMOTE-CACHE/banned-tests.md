# Test files nobody starts (every machine, every way of starting)

Only the main session changes this list. Look here before every run with a list of tests. State: 29 December 2026, 01:27.

| Test file | Why | Allowed when |
|---|---|---|
| `🚢️fleet-status/🧪️tests/🟦️.ts` | emptied the live cache index on 26 Dec; repaired, supervised run 53 of 53 | hub: free, plain `repo test-file` too (supervised 28 December, live stores unchanged), as soon as the runner's lists are changed; workers: still banned until one supervised run on one worker |
| `📦️budget/🧪️tests/host-independent-fit.test.ts` | wrote live state; repaired, supervised run 1 of 1 | hub: free, but only through `repo stage test`; workers and plain `repo test-file`: still banned |
| `🛰️remote-operation/🧪️tests/🔒️lock/lock.test.ts` | wrote live state; repaired, supervised run 15 of 15 | hub: free, but only through `repo stage test`; workers and plain `repo test-file`: still banned |
| `🔒️lock/🧪️tests/🔐️custody/🟦️.test.ts` | wrote live state; repaired, supervised run 2 of 2 | hub: free, plain `repo test-file` too (supervised 28 December, live stores unchanged), as soon as the runner's lists are changed; workers: still banned until one supervised run on one worker |
| `🌐️remote-cache/🛰️fleet/🧪️tests` | care: talks to the live cache | after asking |
| `🕸️mesh/🚨️emergency/🧪️tests/🟦️.ts` | real `tmutil thinlocalsnapshots` in texts before 19:44 | one supervised run by lean-builds on live's text |
| `🕸️mesh/🧹️build-outputs/🧪️tests/🟦️.ts` | real `tmutil thinlocalsnapshots` in texts before 27 Dec 19:44; repaired, supervised run 10 green, 1 skipped on purpose | hub: free through `repo stage test`, the skipped case stays skipped; workers: still banned |
| `🕸️mesh/🧪️tests/🟦️.ts` | real `tmutil`, foreign `fleet-upload` processes and real `launchctl` in older texts; run on the hub 29 December 01:06: 57 green, 2 skipped, mesh service unchanged | hub: free through `repo stage test`, the skipped cases stay skipped; workers: banned until `kernel-guard-stage` (live since 29 December 01:26) has arrived there and one supervised run |
| `🤝️shared-worktree/🗺️topology/🧪️tests/🛠️service/🟦️.ts` | loads real background services | only with `SEMIO_REAL_LAUNCHD_TESTS=0` |
| `🏡️resident/🧪️tests/🔭️all-generations/🟦️.ts` | live's text hands on the real `HOME`: its stop case can delete every `tech.semio.repo.service.*.plist` in the real `service-jobs` folder; only an unrelated red error stops it before that line | after `resident-tests-own-environment-stage`; copy of the folder: `~/.local/share/semio/service-jobs-copy-2026-12-28` |
| `🔁️replica/🥾️entry/🧪️tests`: `🟦️.ts`, `🐕️liveness.ts`, `🧬️native.ts`, `🔬️real-module.ts` | start the entry program with the real home folder | only with a scratch `HOME` inside the proven sandbox (`trial-59-41/box.sh`) |
| `🧾️ledger/🧪️tests/🔮️sqlite/🟦️.ts` | line 36 collects the REAL `~/.l` (`dryRun:false`); harmless so far only because its clock says 1970 | after `tests-keep-out-of-home-stage` |
| `🧹️cache-gc/🪣️stage-sweep/🧪️tests/🟦️.ts` | line 87 collects the REAL `~/.l`, but only four-hex snapshot folders by the normal rules | the same, or when read as harmless |
| `🧹️cache-gc/🧪️tests/🎭️stage-overlays/🟦️.ts` | lines 29 and 126, suspected of the same; being read | the same |
| `🧹️cache-gc/🧪️tests/🟦️.ts` | line 262: collects the REAL `~/.l` with the real clock (`dryRun:false`, unknown entries after 7 days). MORE DANGEROUS than the ones above | after `tests-keep-out-of-home-stage` |

Naming a FOLDER, a suite or a pattern that contains a banned file starts it too: check the files that really run, not only the names you give.

Also: nobody starts `repo run` on the hub, and nobody loads an entry program of replica, mesh, launcher or sidecars for a check.

Careful: `repo test-file` can hand a test to a worker by itself. For a file that is banned on workers set `SEMIO_TEST_FILE_OFFLOAD=never`. Check a run script against this list with `check-banned.py` in the ticket FAST-LANDINGS-AND-TESTS.

Never on a running service of ours or of others: `heap`, `vmmap`, `sample`, `leaks`, `lldb`, `spindump`, `dtrace`. They freeze it, and its watchdog ends it (hub, 28 Dec 02:17). Measure on copies.
