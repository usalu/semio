# Landing queue handover, 24 December 08:25

Stopped on the user's order. No landing is running and nothing is waiting to start one. Stage folders are under `~/.local/share/semio/`; `repo land <stage> --language=en` lands, `repo land rollback <id>` undoes.

## Live since yesterday (rollback ids, oldest first)
23 December: `stage-landfix-20261223T073730-bcbff8`, `stage-overlaypin-20261223T090055-5bc7f5`, `sidecar-lease-stage-20261223T091550-360085`, `overlay-hub-stage-20261223T102430-616843`, `held-proof-stage-20261223T112832-4a93f1`, `missing-tool-stage-20261223T114208-1f28a4`, `stage-compress-20261223T124127-218955`, `stage-lockdependents-rebased-20261223T125645-72306f`, `stage-need-20261223T134013-4a8c27`, `unit-cache-20261223T135144-890eb5`, `stage-overlays-mcp-20261223T144652-260c74`, `journal-port-stage-20261223T150411-3d6ad7`, `plain-action-serving-20261223T152403-11753b`, `overlays-owned-20261223T170148-39e08e` (recovered from the session log), `stage-evening-20261223T223215-7a8798`, `stage-speed-20261223T231436-a432a1`.

24 December: `stage-suite-law-alone-20261224T002842-1e90d1`, `stage-bundle-a-20261224T004819-3585e8`, `change-guard-budget-stage-20261224T022041-0b7382`, `probe-nodeps-stage-20261224T032518-0a06c1`, `storage-reader-stage-20261224T035546-65ad68`, `stage-agent-mesh-20261224T044746-973aaa`.

## Queue, in order
1. `registry-keeps-keys-stage` (4 files). Not landed. See below.
2. `cache-hits/stage-bundle-b` (74 files, no Rust, bases current 08:22): growth-closure-logs, not-live, install-keep, journal-deaf-watcher, watch-reconnect, named-queue-wait, fleet-status-reds, repo-tooling-reds, statusbar-dashboard. Quick check 0 errors at 07:44; its gates were stopped for the outage. Rebuild if a member changed: `cache-hits-merge-stages.py`.
3. `narrow-recheck-stage` (16 files, green, current).
4. Memory and health, TypeScript: `resident-charge-stage` (first), then `mcp-level-stage` (1 stale base, rebase), `mcp-idle-release-stage`, `growth-kill-records-stage`, `growth-sidecar-path-stage`, `health-rest-stage` (shares `🛰️sidecar/🟦️.ts` with the previous one; the second needs `--rebase`), `health-ts-stage` (22 files, TypeScript half of health refused and record; not checked by me).
5. `guard-alarms-stage` (11 files, not type checked).
6. `agent-mesh-receiver-stage`, then `agent-mesh-remote-stage` (21 files, 3 stale). Never land agent-mesh-keyed, -start or -held.
7. `remote-access-stage` (4 Rust files, not compiled) with `binary-rollout-stage` (TypeScript, stacked on it, 3 stale).
8. Rust, at most 3 parts per landing, each compiled first: `contract-facts-stage` (first; 1 stale), `pack-check-resume`, `why-not-ready-held` and `held-diagnosis` (share 4 files, stack them), `receive-only`, `health-refused` then `health-rust-stage`, `land-status`, `remote-access`, `replica-memory` (memory), `resident-charge` + `native-holder-measure`, `change-groups-engine` (3 stale).

## Refused or held
- `agent-mesh-receiver-stage` refused 07:26: one sidecar case (cache role takes its port from the topology row). agent-mesh reran it alone on live and on the stage: passes; a timing failure under load. Land again.
- Never land: `daemon-nesession-WITHDRAWN-do-not-land` (restarting nesessionmanager stopped nfsd), `kept-verdicts-WITHDRAWN-do-not-land`.
- `guard-status-stage`: its `guard-alarm` finding has no case. `history-paths-port-stage`: 16 engine tests failed; merge `🔁️replica/🟦️.ts` three-way. Reclaim and lock group 3: not landed.

## Key-registry repair
Staged, not landed. A failed, hanging or empty listing, or an unreadable record of a known origin, keeps the last keys; `/healthz` names `keys-stale` or `store-unreachable` with the time. `repo stage test` of the identity suite: 12 pass. The landing script then refused on one type error (`peer` missing on the view type); fixed in the stage, quick check 0 errors, tests not rerun after that type-only fix. The server test suites were not run. No watch reads the health state yet. Other places that turn "cannot read" into "nothing" (peer exchange and peer liveness lists, scheduler journal, ready-worker roster) retry and shut nobody out: left as they are. Cause and facts: `cache-hits-outage-2026-12-24.md`.

## Rules
- Rust and TypeScript never share a landing. A stage with any Rust or Cargo file is Rust; a useful TypeScript half that works with today's binary is split off and lands first; twins a law compares stay together.
- Until the next binary is on the whole fleet, refuse any stage that changes facts (new keys count, descriptions do not) of: cargo request schema, build dependencies schema, `🧰️tools/🔣️.json`, host-capacity schema, `🏗️build/🔣️policy.json` (hostCapacity shape), run-many and watch selection schemas. None of the queue touched them when checked about 07:00.
- Need a yes: lock group 3, reclaim, history-paths, anything from g1-m03, anything that releases a hold.
- Landing floor: 31 GiB free disk to start, stop below 26 GiB; one type check at a time; no gate weakened or skipped. Use `cache-hits-land-beside.sh <stage> <log>`.

## Also open
Wide run of the 1,110 affected test files: not run (workers refused every batch before the outage); commands in `cache-hits-wide-run-2026-12-24.md`. After the outage one test file ran on a worker (g1-m16, 2 pass) after about 5 minutes of queueing.
- `replica-memory-stage` changed after this was written: now 4 new Rust tests in `semio-framework-replica-engine-persist` (not 3), only its test `🦀️.rs` differs. Build the current tree; still not compiled.

## Arrived after the stop (authors' reports, not checked by me)
- `mcp-idle-release-stage`: final. Before landing, build and do a real run from a tree holding it: `fleet-native-mcp-idle-real-run.py <root>`, last line `result: SUCCESS`. Never land `mcp-idle-stage`.
- `health-rest-stage`: ready. It moves the change guard from the health role to the agent role (tell change-groups). One sidecar case also fails on live under load, so the agent path is unverified. Needs `--rebase` after the mesh receiver.
- `health-ts-stage` + `health-rust-stage` replace `health-refused-stage` and `health-record-stage` (never land those two; correct items 4 and 8 above). Not handed over yet: `handover-health-2026-12-24.md`.
- `disk-stage/births-census` (4 files, replica mesh): ready to queue.
- `suite-law-deadline-stage` (14 files): lets suite-law run beside other gates again (reverses my 01:28 policy stage). Large land test file not run; rebase after narrow-recheck.
- `named-queue-wait-stage`: type check green; already part of bundle B.
