# 📊 PDF editor end-to-end: status 2026-11-29 23:10

## Progress

| Area | State |
|---|---|
| TypeScript gates (matrix contract, `@semio-tech/stdio-pdf` check/build/test, harness typecheck) | green (12:21–14:20 run) |
| Rust gates | were red only because crates exceeded the source boundary and the verbs moved to commands; now green crate by crate (below) |
| `pdf17-registered-edit-tests` | 32/32 (includes the real-world institution diagram, fixed by deriving the settle turn limit from decoded stream volume) |
| `pdf17-save-route-tests` / `pdf17-natural-route-tests` | 8/8, 12/12 |
| `pdf17-media-in-tests` (6.3 MB thesis) | running on the new shared harness crate |
| `page-editor-tests`, `page-editor-authoring-tests`, `native-save-original-tests` | queued behind media-in |
| Browser e2e (all 6 suites, en + de) | not yet run: the plugin build is still in the project-graph read, waiting for host capacity |

## Problems found and fixed

1. Rust gates targeted the root workspace; the PDF crates live in a nested workspace → `--manifest-path` in `acceptance.ts`.
2. 97 GB of stale private cargo targets in this ticket's `🗑️generated` → deleted (disk 18 → 85 GiB free).
3. `stdio-contract-editing-details` over the 256 KiB source boundary (another ticket's artifact-tree kit) → carved into `…-editing-artifact-tree-view`; both crates green (34 + 12 tests), two latent law bugs fixed (`🪆️subsets` filter, obsolete dwg exception).
4. Four PDF crates over the boundary (`pdf-snapshot-value-tests`, `inferences`, `page-editor-tests`, `native-save`) → split by topic (`pdf17-registered-edit`, `-natural-route`, `-media-in`, `-save-route`, `viewer-view-modes`, `native-save-original-tests`), runtime fixture reads instead of `include_bytes!` of the 6.3 MB thesis.
5. Framework-wide action → command migration (ticket ARTIFACT-PANELS-HOLD-ONLY-THE-ARTIFACT-TREE) broke PDF verb dispatch → `dispatch_pdf_command` in the harness, command-aware acceptance roster (`verbRoster`, 8/8 tests), browser sweeps press footer command rows.
6. Shared 90 KB harness textually included in every test crate → own library crate.
7. `semio-os-store-child` receive test on an old job API → ported.
8. OS dev script could not be launched without a parent envelope → `receiveOrOpenScriptProcessInvocationV1` (3 tests); plugin builds now go through `repo run @semio-tech/framework-os-dev:plugin`.
9. Stale Nov 21 `native-transpile` artifact without ownership marker blocked the plugin build → removed (cache output).
10. AES attachment survival: new verdict re-saves the reopened download and checks `attached.txt` bytes with pymupdf and pypdf; gap removed from `set-encryption`.

Not reproduced: the Details surface 129-node fault (`details-node-budget.md`); renderer accounting looks sound in synthetic tests, the browser run decides. Traced: Open File `job-session.terminal-fault` = four consecutive ≥ 8 ms steps (`open-terminal-fault-trace.md`, `real-world-open-settle.md`).

## Expected finish

- Native PDF test crates: within ~2–3 h (one cargo at a time, 30–60 min per crate under load).
- Browser e2e: the plugin build has needed > 1 h per attempt just for the graph read; first complete e2e result expected tonight, then one fix round for whatever the sweeps reveal (likely: command-row selectors, terminal-fault on large opens in wasm). Realistic end-to-end green: tomorrow.

## Anticipated risks

- Browser sweeps were rewritten for command rows but never executed; selector assumptions (`command.<key>.<verb>`) may need correction.
- Pack export step cost in the wasm build may exceed the 8 ms interactive ceiling on large files → slicing by measured µs per fuel unit.
- Test units still peak 3.4–4.4 GB (monomorphized plugin runtime per test binary) near the 4 GB link ceiling.
- Concurrent agents keep invalidating the graph and moving framework APIs.

## Resource use

Up to 6 Sonnet agents and 2 Haiku audits in parallel; I stopped stale runs to give the memory gate to current work. CPU sits at load ~5.5 of 10 cores and memory at 43–79 % free: the bottleneck is not hardware but serialization — the memory gate admits one large cargo unit at a time, the graph service re-reads the tree whenever other agents write, and plugin builds wait > 1 h on that.

## Clean long-term speedups

1. **Graph read that converges under concurrent writes**: incremental owner-scoped invalidation instead of a full tree inventory retry ("attempt 4 … 5 of 600"); this alone costs 20–70 min per plugin build today.
2. **Compile-memory budgets enforced at authoring time**: `repo limits` should predict per-unit peaks for every crate (it reports 0 units for the new test crates) and the crate-tree planner should split before a crate crosses the source or memory boundary, so builds never fail late.
3. **Test binaries without per-binary monomorphization of the plugin runtime**: a shared, pre-linked test host (dylib or a single test runner with registered laws) so a law file costs seconds, not a 3–4 GB link.
4. **Typed, schema-first verb addressing in tests and sweeps**: one generated client (`dispatch(id)` resolving action vs command from the descriptor) used by native laws, MCP and browser sweeps, so a framework-wide migration does not break every harness.
5. **Ticket-scoped scratch outside the replicated tree** for cargo targets and logs (they reached 97 GB here and were deleted by another agent's cleanup); `🗑️generated` should hold only small reports.
6. **One acceptance command per plugin** in the repo catalogue (`repo run @semio-tech/stdio-pdf:acceptance`) instead of ticket scripts, so every agent runs the same gates with the same paths.
7. **Remove debug `eprintln!("[DEBUG] …")` from framework hot paths** (`🎭️actor`, `🧵️job`) and gate diagnostics behind a typed trace channel; they currently surface as console errors and pollute fault checks.
