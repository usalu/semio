# 📊 PDF editor end-to-end: status 2026-11-30 12:30

## Progress

| Area | State |
|---|---|
| Native PDF test crates | green: registered-edit, save-route, natural-route, page-editor (82/82), page-editor-authoring (22/22), native-save-original (23/23); media-in 13/14 (thesis open/edit/save pass, close still open) |
| Graph-free browser build | working: three component wasms, the plugin wasm, the transpile tool and the descriptor are built through `repo cargo` by ticket scripts, so the project-graph read is skipped (it needed > 5 h and was killed at 6.6 GB) |
| Committed PDF descriptor | regenerated; `committed_descriptor` test green |
| Browser e2e | runs end to end for the first time. Run 7: 75/183 verdicts; run 8: 252/502. Most remaining reds are now fixed (harness) or fixed natively (app), awaiting one combined wasm rebuild |
| Large PDF text layer + thumbnails | fixed and verified natively (6/6) |
| Undo/redo in browser | fixed (harness addressed History panel rows); content 13/13 cycles, document subset green |
| History editor on long logs | fixed (ledger build order); native test blocked by another agent's compile break in `semio-plugin-instance-docs`, retry loop running |
| Zoom/fit/search stall | reproduced natively (`publication-stalled`); fix agent on run 11 |
| Thesis close | reconcile spin and close pump fixed; cold-slice retirement fixed, `value-retirement` green; reactor law and the thesis test itself running |

## Problems found and fixed today

1. Plugin build via the project graph is unusable on 16 GB: replaced by the graph-free staged route (`rebuild-pdf-wasm.ts`, `build-native-transpile.ts`, `describe-pdf-plugin.ts`).
2. Ticket scripts called raw cargo (`check-current-build.py`) and bypassed the memory gate, so the warden killed them: everything now goes through `repo cargo`, wrapper deleted.
3. `semio-hub-stdio-pdf` over the source boundary (1.85 MB `include_str!` of the descriptor): read at runtime.
4. Native Save presented artifact kind `stdio.pdf` instead of `s.stdio.pdf`: the descriptor emitter refused it; fixed in `🏭️factory.rs`.
5. Committed descriptor stale: regenerated.
6. Thesis 30 s host lifetime: harness modelled one deadline across all ~95k turns; the real host issues one per turn. Fixed in the harness; the teardown abort became a diagnostic.
7. Browser "context closed": the host warden SIGKILLs browsers without a capacity grant; every suite now runs under `repo capacity run`.
8. Command argument rows, Insert Page Execute off-screen, stale tree selectors, History-panel undo/redo, redo-gap snapshot noise: harness fixes.
9. Text layer and thumbnail strip exceeded the 103-node window body budget on the 65-page thesis: windowed around the current page.
10. History editor starved by the commands window in the shared node ledger: build order fixed.
11. Close livelock: reconcile kept arming for closing instances; close pump made one third of a step per turn; collections retired one element per ladder walk. All three fixed with framework regression tests.
12. Repo tool: `.storybook` missing from the snapshot roots (17 min restart loop per cargo run) fixed; stale Go launcher crashing on the missing `bindings.json` reinstalled; snapshot-mode symlinked `.cache` breaks storage laws (workaround `SEMIO_SOURCE_SNAPSHOT_MODE=off`, owner decision pending).
13. `pgrep -f "bin/cargo"` wait loops matched their own command line and waited forever: all waits now use `pgrep -x`.
14. `[DEBUG lifecycle-stall]` eprintln probes removed from the framework store path.

## Expected finish

- Zoom stall fix and the thesis close test: next 1–2 h (native).
- One combined PDF wasm rebuild with all native fixes: ~90 min after that.
- Full acceptance rerun (gates + e2e): ~1–2 h, then one triage round for what remains.
- Realistic green end-to-end: late today or tomorrow morning, assuming the shared build tooling stays usable.

## Anticipated risks

- Concurrent agents keep breaking the build tooling and shared crates (snapshot mode, launcher, `FrontierRead` compile break); each costs 30–60 min.
- A retirement backing larger than one turn's release grant still stalls (needs an engine-level release lane or grant accrual).
- Remaining e2e reds not yet seen because earlier failures masked them (German locale, views undo rail, protected suite).
- Test-unit link peaks of 3.4–4.9 GB against the 4 GB budget.

## Resource use

Up to 5 Sonnet agents in parallel on disjoint areas, one cargo at a time by design (16 GB host, memory gate). The bottleneck is serialized compilation (60–90 min per wasm build, 20–40 min per test crate) and shared-tooling breakage, not agent count; more agents would only queue on the same cargo slot. CPU sits around half load, memory 40–65 % free.

## Clean long-term speedups

1. **Graph-free, incremental plugin build as the official path**: promote the ticket's staged route into a repo target (`repo run @semio-tech/stdio-pdf:stage`) so no agent waits on a full project-graph read.
2. **Stable toolchain releases for the repo tool**: version the launcher and repo TS like a product (pinned release, canary lane), so an in-progress edit by one agent cannot break `repo` for every other agent on the machine.
3. **Snapshot mode and storage laws designed together**: either resolve cache capsules at the live root or mirror them physically; then remove the env-var workaround.
4. **Test binaries without per-binary monomorphization**: one shared pre-linked test host per plugin so a law costs seconds, not a 3–5 GB link.
5. **Budget-aware UI kits**: windowed lists that size themselves from the remaining node ledger, so no surface can fail admission on large documents; lint any unbounded list in a window body.
6. **Zero-progress is never silent**: every retirement and mutation leaf must advance or return a typed refusal; a framework law that fuzzes large collections and records.
7. **One generated verb client for tests and sweeps**: resolve action vs command vs history row from the descriptor so a framework migration does not break every harness.
8. **Capacity-aware harness runner**: browser and cargo jobs always acquire grants through one runner; never hand-rolled `pgrep` waits.
9. **Ticket scratch outside the replicated tree** for large targets and logs.
