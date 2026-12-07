# macOS standalone dashboard qualification

The optimized standalone SHA-256 `f188b70007d4493460a52b8de204b4e4b0d0d3cc0af840ad57ae9aefdc8ee6b0` and optimized public Repo SHA-256 `2d6ecb8b5c54c55af2d0a600612357c2849939c7a53ea4e5e79b510021e4644d` share arm64 macOS Source `706d83b4acab0bc6c99ffc3162c16d932a1f7f9dcdb9486b0cb6c2f45bf76b56` and the same Cargo lock. The standalone release build used the repository-owned capacity grant with one compiler job. The audit executed the standalone through independent headless PTY drivers and used public Repo only as the launched task.

## Local keyboard launch

English and German each opened the launcher, selected the registered tool and observed the output of the real native `tools exec --light python` command. The daemon recorded two distinct task sessions with exit 0. SQLite independently checked the locales, sessions, status and output from the raw receipts. The first run exposed a missing private workspace policy. Staging the policy from the sealed cut cleared the launcher refusal. A retained driver that accepts the tool output marker passed in both languages, then a fresh driver linked against the 706d terminal source independently repeated the two passes. [Fresh driver receipt](🗑️generated/routes/706d-dashboard-sealed-keys-positive/receipt.json)

## Public build help

The exact public Repo binary rendered root, `run` and `capacity run` help in both languages. All six commands exited 0 with the correct English or German usage heading. Their profiles did not enter the retained build runtime. The [native help suite](build-help.md) provides the byte-for-byte catalogue snapshot comparison on the live source. [Exact public check](🗑️generated/routes/706d-dashboard-build-help-check.json)

## Capacity and platform boundaries

The held Graph preflight captured and materialized its real runtime source. Ordinary dependency-image admission required 27,826 MiB and saw 4,286 MiB before the graph task could start. The lightweight public tool provides a task through the same optimized CLI and dashboard. It does not exercise Graph or dependency-image setup.

## Queued keyboard cancellation

The native macOS PTY sent the Stop chord after observing the localized scheduler messages for actual 7,168 MiB requests. Both sessions exited 130 while waiting and their raw daemon logs contain no task body output. The freshly linked Rust PTY repeated both passes. SQLite independently checked the distinct sessions, localized queue evidence and exit status. The initial retained driver waited for a later `[capacity] waiting` format. The replacement accepts the text from the sealed scheduler schema. The sealed public capacity command reached the retained scheduler runtime, as its profile records. [Native PTY receipt](🗑️generated/routes/706d-dashboard-native-keys-queued/receipt.json) · [Rust PTY receipt](🗑️generated/routes/706d-dashboard-sealed-keys-queued/receipt.json)

## Active Stop, reconnect and replay

The fresh driver preserved the versioned daemon endpoint record, disconnected its private socket relay while the actual supervised PID lived, and observed the localized pending Stop message in each language. Reconnecting stopped the original session with exit 130. The probe recorded the intended literal arguments, actual Python parent and child PIDs, and their absence after the delayed sentinel deadline. Two distinct sessions, their raw logs and their terminal receipts matched before stop, while the daemon was offline and after restart with a new daemon PID. The SQLite verifier checked 20 physical inputs and both replayed records. Earlier fixture failures came from a retained driver that wrote a plain endpoint and from reuse of a private relay socket after the first locale. [English and German replay](🗑️generated/routes/706d83b4acab-dashboard-local-tool-result-verify-dec06-relay-clean/replay.json)

## Repeated terminal responsiveness

The same optimized subjects and the verified 11 fixture paths passed all 12 English and all 12 German journeys with 384 retained Fleet workers and 128 real journal records per run. The one-minute load average sampled at run start ranged from 7.87 to 9.81. Timings are p50 and nearest-rank p95 in milliseconds. With 12 observations the p95 equals the observed maximum.

| Metric | English p50 / p95 | German p50 / p95 |
| --- | ---: | ---: |
| First interactive frame | 6.58 / 9.63 | 7.15 / 8.91 |
| First retained Tasks frame | 51.36 / 62.89 | 50.70 / 55.98 |
| First Fleet frame after opening | 17.14 / 19.02 | 17.64 / 19.09 |
| Launch through fixture output and receipt | 149.72 / 185.68 | 145.80 / 153.25 |
| Stop through terminal receipt | 89.45 / 95.89 | 92.07 / 95.92 |

Task and Fleet navigation and opening the launcher stayed within the maintained 125 ms bound. Their largest observation was 25.25 ms. Filtering through the updated exit row is a separate timed sequence whose p95 was 191.73 ms in English and 193.05 ms in German. The repeated journey uses local Fleet records and a local Bun task. [All 24 runs and material digests](🗑️generated/routes/706d-dashboard-fleet-latency.json)

The same Source produced a separate optimized Linux executable that passed bilingual terminal cancellation and restart replay under a real Linux kernel. Windows ConPTY and actual enrolled worker acceptance require separate qualification. [Optimized Linux terminal qualification](dashboard-706d-linux-terminal.md) · [Windows runtime boundary](dashboard-native-windows-verification.md)

[Same-cut Graph and build evidence](dashboard-706d-same-cut-local-journey.md) · [Keyboard and SQLite verifier](verify-dashboard-local-keys.py) · [Private terminal driver build](build-706d-dashboard-relay.py) · [Reconnect verifier](run-dashboard-local-tool-journey.py) · [Latency verifier](verify-dashboard-release-latency.py)
