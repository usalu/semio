# 📬 Worker Feedback Wave 10 (12/02 15:45)

Nine worker reports forwarded by the user. Proposals clustered into themes, ranked by impact (how many reports name it × evidence of lost hours). Weekly usage was 95 % at intake: the top six themes got lanes now; the rest is queued for the next usage window.

| Rank | Theme (reports) | Evidence | Existing work | Lane |
|---|---|---|---|---|
| 1 | **Build/test on an immutable, content-addressed input manifest; live edits never abort or poison a build; publish checks the build still applies** (7 of 9) | Puzzle links 176 min wasted; mixed-source failure on concurrent API change; "half of today's retries" | H332 frozen snapshots (cargo/test/typecheck live; run/run-many open), H419 drift recheck | **H457** |
| 2 | **Owner-scoped execution independent of the whole graph** (declaration index, prerequisite-producer index, graph-size budget per target; exact preflight in one pass) (6/9) | CAD Model Diff target → 736-unit admission; 1,560 units before first binary; successive Puzzle/Store limits found one rebuild at a time | H383, H420/H422 plan chain, H449 | **H458** |
| 3 | **Phase-aware scheduling by measured peaks**: distinct high-memory link lane + interactive lane, one reservation per owned process tree (synthetic vs explicit grants), fleet dispatch verified by capability/CAS round-trip, fallback preserving the action key, typed native-test job offload (7/9) | fleet attempt 4 h vs local 41 min; synthetic grant audit; Wasmtime gate cold | H447 (median predictions), H406, H410 | **H459** |
| 4 | **Resumable phase receipts** (Hub/component/descriptor/bundle/qualification; release stages as scheduler nodes; resume at first missing phase; acceptance resumes at failed case) (4/9) | 934 unit publish events, no Hub receipt; five heavy engines rebuilt after late failure | unit cache, snapshots | **H460** |
| 5 | **Every resource gate waits, grows or runs alone — never refuses while satisfiable** (capacity grant, parent grant, storage image incl. image-full release-grow-reacquire, slice plan) (3/9) | each refused a satisfiable build at least once | H447 decision table (not wired), H384 (landed) | **H461** |
| 6 | **One actionable terminal reason per stage**, never truncate the error (drop bulky detail first), phase timelines, queued/suspended/retrying/terminal states (5/9) | 75 MB Hub log ending in a generic error; truncated probe errors | H445 typed waits (queued) | **H462** |
| 7 | Closed per-plugin build graph / selectable Cargo workspace (FEM blocked by DOCX member) | 2/9 | — | next window (overlaps H458) |
| 8 | Rebuild fan-out & linking: shared crate audit, edit-to-preview benchmark, shared Process3D test binary, Wasm size/peak budgets (309 MB component, >4 GiB test links) | 4/9 | — | next window (measurement first) |
| 9 | Native guest-protocol / two-isolate / mounted-artifact contract harnesses | 3/9 | — | next window (product test infra) |
| 10 | Narrow edit-loop entry points, standard e2e per plugin | 2/9 | H448b os-mcp:e2e | next window |
| 11 | Plugin split regenerates catalog atomically; replica per-path intent leases + preimage checks | 2/9 | H448a (owner registry), H390 conflict ledger | next window |
| 12 | Scratch storage metered separately from pinned inputs | 1/9 | H452 retained overlays | next window |
| 13 | Hermetic tests | 1/9 | H446 (queued) | covered |
| 14 | GPU draw batching (product perf) | 1/9 | — | product backlog |
