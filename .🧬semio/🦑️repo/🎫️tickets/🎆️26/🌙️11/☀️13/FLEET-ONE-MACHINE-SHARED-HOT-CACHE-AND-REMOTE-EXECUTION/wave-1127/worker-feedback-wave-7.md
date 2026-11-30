# 📬 Worker Feedback Wave 7 (11/30 01:25)

Long-term speed-up proposals from 12 worker reports, grouped by theme. Lane assignment in coordination.md ("01:3x (11/30)").

| Id | Theme | Worker proposals (condensed) | Lane |
|---|---|---|---|
| F1 | Graph once, shared | one resident graph service per machine, incremental from file changes (3 GB, 15–45 min per command today); plan each tree revision once on a large machine and publish; graph worker 16 min/4 GB cold; small plans must not wait behind full reads; per-variant precomputed launch manifest ("graph-free" launch still plans); planner fits in 5 GB | graph chain (H329 train B) + H337 |
| F2 | Frozen snapshots | long builds/gates run against a frozen snapshot of inputs and of repo-tool code; restart only when used inputs change; own lock-file writes are not outside edits; lock files kept current; two-crate changes land together | H332 |
| F3 | Test binaries | merge ~165 bim test crates (1000 packages, 4–7 GB, minutes each) into few binaries; shared pre-built test host (7.5 GB per test program today); file-level Rust tests (repo test-file per crate) | H334 |
| F4 | Fleet store + offload | fix full shared store (507); content-only cache keys (618 compiled, 92 restored); publish prebuilt components/server binaries by source hash; send suites, wasm builds, journeys to the fleet by default; fleet-wide admission by free memory | store batch (H327) + H338 |
| F5 | One admission contract | every repo subprocess inherits its parent's grant; warden pauses instead of kills; grants sized from measured peaks, not fixed 2.6 GB; admission before start so builds queue; unit memory budgets checked before a long publication | warden chain (H327) + H339 |
| F6 | Queue | merge identical builds from different agents (catalog rebuild ran twice for hours); fair queue with priorities, coordinator top priority (no hold files); one shared build folder; retries through others' in-flight breaks | H333 |
| F7 | Orphans + hygiene | build tools exit when their starter dies; generated folders of open tickets protected from cleanup; build output/logs kept centrally by run id, out of replicated ticket folders; automatic disk cleanup at a watermark | H335, H336 |
| F8 | Size limits | warn at 80 % of crate size limit on save; predict crate compile memory, split before > 2 GB | H340 |
| F9 | Debug prints | leftover `[DEBUG]` prints in framework actor and job modules spoil browser fault checks | H341 |
| F10 | Status truth | never "preparing" without a live job id; full cause chain; typed waits naming what they wait on; typed journey failure causes instead of "Target closed" | H342 |
| F11 | Wasm size | split framework from plugins (cad 301 MB, requester 226 MB → 4.5 GB link); dev builds keep function names, skip slow opts; hot-swap requester | W1, later wave |
| F12 | Test quality | audit of agents that edited tests; guard against weakened assertions; product-defect-or-harness verdict before step changes; UI tests by contract action ids; coverage from declared actions; checks report margin | later wave |
| F13 | E2E targets | single `os-mcp:e2e` target; `stdio-pdf:acceptance`; managed browser server in E2E target; journeys as managed command with memory reservation, void vs failed | later wave |
| F14 | Native tiers | native integration tier with browser-like turn cuts; run plugin natively in seconds; tests under browser budgets; per-test time budget reported | H330/H331 partly |
| F15 | Misc | gateway hot-reload; build every caller before landing a shared macro change; compile dependent family tests on framework API change; edits type-checked before they replicate; semantic diff for regenerated exports; ticket open items machine-readable; light optimisation for model crates in tests | later wave |
