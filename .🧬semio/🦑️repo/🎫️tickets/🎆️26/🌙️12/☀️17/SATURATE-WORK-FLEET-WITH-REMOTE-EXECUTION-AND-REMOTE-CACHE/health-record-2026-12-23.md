# 🩺️ Health record: two stages (2026-12-23)

## Results
Both stages are written and their focused tests pass in a scratch overlay. Nothing is landed. The Rust parts are not compiled.

| Order | Stage | Content |
|---|---|---|
| 1 | `~/.local/share/semio/health-refused-stage` | `repo fleet status` finding `daemon-restart-refused` (en, de, with the sudoers step); warden restart judged by effect |
| 2 | `~/.local/share/semio/health-record-stage` (`after` stage 1) | health record `machine-health.json` per machine, bounded history, finding `machine-health` |

Stage 2's bases are stage 1's results, so it applies cleanly once stage 1 has landed and is stale before that.

## What changes in behavior
- The warden restarts only `fseventsd` and `mds_stores` (the two the sudoers line names), and only when the footprint is at least 4096 MB **and** hurts: memory pressure not normal, swap at least 50 % of RAM, compressor at least 40 % of RAM, or growth of at least 500 MB/h over 30 min. The cold 14 GB `mds_stores` of the hub is left alone. `mds` and `mdworker_shared` are only reported.
- Every 5 min the warden reads `top`, `ps` and `df`: footprint, resident, compressed, uptime and growth of the system daemons and of our processes, stopped and zombie counts, free disk, swap, pressure. The worker mirrors record and refusals to `<store>/v1/origins/<origin>/`.
- History: `machine-health.jsonl` in the warden directory, newest 2016 samples (7 days, trimmed at 2100).
- Limits and actions are in the schema of `🌡️host-capacity/🩺️machine-health`. The alert text is built on the worker, so changing an action needs only TypeScript.
- Records older than 900 s are ignored. Silent machines already have findings (`workers-missing`, `worker-offline-*`, `worker-silent`); no change.

## Files
- Stage 1: `🩻️system-daemons` (source, schema, tests, oracle, fixtures), warden loop, ready mirror, fleet status (TS, schema, runtime subset, TS reader, Rust memory reader, Rust findings, Python oracle), new test `🚢️fleet-status/🧪️tests/🔐️daemon-refused/`.
- Stage 2: new `🌡️host-capacity/🩺️machine-health/`, warden loop, ready mirror, the same fleet status files, new test `🚢️fleet-status/🧪️tests/🩺️machine-health/`.

## Tests run (one file at a time)
- machine-health 5/5 (Ajv, Python oracle, live read on this Mac), system-daemons 8/8 (stage 1), warden-loop system daemons 3/3, grants mirror 2/2, daemon-refused 1/1, fleet machine-health 1/1, runtime subset 6/6.
- `🚢️fleet-status/🧪️tests/🟦️.ts`: the same pass and fail lines as on the live tree (6 tests fail there too; `worker-cache-refused-retired` is never produced by the seeded generator).

## Unverified
- **Rust** (`📥️readers/🛡️memory/🦀️.rs`, `🧮️aggregate/🔎️findings/🦀️.rs`): not compiled, no Rust test. The hub renders `repo fleet status` natively, so both findings appear only with a `repo` binary built after landing. Workers publish as soon as the TypeScript lands.
- No `land check`. Ticket quick check: 0 new errors for stage 1 alone and for both stages combined (staged files only, not their importers). Stage 2 alone against live fails until stage 1 has landed. The tests were not rerun after the type-only fix in the reader.
- Suites tables: no new rows needed, the trees `🚢️fleet-status` (build) and `🏗️build/🌡️host-capacity` (process) already cover the new test files.
- The full readiness test file and the other warden tests were not run.
- `kill -TERM` actions assume the service is supervised and starts again; not tried.
- Linux and Windows publish no health record (the policy is `darwin` only). This falls short of the cross-platform rule.
- No 24 h / 7 d soak report yet; the history it needs is kept.
- Process patterns were checked against the processes running on the hub only.

## Added to stage 2 afterwards
- External alerts: `<warden directory>/external-alerts/*.json` (schema `External`, extra `ways` field allowed), fresh for 900 s, at most 16 files, 64 KiB each, 32 alerts.
- Restart reason: `restart` in the record, collected once per boot and cached in `machine-restart.json`. Alert for 24 h only when unclean (panic report, or a shutdown cause other than 5); otherwise `clean` or `unknown`.
- On the hub, `last` lists no shutdown records and `log show` showed no shutdown cause for the boot of 16 Dec, so the verdict there is `unknown`. A restart like g1-m07's would raise an alert only with a panic report or a logged cause; its test case uses synthetic evidence.
- machine-health tests 8/8 in a scratch overlay, live restart read 6 s. The quick check was not run after these two additions: a `repo land` (`cache-hits/stage-evening`) was still running after 65 min.

## Update 2026-12-24
- Both stages rebased on live `sidecar/🚦️ready`. Together: machine-health 9/9, system-daemons 8/8, fleet machine-health 1/1, daemon-refused 1/1, quick check 0 errors. Handed to the landing session. Stage 2 cannot be tested alone before stage 1 is live.
- The quick check left open above (after external alerts and restart reason) is now done.

## Layout for the soak report
- Schema: `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🩺️machine-health/🧬️schema/🔣️.json` (`Policy`, `Record`, `Sample`, `Process`, `Alert`, `Restart`, `External`).
- Warden directory: `~/Library/Caches/semio/host-capacity/warden/` (`machine-health.json` latest `Record`, `machine-health.jsonl` one `Sample` per 5 min, `machine-restart.json`, `external-alerts/*.json`).
- `Sample`: `{atMs, processes: [[key, pid, footprintMB, residentMB, compressedMB]], stopped, zombies, diskFreeMegabytes, swapUsedMegabytes}`. No pressure, compressor total, uptime, restart or alerts in the history.
- Fleet store: `<store>/v1/origins/<origin>/machine-health.json`, latest `Record` only; the history stays on each machine.
