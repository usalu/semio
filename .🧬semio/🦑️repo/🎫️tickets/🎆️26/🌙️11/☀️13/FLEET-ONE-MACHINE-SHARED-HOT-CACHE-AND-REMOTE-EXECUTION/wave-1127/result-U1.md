LANDED: U1c (stage /Users/ueli/semio-wave-sp/1203/U1/stageb) landed 16:50, 11 files; earlier U1 (transient peer break) and U1b (capacity rc=3) not applied
# U1 (1203): combined L7 + H413d suite-law stage

Stage: /Users/ueli/semio-wave-sp/1203/U1/stage (10 files). Follow-up stage with the platformCauses drift fix: /Users/ueli/semio-wave-sp/1203/U1/stageb (queue as U1b only if wanted).

Contents:
- L7 (caching suites routing: patches test into nx-output-observation, cargo launch test into cargo-units-processes; process project target test-cargo-assertion-custody; rustWarningScopeChecks moved into the verify module, root test file deleted, direct-tool-spawn ledger) with the ledger three-way merged onto the live file (live drifted: two rows removed by peers; clean merge, no hand-resolved hunk).
- H413d (build suites: queries test routed into build-native-tool-route; closure tests) copied unchanged (live == base for all four files).
- Disjoint file sets, so the union is conflict-free.

Proof on land overlay (~/.l/3f08/boot-U1 = live + stage, bun --timeout 120000; the default 5 s test timeout kills the Python oracle under load 60):
- caching suites test: 5 pass 0 fail (was: unrouted launch/tests + budget class).
- build suites test: pass (was: unrouted queries test).
- process suites test: pass (suite cargo-assertion-custody has its target).
- platforms test: 1 fail, live red (3 stale platformCauses: build-checkout-snapshot, testing, build-graph-owners); fixed only in stageb.
- ci-report suites test: 1 fail "process shard budget 181.4 > 180" is a live red independent of routing (process table needs a 3rd shard or lighter suites); the "suite resolves to official target" red of live is fixed by this stage. Not in the suite-law gate.

Note: the suite-law gate in recent land logs (H413e, H488) already passed with these reds excused as live reds; the actual refusals were the tests gate (inputs "cold-workspace" and dev birth tests, red on live today as well, i.e. not stage-caused) .

Queue: U1 inserted at top; L7b and H413e lines dropped (contents are in U1); dependants of L7b/H413e now depend on U1.
