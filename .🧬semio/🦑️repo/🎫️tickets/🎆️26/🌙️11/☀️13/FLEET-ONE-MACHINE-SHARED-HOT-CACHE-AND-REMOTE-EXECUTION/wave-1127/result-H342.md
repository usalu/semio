ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H342/stage (gate check pending (train)); order: independent. 34 live bases (see stage.json), 16 new files; touches the graph-service host (resident .mjs), the capacity gate, the sidecar readiness parser, land gates, dependency-store funding, bazel script and the Go MCP.

# H342 F10 status truth: typed waits, read by supervisors, and cause chains (second round)

## What a wait is now
- language/⏳️wait: schema (kinds: lease-holder, lease-holder-silent, lease, grant-queue, graph-read-owner, lock, fleet-claim, memory-headroom, preparing; Bounds: at most 6 h; Record: the machine suffix ), catalog en+de, waitV1 (refuses no job id, no deadline or one beyond the maximum, missing holder/position/owner, optional live-job port), waitLineV1 (words + details + record), readWaitLineV1 / waitLineWaitedMillisecondsV1 (the reader), enforceWaitV1 / refuseWaitExpiredV1 (timeout refusal with the wait as typed cause), package export @semio-tech/process/build/language/wait.
- progress events carry an optional machine part; reportRepoErrorV1 prints every typed cause (en/de).

## Emitters migrated (words + record; the old prose is the detail or gone)
- host-capacity gate wait line and the upgrade wait line (kind grant-queue, job = grant id, deadline = wait limit of the priority, position/queued/reason). Template prefixes removed from the schema messages.
- Readiness parser (sidecar process-tree): waitPatterns/capacityWaitPatterns replaced by the record (capacityWaitKinds); readyWaitedMilliseconds reads the record. Fixtures regenerated (typed lines, old prose lines are now negatives).
- Land gates: grantWait.waiting markers replaced by waitKinds read from the record.
- Graph service host (resident): reservation, writer lock, memory headroom and previous generation reports are typed (job slice-<frame>); exported sliceWaitV1 / typedSliceWaitMessageV1.
- Dependency store: waiting* and preparing texts removed; waits are typed (lease / lease-holder / lease-holder-silent), preparation is a typed preparing wait.
- Bazel: catalogPreparing and both download-lease waits typed; texts removed.
- Go MCP: "waiting for a free slot" is a typed grant-queue wait (job mcp-pid-nanos, position, bound 6 h, refusal with job and bound when it expires); hand-mirrored Go wait (⏳️wait/🐹️.go) with a test that runs the shared TS corpus through the Python oracle (no Go schema codegen exists in the repo).
- Law: 🚫️prose-waits lists the catalogs that still word waits in prose with ceilings that may only fall.

## Proof (coordinator, load 24-39, single bun test files at nice -n 10; overlay = APFS clone of the live framework + stage at a short path; nothing live touched; no worker gate)
- wait 5/5 (45-case corpus, Python oracle, Ajv), causes 3/3, cause-chain 3/3, prose-waits 1/1, progress 23, typed-refusals 12, wrapped 3, error 12.
- host-capacity: tests 30, gate 34 (one flaky run), upgrade gate 11, quiet 5, blockers 6, followup 11, agents 12; tests that pinned the old prose were updated.
- sidecar: capacity-wait 13, stale-waiting 7. resident: host 39, protocol 23, typed-wait 3. funding: heartbeat 4, busy-funding 23 (the real-ancestry test is red on live too and flakes), setup 10, busy-driver 12, bindings-moved 8. land tests 57/58 (the type-error-in-overlay test needs the real compiler in an overlay: environment, not stage).
- Go: go test of the wait + corpus test passes; the whole MCP package does not compile on live (providers.McpClientKind and others undefined in external packages), and no error is in the staged build/wait files.
- tsc (repo options) over all 29 staged TS files: 0 errors in stage files (unrelated errors in live warden, ceiling and files missing from the overlay).
- Not run: worker gate, land check, Windows/Linux, bench fixtures, door/process-chain tests (they wait for the "[capacity] waiting" prose marker and must be adapted by the train: see open items).

