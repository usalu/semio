# 📈 Progress, Outlook and Velocity — 2026-12-08 03:00

## Where we stand

The last full acceptance run (r77, gates skipped) failed in three clusters. It also left 37 features UNPROVEN; see `📓️unproven-audit-r77.md`.

All three clusters now have root-cause fixes in the source. A clean all-green run has not happened yet. The wasm plugin must be rebuilt with these fixes, and acceptance must be rerun with the gates stage and the connected (multi-user) report.

### Fixed (source)

| Problem | Root cause | Fix | Note |
|---|---|---|---|
| Missing `page` argument fields (properties, docA en/de) | Rows were hidden behind the footer tab strip, so clicks hit the "Artifact" tab | Framework CSS `scroll-padding-block-end` on panel scroll areas, plus a harness `clickUncovered` that centres the row | `📓️page-arg-field.md` |
| Clipboard paste missing | Harness drift: copy, cut and paste are now framework commands | `sweep-content.ts` uses the command panel | `📓️clipboard-paste.md` |
| Thesis open stalled (300 s wall, continuation livelock) | The TS command-ingress drain cut drains that answered `more-work` | `commandIngressDrainContinuesV1`; stalls are left to the guest's own zero-progress fault; `fuel-used` is shown as progress | `📓️thesis-open-stall.md` |
| About 3 s per canvas page request | The guest repainted, serialized and hashed the whole 6.7 MB scene for every page | Retained page memo (`prepare_scene_pages` and `scene_surface_from_pages`); tests green; wasm check clean | `📓️thesis-open-performance.md` |
| About 28 % of worker time in jco clock glue | One host clock read per guest step | `InstantDeadline` stride; 7 + 4 tests green | `📓️guest-clock-reads.md` |
| `semio.hop.*` measures leaking on the main thread | The measure buffer was unbounded | `HOP_TRACE_MEASURE_RETENTION` = 256 per span | — |
| `repo test-file` refused `std-env` | The closure loader picked the CJS entry; there was also a sealing hole | ESM resolution with `Bun.resolveSync`; guard tightened; 5/5 sites green | `📓️test-file-std-env.md` |
| Two plugin-runtime suite failures; stale `::selection` test | Product code lagged its tests | Fixed; 161/161 and 18/18 green | `📓️selection-colour-test.md` |
| Stdio descriptor probe refused (`duplicate window kind`) | A bulk edit at 17:50 registered `snapshot_source_window_definition` twice in 62 editors | Duplicates removed; `semio-framework-value` dependency added to three Space crates | `📓️connected-r78.md` |
| `semio-plugin-actor-host` test target did not compile | Other agents' API drift (`PagedBytes` path, `RetainedAllocationEffect`) | Three test files ported; **compile pending** | `📓️guest-clock-reads.md` |
| Two failing page-editor tests | Probably the duplicate window kind above | **In progress** | `📓️thesis-open-performance.md` |

## In flight

1. **Connected proof and full acceptance** (Sonnet agent). The Space and Stdio wasm were rebuilt as r78e and include every fix above. The space is activated, and the native host and connected owner are building and running now; `r78-connected.log` is live. After that comes the full acceptance run (gates and e2e, en and de, with oracles), using `PDF_ACCEPTANCE_CONNECTED_REPORT`.
2. **Actor-host executor tests** (Sonnet agent). Queued again at 3 GB.
3. **Page-editor tests** (Sonnet agent). Queued again at 3 GB.

## Expected finish

- The Rust test confirmations should take about 1–2 h once admitted.
- The connected owner should be running within about 1 h.
- The full acceptance run takes about 3–4 h: it rebuilds the browser plugin (about 1.5–2.5 h), then runs the sweeps for 2 locales × 6 suites, where the thesis open alone takes about 8 min.
- **First all-green attempt: about 6–8 h from now (early afternoon, 2026-12-08).** That assumes no new blocker. Each new failure that needs a wasm change costs another 2–3 h round trip.

## Anticipated risks

- The thesis save/reopen phase hit the 1,200,000 ms step deadline in r77. The canvas memo should remove most of that time, but this is unproven until the next run.
- Concurrent bulk edits by other agents keep breaking compile targets. The duplicate window kind and the actor-host test drift are two examples, and more breakage is likely.
- Gates were skipped in r77, so the gates stage may surface new failures.
- Five UNPROVEN features depend only on the connected report: `exportMediaFile` and the four presence features.

## Resource use: honest assessment

- **Memory** (16 GB) is the binding constraint, not CPU. Load is about 5 on 10 cores, so CPU is only half used.
- Two test runs were starved for 2.5 h: they each asked for 6 GB while only about 3.2 GB was spare. They are now queued again at 3 GB. This was a coordination mistake on my side.
- Agents: three Sonnet executors are running. I did not add more, because more parallel cargo work cannot fit in memory. Extra agents would only queue.
- Wall-clock time is dominated by serial wasm rebuilds (about 2 h) and by the capacity queue, not by agent reasoning.

## Clean long-term velocity improvements

Ranked by expected wall-clock saving per agent-hour.

1. **Incremental, sharded wasm plugin builds.** A one-crate change rebuilds the whole `stdio-pdf` component in 1.5–2.5 h. Split the component per subset and editor, give each its own cached artifact, and link through the component model at load time. Only the changed shard rebuilds, which should take minutes.
2. **Native-first test lane for guest logic.** Every guest behaviour should be provable natively, fast and under `cargo test`. The memo and the clock stride were. The wasm and browser e2e then only proves integration, not logic, which cuts the number of 2 h round trips.
3. **Memory-aware request sizing in `repo capacity`.** Reserve from the measured historical peak per command fingerprint, not from the caller's guess. Refuse at enqueue a request that can never fit beside the current tenants, with a clear suggestion. Add age-based priority so a waiting job is not starved behind a long-running one. This would have saved 2.5 h tonight.
4. **Remote and fleet build offload.** The shared work fleet is in development. Route cargo and wasm builds to idle fleet machines with large memory and share the content-addressed cache, so a laptop with 16 GB never compiles the 6 GB wasm link itself.
5. **Bulk-edit guardrails.** Mechanical edits across 60+ editors should go through a codemod tool, not raw replacement. The tool runs `cargo check` on the affected crates and the descriptor probe, and refuses to land a broken tree. Duplicate registration should be a compile-time error, through `const` id tables, not a runtime probe failure discovered hours later.
6. **Ticket folder hygiene contract.** `🗑️generated` should hold per-agent subfolders, such as `🗑️generated/<agent-run>/`. Cleanup then deletes only its own subfolder, so one agent cannot wipe another agent's evidence, as happened to the connected proof.
7. **Acceptance runner checkpointing.** Persist per-suite and per-locale verdicts keyed by the built-artifact digest. A rerun skips suites whose inputs did not change and rebuilds nothing when the wasm digest matches. A full run would become a delta run.
8. **Fast harness drift detection.** Selector and command drift, such as the clipboard paste moving to the command panel, cost a full e2e cycle to discover. Generate harness selectors from the schema-first command and window declarations, and add a 30-second smoke step that resolves every selector before the long sweeps start.
9. **Lightweight progress probes for long phases.** The thesis-open and canvas waits are now progress-aware. Make this a harness primitive with defaults: phase timeouts scale with observed progress instead of fixed wall limits.
10. **Single source for agent memory budgets.** Agents should read the recommended `--memory` and `-j` values from `repo capacity advise <command>` instead of hard-coding guesses such as `6g`, which is invalid and was rejected, or 6144, which starved.
