# Repo tooling reds, 24.12 (06:35-07:45)

Stages (not handed over, not landed), under `~/.local/share/semio/`. Verified on copies of the staged test files that import the live modules (pinned bun 1.4.2, on this hub while another landing ran).

## `fleet-status-reds-stage` (rebased on live, 3 files)

The stale base `fleet-status/🧪️tests/🟦️.ts` was merged three-way without conflicts; base/ and stage.json bases updated.

| test | live | stage |
|---|---|---|
| fleet-status `🧪️tests/🟦️.ts` (with the staged `🐍️.py`) | 47 pass, 6 fail | 53 pass, 0 fail |
| checkout-test `🎯️target-platform/🟦️.ts` | 5 pass, 3 fail | 8 pass, 0 fail |

## `repo-tooling-reds-stage` (new, 9 files)

| file (test) | live | stage |
|---|---|---|
| host-capacity `🎫️gate/🧗️ladder/🧪️tests/🟦️.test.ts`: read a fixture shape that never existed | 0/1 | 1/0 |
| `⏳️stage-wait/🧪️tests/stage-wait.test.ts`: refusal text | 0/1 | 1/0 |
| unit-cache `💾️store/🧪️tests/🗺️roots/🟦️.ts`: key "kkk..." is refused by the hex key schema | 5/1 | 6/0 |
| unit-cache `📸️snapshot-roots/🟦️.ts`: retired directory `s`, plain checkout given the live workspace | 5/1 | 6/0 |
| unit-cache `🪢️wedge/🟦️.ts`: lost-claim text | 9/1 | 10/0 |
| unit-cache `🏖️scratch/🧪️tests/🟦️.ts`: clean builds dropped the pinned toolchain (red on workers without a default) | 7/5 without a rustup default | 12/0 with and without |
| uploader `🧪️tests/🟦️.ts`, the one case: cwd is the executable filesystem root now | 0/1 | 1/0 |
| process `🗂️suites/🔣️.json` + `📋️project.json`: 10 unrouted test files in 8 new suites; 3 suites had no project target | unrouted 10, no target 3, replayable 2 | 0, 0, 0 (checked with the coverage and platform functions, not by running the two test files) |

No claim and no other `stage.json` covered these files.

## Still red (not staged)

| test | symptom | owner area |
|---|---|---|
| process `🗂️suites/🖥️platforms/🧪️tests` | evidence case: caching table routes two files that do not exist; CI policy requires `process/native-directory-observation`, which the suite table lacks (the project target exists) | caching route table; native storage |
| caching `🗂️suites/🧪️tests` (2 fails) | 5 unrouted files; routes `🚪️ingress/⚙️configuration/🧪️tests/🪜️steps` and `🧹️gc/🛟️ballast` point to missing files (ballast copies exist below `unpublished-edits-2026-12-22/g1-m14`) | whoever publishes those edits |
| host-capacity `🧪️tests/🧗️ladder` | policy `serving.keepBasisPoints` 15000, test and fixture names expect 12500 (1350 vs 1125 MB); decide the number | memory admission |
| host-capacity `🧪️tests/🟦️.ts` | Ajv strictRequired: `footprintUnknown` in an `if` without property | memory admission (schema) |
| host-capacity `🧪️tests/🛡️warden-hold` (3 fails) | admission with an uncovered warning | memory admission |
| `📸️pressure-checkpoint/🧪️tests/v2-current.test.ts` (3 fails) | older expectations against the 22.12 implementation; regression or stale not decided | memory warden |
| unit-cache `🧪️tests/🆔️metadata` | check chain: dependant misses after a body edit (expected local-hit) | cargo unit cache |
| unit-cache `🧪️tests/🟦️.ts` | 6 compiled units reported, at least 7 expected (one worker run) | cargo unit cache |
| unit-cache `🧪️tests/🕵️leaks` | one case times out after 20 s (one worker run) | cargo unit cache |
| unit-cache `🧪️tests/🧠️preflight` | the Python oracle reads `Policy.const.headroom`, which the admission schema no longer has | native build admission |
| uploader `🧪️tests/🚫️denied` (2 fails) | 401 and 403 cases time out after 120 s | cargo unit cache fleet |
| remote-cache server `🧵️signature-hammer` | `toBeGreaterThan` fails on a loaded hub (load 70-90); not shown to be a defect | remote cache |
| sidecar `🚦️ready` `🌅️first-ready` (1), `🧷️failure-log` (2) | real assertions; the module is in several open stages (health-*, held-*) | sidecar readiness |

## Not verified

- `🎛️owned-execution/📥️capture/🧪️tests/⏱️deadline`: remote run ended with `database is locked`; a bare bun run is invalid (`Original parent Script process invocation required`).

## Green today (were on the 23.12 list)

unit-cache `🌱️incremental`, `🔄️recheck`, host-capacity `🏞️broker-spare`, remote-cache `🤝️handover`.

## Friction

- 27 `repo fleet run test-file` calls started at once: several ended with `database is locked`; later single calls waited more than 5 min for a worker.
- The baseline ledger lists only 3 of the red files above.
