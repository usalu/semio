# 🩺️ Build and tests of the outcome packages / Bau und Tests der Ergebnis-Pakete

State 2026-12-23, 11:55. Everything ran in one copy of the tree: live after the sync chain, `live-nine` and `live-group` (11:30), then turns 8 to 20 with their repairs, the split of the terminal, P0, P9 to P15, law, gate.

## Compiled

- `cargo check --tests` over all 293 repo crates at 10:20. What changed after that was compiled again where a crate below contains it.
- The last builds put all remaining crates in one command, among them the split `terminal-flow` and, through `repo-cli`, the replica crates of `live-group` (sidecars, supervisor, daemon, status command). The six Rust files of `live-group` are byte for byte those on live; five compiled here, the sixth, `🧷️sidecars/🧪️tests/🦀️.rs`, is test code and was not built.
- Not one dependency file names another tree. After these builds nothing in the copy changed.

## Tests

All 149 changed crates that contain tests have a finished run; repaired crates ran again. Rust library tests, one or two threads, a time limit of five minutes, a scratch HOME. Results come from several rounds of the same day: a crate that passed early was not run again after later changes elsewhere.

**Green (152 programs, number of tests):** repo-cli-native-startup 4, repo-cli-start-budget 2, replica-delete-breaker 12, replica-journal 30, agent-clients 0, bench-comparison 3, blockers 20, build-catalogue 1, build-reporting 12, cache-gc-reader 10, cache-store 23, capacity-command 42, cargo-base 3, cargo-capture 15, cargo-jobserver 3, cargo-ledger 1, cargo-lock 19, cargo-out-of-space 3, cargo-receipts 8, cargo-request 16, cargo-source-set 0, cas-status 4, claim-command 6, cli-build-request 75, cli-cache-status-command 2, cli-command-framework 0, cli-command-tree 2, cli-event-stream 0, cli-fleet-command 18, cli-launcher-context 19, cli-leases-command 0, cli-mcp-verb 7, cli-session-command 1, cli-tool-declarations 0, cli-verbs 5, codebase 44, command-build 6, command-code-style 9, command-cpp 5, command-examples 8, command-generate 7, command-new 9, command-os 10, command-release 9, command-schema 26, command-setup 29, command-stdio 6, commands 9, compile-health-plan 6, consent-door 6, contributors 25, coordinator 30, dashboard 13, dashboard-cli 20, dashboard-console-fleet 14, dashboard-console-gateway 2, dashboard-console-kernel 17, dashboard-console-terminal 7, dashboard-console-view 15, dashboard-console-web 10, dashboard-core 9, dashboard-daemon 25, dashboard-fleet 41, dashboard-inventory 64, dashboard-keymap-editor 0, dashboard-launcher 15, dashboard-preferences 27, dashboard-registry 2, dashboard-repo-domain 8, dashboard-terminal 0, dashboard-terminal-blockers 6, dashboard-terminal-core 11, dashboard-terminal-flow 1, dashboard-terminal-laws 177, dashboard-wire 12, dependency-facts 1, dependency-ownership 3, discovery 11, doctor 1, events 17, fleet-http 13, fleet-readiness 3, fleet-status-reader-build-state 6, fleet-status-reader-fleet 19, fleet-status-reader-replica 10, fleet-status-reader-signals 11, fleet-status-readers 35, fleet-worker-memory 3, goals 31, graph-custody 1, graph-generation-reader 30, graph-input-precision 1, graph-inputs 20, graph-native-stage 8, graph-producer 26, graph-snapshot-records 9, graph-verify 4, graphql 16, graphql-fs 12, hooks 6, installation 48, js-regex 4, launcher-workspaces 17, library-build-graph 43, mcp 64, mcp-front 2, mcp-wire 1, model 27, move 14, outcome 10, preflight 25, preflight-command 9, prelaunch 11, profile 2, providers 13, remote-cache-client 2, remote-cache-evidence 3, remote-cache-status 7, remote-execution-status 9, runtime-adoption 15, scheduler-command 4, scheduler-identity 10, scheduler-ticket 5, schema-catalog 14, schema-json-text 0, schema-parsers 8, schema-parsers-unowned 0, schema-twins 8, sealed-status 7, search 7, semantic-census 8, semio-engine 54, snapshot-lane 16, source-materialization 5, stage-lock 9, task-model 23, test-file-contract 0, test-file-plan 42, test-runner 21, tickets 34, tickets-core 0, todos 36, tool-process 1, tool-report 21, tool-spawn-policy 5, typecheck-observations 3, typecheck-planner 4, workspace 19, workspace-cleanup 0, yaml 6, semio-repo-build-profile 16, semio-repo-test-host 20.

**Red (9 programs):**

| Crate | Failures | Cause |
|---|---|---|
| repo-cli | 1 of 327 | `sealing_again_leads_out_of_a_stale_report` needs a real checkout; the copy has no `.git`, cache or `node_modules`. To be run on live |
| dashboard-daemon-laws | 1 of 83 | `fleet_replays_a_saved_observation…`, six of six times. Not timing: the daemon keeps only the newest frame per view, so "saved, source unavailable" replaces "saved, refreshing" before it is sent. Program and test line are those of live. The owner decides whether the first frame must be seen; not changed here |
| cargo-image-shards | 2 of 41 | fixtures of the state underneath (`hostFree`, swap reserve) |
| cargo-generated-sources, cargo-lanes, cargo-seeded-lane | 2, 1, 1 | state underneath: undeclared consumer, missing `custody.json`, `maximumMetadataBytes` |
| cli-serve-command | 1 of 22 | red on live too: `root-retirement.json` expects `list` |
| fleet-status-reader-context | 1 of 12 | its guard recognises a test program only in a folder `deps`; this build layout has none. On live such a test may write into the real ledger |
| fleet-tls | 1 of 10 | turn 18: a connection cut off without its closing message is reported as ended normally |

`start-budget` passed in a debug build, without a missed limit.

## Faults of the turns found by these tests

- Turn 11: in the windows Builds and Blockers the cursor stayed on the first row that offers no action. Repaired in `repair-11.patch`, with the tests that showed it green.
- Turn 10: two readers still asked for `effect`. Repaired in `repair-10.patch`.
- Image shards: a test never created the cache folder it works in, and the program reported that as "ledger busy". The test now creates it (P-package). **Open:** a missing cache folder still reads as "busy" to a person.

## Not run

- Three separate programs of `repo-cli`: `test-file-verdict`, `raw-verb-help`, `installed-startup-observations`.
- TypeScript tests of the packages, builds for Windows and Linux, the rebuilt Windows gate.
- The turns one after another: only the whole was compiled.
- `--locked`: the rows were compared by script after every step, not confirmed by Cargo. The builds called Cargo directly with the compiler wrapper switched off, not through the `repo` launcher.
