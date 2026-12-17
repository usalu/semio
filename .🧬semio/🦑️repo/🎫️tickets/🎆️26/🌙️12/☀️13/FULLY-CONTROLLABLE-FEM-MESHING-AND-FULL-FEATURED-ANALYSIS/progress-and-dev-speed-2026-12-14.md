# 📍 Progress, Outlook and Development-Speed Proposals (2026-12-14)

## Status

### Done and tested
Engine and cold path, with a third-party (SciPy/NumPy) cross-check for each feature:

| Area | What exists | Report |
|---|---|---|
| Mesher control | Global and local size, size points, singularity refinement, quality readout, automatic size fallback, resumable `MeshBuild` | ws1, ws11 |
| Conforming multi-region meshing | 2D and 3D, including cross-axis lateral contacts | ws10, ws23 |
| Solver settings | Direct or PCG (Jacobi/SSOR); eigen tolerance and iterations; plane stress or strain | ws7 |
| Eigen | Fixed the shift bug; scaling to 20 000 equations vs `eigsh` | ws5, ws9 |
| Quadratic elements | T6 (2D) and Tet10 (3D), engine to plugin to live session to drawing; Tet10 tip error 4 % vs Tet4 54 % | ws6, ws21, ws22, ws24 |
| Loads | Thermal, edge, point, prescribed, springs | ws8, ws13 |
| Supports | Edge (2D) and face (3D) supports, cold and live | ws14, ws15, ws16 |
| ZZ error estimate and adaptive refinement | Cold 2D/3D, live 2D, live 3D (live equals cold per pass) | ws18, ws23 |
| Live member-force recovery | 2D and 3D | ws22 |
| Editor | Mesh tab, solver rows, contour scalar incl. error estimate, adaptive history, 85+ en/de labels | ws4b, ws17 |
| Capacity | 2D visual snapshot up to 50k triangles; House live mesh equals cold mesh (order 50 241, SciPy 9.7e-10) | ws15, ws16 |
| Browser matrix | 16 new rows written, not yet run | ws25 |

### Running now
- **House conformity:** the agent had skipped the House roof-on-wall contacts to avoid a 30 % node increase. I rejected that. It is now limiting the node growth to the contact strip, re-deriving the House SciPy vector and budgets, and finishing the two House visual-job tests.
- **Last red tests:** two cancelled-receiving close tests (2D and 3D), two 2D 10 000-node budget tests at their 512 MiB ceiling, and the 3D demo's missing mesh size (ws26).

### Remaining after these
1. Rebuild and publish wasm (`fem-wasm-pipeline.sh`).
2. Run the full browser matrix, including the 16 new rows, until it has 0 FAIL. Four selectors in the new rows are unconfirmed (ws25).
3. Hygiene: delete `🗑️generated`, lanes m2/m3 and generated logs. Then `ticket_close`; the repo MCP is currently down, so close as soon as it comes back.

### Expected finish
- The two running agents: about 2–4 h. The House debug tests alone take about 20 min a run.
- Wasm rebuild and browser matrix: about 1–2 h after that, plus fixes for any matrix failures.
- Realistic end to end: **about 4–6 h**, assuming no new disk crisis.

### Known gaps that will remain after close (candidates for follow-up)
- The adaptive estimate is a single stage, so it checks cancellation only on entry.
- Thermal strain is not part of the ZZ estimate (2D and 3D).
- Loads and supports are created from the palette only; there is no panel creation flow yet.
- Tet10 needs node-heavier budgets. An authored one-layer floor allows about 6× Tet4 nodes.

## Problems faced and fixes

| Problem | Root cause | Fix |
|---|---|---|
| Modal `EigenNotConverged` | Spectral shift applied to positive-definite modal | `SubspaceRight::{PositiveSemidefinite, Indefinite}`; default 200 iterations |
| House split into disconnected parts | Each region meshed separately, so meshes were non-conforming | Conforming `mesh_regions` (2D), then lateral conformity (3D) |
| Global mesh size ignored | `meshSize` was required per region | Made optional with a document-level fallback |
| Adaptive no better than uniform | Wrong exponent, wrong size replacement, 3D layers fixed | Exponent 1/(p+d/2), replace region size, `effective_layers`; slope −0.55 vs −0.31 |
| House live 15 890 vs cold 16 810 nodes | Live divided slots by the layers of all remaining solids | Per-solid group layers; a test pins live == cold |
| Visual snapshot full at ~240 nodes | 32-page cap; quadratic field sort | 255 pages, content-sized, sampling, linear sort |
| Saved-results "field count disagrees" (10 tests) | Hand-written projection missed the new `mesh` field | Projection lists 0..=9 |
| 52-byte unexplained allocation | `std::env::var` lazily allocates on first call on Windows | Resolved before the observed scope opens |
| Cancelled-decode cleanup itself cancelled | Failure birth ran the cancellable checkpoint | Runs under `settle_original` |
| Tet10 element stiffness rejected | Element build capped at 4 096 bytes (Tet10 needs 7 200) | `MOUNTED_ELEMENT_STIFFNESS_BYTES` |
| C: full four times (down to 0 B once) | Several 15–46 GB cargo lanes plus scratch and stale caches | Pruned duplicate exes/pdbs/rlibs; deleted stale `fw2`/`fwr`/scratch; one lane per agent family |
| Writing to other drives | Build lanes on C:\t, S:, G:, J: | All lanes moved to `C:\semio\.cache\t`; 188 ticket scripts repointed; memory rule saved |
| Repo MCP down | External | Native cargo/bun fallback, as the goal allows |