## Open items (honest)
1. Tests that still look for the old marker "[capacity] waiting" and were not run here: door/tests/output (json + ts), invocation/tests/process-chain, incremental/bench tests and fixtures, host-capacity product tests (followup fixtures g29.json). They will fail on the train until they look for " [wait-record " instead.
2. Prose catalogs listed in 🚫️prose-waits (40 messages in 10 catalogs: land, replica, topology, host-capacity cancellations, process texts) are not typed yet; the law stops new ones.
3. The heartbeat "silent" and ancestor refusals of the dependency store keep their own texts; slice-worker quiet notices of the graph service stay prose.
4. Land text and replica waiting messages need jobs and deadlines from their owners.

# Revision 3 (11/30)

(1) Old-marker tests and fixtures now read the record: door output (json+ts), invocation process-chain, incremental bench schema pattern (queue-capacity phase), bench tests and fixture lines, followup and upgrade product tests. Proven: door 6/6, bench phase tests 3/3, followup 19/19; process-chain not runnable in an overlay (needs an issued invocation).
(2) The 40 prose messages in 10 catalogs:
- typed waits: land lock (fleet-claim, job = lane, deadline = lock wait limit), land admission (fleet-claim on the running read or window, job land-<id>, deadline = cadence maximum or window), land remote worker wait, replica fleet agreement (new kind agreement), Nx source watcher (preparing).
- new kinds window and agreement in the wait schema, Go mirror and corpus.
- reworded, because they were states, refusals or cancellations and not waits: cancellations of capacity admission, leases/disk refusals, dependency ancestor refusal, graph no-progress and consent texts, replica git/sidecar status states, retire, bootstrap space, topology/adopt consent states, workers reconnecting, land totals/queued results.
- 🚫️prose-waits law: all ceilings 0; it ignores placeholder names.
Proof: wait 5, causes 3, progress 23, chain 3, law 1, host-capacity 30/33(34, one flaky run)/11/5/6, sidecar 13+7, resident 39+3, funding busy-funding 23 + busy-driver 12, land 56/58 (two red also on live or needing the real compiler), attest 148, disk 11; tsc: no stage error; Go wait test ok.
Not run: worker gate, land check; invocation plan tests (red on live in this environment).
Still prose, outside the law (schema-hosted messages, not 📖️texts catalogs): leases "Waiting for exclusive access to …" (process/leases), graph memory "graph: waiting for memory headroom", resident slice quiet notices, land policy/process messages held in schemas. The law does not scan them.

# Revision 4 (11/30)

Done: lease wait notices (lease request job, live holder pid+command or the lease alone, deadline = the ground wait bound or the maximum), graph memory headroom waits (memory-headroom, job graph-<pid>-<project>, bound = wait bound of the governor), resident service: queue report (grant-queue, job slice-<frame>), pool queue, client start report (preparing, job plan-<pid>, bound = start timeout), slice quiet notices reworded to facts; resident schema messages that carried the old waiting phrases now state facts (the typed words carry the wait). Law extended: scans schema-hosted message tables as well (segments Messages/TextCatalogue/Texts/ClaimTexts/messages/texts/templates, excluding description/reason/summary/... paths). Rebased 8 bases on newer live (clean three-way merges).

NOT done: ceiling 0 over the schema scope is not reached. 173 prose messages in 52 schema-hosted tables remain (law `schemaCeilings`, only falling): fleet-status, graph-state wanted, host-capacity messages (12), unit-cache (10+3+2), owner-pool (10), job-slots (8), sidecar ready (7), admission (6), dependencies concurrent (6), leases status (5), scheduler, bazel sessions, offload, format-stamps, tool-setup, selected-exchange, claims, whole-gate, cache admission, fleet-fetch/setup, sealed, single-flight, launcher, tools, cargo lock/custody, and more. Each needs its own job id, bound and tests; migrating them one by one without worker proof would risk reds on the train.

Proof state (after the last rebase on live at 02:5x, fresh overlay): wait 5, progress 23, host-capacity 30, gate 34, upgrade gate 11, quiet 5, blockers 6, leases order 80, causes 3, chain 3, law 2 (catalogs + schema tables), disk 11, memory 30, resident host 39, typed-wait 3, queue-progress 5, sidecar 13+7, door 6, followup 19, busy-funding 23, land wait-related tests 10 (whole land file not rerun: too long for a foreground call). Live was briefly inconsistent at 02:48-02:54 (another lane's landing); the stage was rebased onto it (9 clean three-way merges; stage.json and base/ updated).