## Resource use, honestly

- **Machine:** 16 logical CPUs, 64 GB RAM. At the time of writing: about 49 % CPU, 36 GB RAM free, 42 GB disk free on C:.
- **Agents:** up to 4 Sonnet agents ran concurrently, plus Haiku agents for read-only planning and scripting. Right now only 2 run, because the remaining work is serial: the browser matrix depends on green tests and on the wasm build.
- **Deliberate limits:**
  - **cargo -j 4 per lane:** this machine bugchecked twice (0x50/0x0A) under heavy build load.
  - **Disk:** each cargo lane costs 15–46 GB because every plugin is its own workspace with its own target. Three lanes at once filled C: repeatedly. Disk, not CPU, is the binding constraint.
- **Not used:** the shared work fleet. It is still under development, and the repo MCP that fronts it was disconnected, so the goal's native fallback applied.
- **Verdict:** CPU and RAM are not saturated. The bottleneck is disk per lane and the -j cap. The proposals below remove both.

## Clean long-term proposals for faster development

### 1. One shared cargo build graph for all FEM crates
- **Problem:** the engine, 2D plugin and 3D plugin are separate workspaces, so each lane rebuilds the same about 400 framework crates. That costs 15–46 GB and 20–40 min cold per lane.
- **Proposal:** one virtual workspace (or a repo-level `build-dir` shared across workspaces, with per-agent `target-dir` holding only final artifacts). Shared dependencies are compiled once.
- **Effect:** disk per extra agent drops to about 1–3 GB, cold builds become warm, and 6–8 parallel agents fit instead of 2–3.

### 2. Content-addressed build cache with automatic garbage collection
- **Proposal:** `repo` owns lanes as leases: create, size-cap, LRU-evict old hash variants, delete on lease end. Agents never `rm -rf` lanes by hand.
- **Effect:** the cache cannot fill a drive, nobody has to clean up manually, and no lane-deletion races between agents.

### 3. Split test binaries: fast laws vs slow budgets
- **Problem:** many suites mix millisecond unit laws with 5–20 min House, budget or eigen runs. Agents kill runs with timeouts and lose the signal.
- **Proposal:** tag slow tests (`#[ignore = "slow"]` or a `slow` feature) and give `repo test --tier fast|full` a tier for each. Run House-scale budgets in release mode, and add one shared test-profile `opt-level=1` for dependencies.
- **Effect:** agent iteration loops go from about 20 min to about 1–2 min.

### 4. Generated projections instead of hand-written ones
- **Problem:** the 10-test failure was a hand-written `projection_view` missing a new field. Fixture churn (101 diffs missing `"mesh": null`) came from the same cause.
- **Proposal:** generate record projections, pack field counts, default handling and fixture skeletons from the schema (schema-first, as CLAUDE.md requires). Add a schema-to-fixture regeneration command that owns canonical JSON.
- **Effect:** a new schema field changes one file, and a whole class of red tests disappears.

### 5. Measured budgets as data, re-derived by a tool
- **Problem:** fuel, heap, turn and grant budgets are hand-tuned constants, re-derived by hand each time a feature lands. That repeated four times in this ticket, and the 512 MiB grant now fails by 2 KB.
- **Proposal:** `repo budgets measure <law>` runs the law, records the peak, and writes `peak × headroom` into a budget table. Tests read the table.
- **Effect:** feature work no longer breaks unrelated budget laws.

### 6. Live/cold parity as one generic harness
- **Problem:** every feature (loads, supports, Tet10, member forces, adaptive) needed its own hand-written "mounted equals cold" test.
- **Proposal:** one property harness that takes any document fixture, runs cold and mounted, and compares all outputs to 1e-8. New features only add fixtures.

### 7. Disk and crash guardrails in the runner
- **Proposal:**
  - `repo` refuses to start a build below a free-space floor and evicts the LRU lane automatically.
  - It enforces the global `-j` budget across all agents (a jobserver shared machine-wide) instead of per-agent `-j 4`.
- **Effect:** total parallelism stays at the safe level while one agent can use the whole budget when alone.

### 8. Make the shared work fleet the default executor
- **Proposal:** once stable, route `repo test` to remote machines with a shared remote cache, so local disk and -j limits stop bounding the number of agents.
- **Fallback:** keep the native path (as used here) as the fallback.

### 9. Smaller agent context per task
- **Proposal:** per-domain `README`/runbooks that give one exact build/test command per crate (today every agent rediscovers the env vars and `--manifest-path` tricks), and a `repo test-affected <file>` that picks the right crates.
- **Effect:** agents spend tokens on the problem, not on the build system.
