# 🔎 XLSX Plugin Open Items Audit

Read-only audit of the two prior XLSX tickets and the RUNNING-XLSX goal, dated 2026-12-14. No repo file was edited, no build, test or browser was run, and no git command was used. This file is the only output.

## Scope, sources and coverage

Abbreviations used below:

- **[T1]** = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR/`
- **[T2]** = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL/`
- **[G]** = `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎯️goals/RUNNING-FRAMEWORK/RUNNING-PRODUCTS/RUNNING-OS/RUNNING-S/RUNNING-PLUGINS/RUNNING-STDIO/RUNNING-XLSX/🎯️goal.json`

Coverage, stated honestly:

- **[T1] is large.** It holds 1,048 markdown files (about 3.8 MB). Every file was triaged by an open-item marker grep (566 files matched). Read in full or in the relevant sections: `codex-xlsx-end-to-end.md`, `codex-xlsx-current-verification.md`, `codex-german-full-acceptance.md`, `codex-office-link-admission.md`, `codex-native-fixture-audit.md`, `codex-reopen-diagnosis.md`, `XLSX-REOPEN-INVESTIGATION.md`, `codex-native-oracle-audit.md`, `xlsx-restore-native-close-dec14.md`, `xlsx-array-mount-and-close-items-dec13.md`, `xlsx-progress-and-throughput-2249-dec13.md`, `xlsx-progress-next-milestones-dec13.md`, `xlsx-status-development-speed-dec13.md`, `xlsx-performance-gates-audit-dec13.md`, `xlsx-current-e2e-gates-review.md`, `public-xlsx-workflow-acceptance-map.md`, `xlsx-readiness-frontier.md` (sections up to 2026-12-10 header area and the 2026-12-12 sections), `claude-xlsx-action-coverage-audit-2026-11-30.md`, `claude-xlsx-feature-matrix-2026-11-27.md` (table headers and the Open section), `claude-e2e-gaps-2026-11-28.md`, `claude-status-2026-11-29.md` (grep), `xlsx-descriptor-gates.md` (first 80 lines), `xlsx-status-0755-dec13.md` (head). The other roughly 150 xlsx-named files and the roughly 880 non-xlsx files were not read individually; a file that is not listed here was not read in full.
- **[T2] is complete for its core.** Read in full or near-full: `📓️progress.md`, `status-2026-12-09.md`, `taxonomy-v2-v6.md`, `editor-catalog.md`, `descriptor-regeneration.md`, `hub-descriptors-and-catalog.md`, `semio-image-carve.md`, `add-sheet-stall.md`, `receiving-gate-mystery.md`, `integration.md`, `xlsx-window-model-journey.md`, `xlsx-philosophy-audit.md`, `transitional-media-in.md`, `ts-typecheck.md` (head), `xlsx-pane-boot.md` (first 30 lines). `rules-audit.md` (60 KB) was grepped only; its remaining findings were not enumerated. `changed-files.md` (118 KB) was not read. Items marked "resolved per progress" below rely on the progress table in `📓️progress.md`, not on a re-read of each named file.
- **[T2] `📌️important/` contains only `📝️.md`, a 0-byte file.** Nothing to read.
- **Other tickets with xlsx mentions in the requested window** (grep of every `🎫️ticket.json`): `🎆️26/🌙️11/☀️20/COMPLETE-…`, `🎆️26/🌙️12/☀️06/ALIGN-…` and `🎆️26/🌙️12/☀️14/GET-XLSX-PLUGIN-WORKING-END-TO-END` (this audit's own folder). Excluded by month: `🌙️07/☀️23/GET-PROCESS-…`, `🌙️08/☀️10/ARTIFACT-SYSTEM-…`, `🌙️08/☀️11/ARTIFACT-STANDARD-SUBSETS-…`, `🌙️08/☀️27/SUBSET-SCOPED-…`. Folder names with "excel" in November–December: none beyond these (`🌙️10/☀️28/GRASSHOPPER-AND-EXCEL-NAKAGIN-CLIPS` is October).

## Ticket and goal state

| Item | State | Evidence |
| --- | --- | --- |
| Goal `RUNNING-XLSX` | open, due 2026-12-31, GitHub issue `usalu/semio#2758` | [G] |
| [T1] COMPLETE-THE-WELL-KNOWN-XLSX | closed 2026-12-01 05:20, reopened 2026-12-05 20:10 ("Get XLSX working end to end for the user"), no close after that: **open** | [T1] `🎫️ticket.json` |
| [T2] ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL | closed 2026-12-08 19:14, reopened 19:14:20 for V2–V4, V5–V6, hub descriptors and editor catalog: **open** (progress says "Ticket: Open") | [T2] `🎫️ticket.json`, `📓️progress.md` |
| GET-XLSX-PLUGIN-WORKING-END-TO-END (this folder) | open, opened 2026-12-14 00:00:09; other agents write `rust-tests.md`, `ts-tests.md`, `live-journey.md` here | `🎫️ticket.json`, `📓️progress.md` |

Cleanup state that contradicts a ticket summary:

- [T2] `🎫️ticket.json` summary says "Build caches (43 GiB) and 🗑️generated are deleted", but `🗑️generated/` still exists with `catalog/` (25 entries), `docx/`, `pdf/`.
- [T1] `🗑️generated/` is about 802 MB with 1,283 entries (modified 2026-12-14 00:16), which is active or unclean. CLAUDE.md requires deleting generated output before close.

## Open items

Columns: **ID**, the open item, source (`file`, section), whether a later document says it was resolved, and the concrete check that proves it done. "No" means no later document in the sources read says it was resolved.

### A. Native array replacement, Store and mounted editor [T1]

| ID | Open item | Source | Resolved later? | Concrete check |
| --- | --- | --- | --- | --- |
| A1 | No trusted source revision or eligible builder. g1-m11 is retired for stale-base publishing; its staged daemon fails self-check (missing native unlink module); zero ready workers; fleet detail endpoint HTTP 401; local disk 3.5–4.0 GiB against an 8 GiB production admission floor and 4.28 GiB replica reserve. Convergence unverified. | `xlsx-restore-native-close-dec14.md` "Production integration"; `xlsx-progress-and-throughput-2249-dec13.md` "Resources and convergence"; `xlsx-progress-next-milestones-dec13.md` "Resources and convergence" | No (Dec 14 is latest) | `repo fleet_status` (or `repo capacity_status`) shows at least one ready worker for the XLSX source digest; then `repo run @semio-tech/stdio-xlsx-rs:check --lang=en` exits 0 on that worker. |
| A2 | Production typecheck of the combined array-replacement candidate (149 staged paths, `generated/array-close-items-final/restore-close/combined.patch`) not run. The native callback chain is "unverified" (standalone fixtures only). | `xlsx-restore-native-close-dec14.md` "Evidence" and "Production integration" | No | Apply the combined patch on one pinned revision, `repo typecheck` on the xlsx base and store crates, then `repo cargo --store=shared --configuration=prototype -- test --locked --manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml -p semio-s-artifact-stdio-xlsx-base --test mounted_store` with the new array-replacement case added. |
| A3 | Mounted paste, undo, redo, save and independent reopen of array replacement on one trusted revision never run. The last verified mounted build predates the staged work. | `xlsx-restore-native-close-dec14.md` "Production integration"; `xlsx-progress-next-milestones-dec13.md` "What finishes next"; `xlsx-status-development-speed-dec13.md` "Timing" | No | `zsh xlsx-acceptance.sh <served-url> journey-en journey-de` on a fresh publication (exit 0), plus `e2e-array-paste.ts` (Dec 13, present in [T1]) with openpyxl check of the saved workbook. |
| A4 | Real Store dispatcher drops the original loan that the new array implementation needs. Edit and Replay source plumbing staged, not integrated. | `xlsx-progress-and-throughput-2249-dec13.md` "Progress"; `xlsx-progress-next-milestones-dec13.md` "Long-term improvements" 4 | No | A mounted test in which the loan reaches Edit and Replay and the input-loan assertion passes (test name to be created). |
| A5 | Native worksheet close quoting: the erased close exposes the next child's demand and work but not its copied-item count; a fixed count of one underquotes. Route-envelope bytes need a native admission test at the minimum grant. | `xlsx-status-development-speed-dec13.md` "Problems and remaining work" 1 | Partly: Dec 14 fixed backing, scratch and factory quotes; the worksheet child quote and the minimum-grant route test are not mentioned | A native test that a minimum-grant worksheet close is admitted and retires (name to be created), plus the read-only item-demand projection. |
| A6 | Store ownership: carry original mutation, snapshot and publication-path proofs into replay and close; run the normal editor path with durable unchanged decisions and canonical inverse; test failed and cancelled edits at each retained phase. | `xlsx-status-development-speed-dec13.md` "Problems and remaining work" (Store ownership, Release verification) | No | `mounted_store` cases for failed and cancelled edit at each retained phase (names to be created), all passing. |
| A7 | Suspension, reconnection and cancellation scenarios for array and paste operations: "real suspension and reconnect tests remain open". | `xlsx-restore-native-close-dec14.md` "Production integration"; `xlsx-progress-and-throughput-2249-dec13.md` "What finishes next" | Partly: registered multi-cell cancellation and exact retry passed in the mounted suite (`xlsx-readiness-frontier.md`, Dec 10) | `mounted_store` reconnect case: suspend at each reply boundary, reconnect, final workbook equals the uninterrupted run. |
| A8 | Pending factory actions, reserved Restore frame backing, inverse backing release and post-revision scratch lacked exact native counts. | `xlsx-array-mount-and-close-items-dec13.md` "Retained array mount" | Yes, quotes implemented (Dec 14); the native callback chain itself is still unverified (see A2) | Three extracted factory selector tests (Dec 14 receipts) plus the A2 `mounted_store` run. |
| A9 | Base mounted target not run on the current cut. Earlier 22/22 mounted results predate the staged ingress, packet and Store work. | `xlsx-current-e2e-gates-review.md` para 1–2; `public-xlsx-workflow-acceptance-map.md` table | No | `repo cargo --store=shared --configuration=prototype -- test --locked --manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml -p semio-s-artifact-stdio-xlsx-base --test mounted_store` exits 0 on the current cut, with a source receipt. |
| A10 | Strict and Transitional mounted regressions not rerun on the same cut. | `public-xlsx-workflow-acceptance-map.md` (last paragraph, "Run the existing Strict and Transitional mounted regressions") | No | The same `repo cargo ... --test mounted_store` form with `-p semio-s-artifact-stdio-xlsx-strict` and `-p semio-s-artifact-stdio-xlsx-transitional`, exit 0. |
| A11 | XLSX aggregate compile budget: predicted 2,599 MB against a 2,048 MB budget; three related crates within 20% of their line limit. | `codex-xlsx-current-verification.md` "Repository Limits" | No | `repo` limits report shows the XLSX aggregate within budget, or its carving entry is updated and the report is green. |
| A12 | Ticket path length: the normal staged directory under this ticket would exceed 256 characters for some sources (CLAUDE.md forbids this). | `xlsx-restore-native-close-dec14.md` "Production integration" | No | Find the longest path under the ticket and any staging folder; it must be under 256 characters. |

### B. Browser journeys, live pane, I/O and Hub [T1] and [T2]

| ID | Open item | Source | Resolved later? | Concrete check |
| --- | --- | --- | --- | --- |
| B1 | Current-cut English and German journeys fail. `browser-qualified-native-lifecycle-journey-en.log`: "Saved workbook has no active local document". `browser-qualified-kept-reopen-journey-en.log`: local-catalog lookup fails. `browser-qualifying-journey-de.log`: missing sheet insertion. These logs are cited by the gates review; they were not re-checked in this audit. | `xlsx-current-e2e-gates-review.md` para 3 | No. Dec 1 57/57 passes used an older Office digest. | `zsh xlsx-acceptance.sh <served-url> journey-en journey-de` on a fresh publication, exit 0, with `🗑️generated/acceptance/status.tsv` recording both. |
| B2 | Office component must be rebuilt and published from the current Rust source. Dec 1 digests `abd1c3f4…512` and `b891893a…635` predate later Rust changes. | `codex-xlsx-end-to-end.md` "Browser checks"; `codex-xlsx-current-verification.md` "Office Browser Package" | No | `SEMIO_BUILD_MODE=prototype SEMIO_LANGUAGE=en repo ./📜️script.ts components iterate stdio-office` succeeds, then the SHA-256 of the Office module served by the host equals the published digest. |
| B3 | Hub I/O matrix for `stdio-office/xlsx` not passed on the current cut in English or German. Authenticated Hub acceptance unverified. An earlier English run failed with `app-channel.disposed` and no exported file. | `codex-xlsx-current-verification.md` "Hub Matrix"; `public-xlsx-workflow-acceptance-map.md` "Save and reopen"; `xlsx-current-e2e-gates-review.md` item 2 | No | `repo run os-hub:io-matrix --exclude-dependencies -- --serve <served-url> --locale en --only stdio-office/xlsx --tag <tag> --out <ticket>/🗑️generated/io-matrix` and the same with `--locale de`, both exit 0 with an exported file and an authenticated run. |
| B4 | Live pane route. The Dec 7 verdict says no route is confirmed end to end. Dec 8 used port 6272 live (navigator stall reproduced there), but the Dec 1 German run found the standalone host on 6272 refusing connections. Current state unknown. | `xlsx-pane-boot.md` "Verdict"; `codex-german-full-acceptance.md` para 2; `add-sheet-stall.md` "What is established" | Partly (Dec 8 live use of 6272) | `zsh xlsx-pane-boot.sh` finishes with the pane beacon `ready`; `curl -sI http://127.0.0.1:6272/` returns 200. |
| B5 | Reopen from the local catalog after close and reload, German: zero editor windows observed within 120 s. Root cause not confirmed. A WGPU startup catalog delivery race is recorded at source level. | `codex-reopen-diagnosis.md`; `XLSX-REOPEN-INVESTIGATION.md`; `public-xlsx-workflow-acceptance-map.md` "Save and reopen" | Partly: an isolated German run reopened in 22 s (Dec 1 `codex-xlsx-current-verification.md`); WGPU race not resolved | The German journey reopen step passes with the 5-minute deadline on a fresh catalog; the WGPU catalog locator check (`wgpu-local-catalog-locator.md`) passes. |
| B6 | Mobile: full save, reopen, undo and history on mobile not verified. Only boot and displayed or cached values are covered. | `xlsx-current-e2e-gates-review.md` para 3; `public-xlsx-workflow-acceptance-map.md` "Accessibility and language" | No | A mobile-viewport variant of `e2e-journey.ts` for en and de covering save, reopen, undo and history, with exit 0. |
| B7 | Accessibility and i18n not covered end to end. The sheet-tree label defaults to `ui::Label::default()` with no en or de text (`base/🪟️main/🦀️.rs:110`). Grid axis labels, definition name and mode and window labels have no e2e assertion. No WGPU end-to-end grid, edit, save, reopen or history accessibility journey. | `claude-xlsx-action-coverage-audit-2026-11-30.md` "Declared but not exercised"; `public-xlsx-workflow-acceptance-map.md` "Accessibility and language" | Partly: i18n grid fallbacks made exhaustive (`📓️progress.md`, [T2]) | Localized label assertions in en and de for every declared label, plus a role-based keyboard journey on the WGPU renderer. |
| B8 | Declared actions with no XLSX implementation: `moveSnapshotValue` and `renameSnapshotKey` (edit rules return None, refused as `unsupported-path`); the `external-references` resource is `unimplemented`. | `claude-xlsx-action-coverage-audit-2026-11-30.md` "Declared without an xlsx implementation" | Partly: copy, cut and paste now implemented (same doc, follow-up) | Either implement the two actions where the path is meaningful (sheet reorder, sheet rename) or remove them from the declaration, then an `e2e-features.ts` check for the chosen behaviour. |
| B9 | Declared but never exercised end to end: `revertToCommand`, `commitCheckpoint`, `createAlternative`, `switchAlternative`, `checkoutCheckpoint`, the 13 `historyEdit*` verbs, `setHistoryCommandFilter`, `noteShellCommand`, `hostEvent`, `cancelTypedOperation`, `recordTutorial`, `importArtifactDocument`, `replaceSnapshotSource`. | `claude-xlsx-action-coverage-audit-2026-11-30.md` "Declared but not exercised" | Partly: German history replay 71/71 (`codex-history-conflict-recovery.md`) | An automated check that each declared action id has a passing e2e case, with the list of uncovered ids empty. |
| B10 | Large-sheet editor flicker: remount loop for sheets above about 32 to 49 used rows. | `claude-e2e-gaps-2026-11-28.md` "D1 open product defect" | Yes, reported fixed (row 9 of `claude-status-2026-11-29.md`, "Tree kit seated holds rows"); `codex-native-oracle-audit.md` requires a fresh reproduction | `PROBE_ABS=<51-row fixture> bun e2e-probe-flicker.ts` with no remount, and `e2e-features.ts` checks `large-sheet:stays-mounted` and `large-sheet:bottom-row-reachable` passing in en and de. |
| B11 | Native gates in `xlsx-acceptance.sh` (`gate-rs-check`, `gate-rs-test`, `gate-rs-quick`, `gate-rs-sqlite`, `gate-ts-check`, `gate-ts-test`, `contract`) never recorded green on a current cut. Blocked by infrastructure on Nov 28; the Dec 1 check only ran `zsh -n` on the wrapper. | `claude-xlsx-feature-matrix-2026-11-27.md` "Open (2026-11-28)"; `codex-xlsx-end-to-end.md` "Verification scope" | No | `zsh xlsx-acceptance.sh <served-url>` runs every step, then `zsh xlsx-acceptance.sh --verdict` exits 0. |
| B12 | Native Windows and Linux cases not run. Fleet admission failed for both platforms; no matching checkout enrolled. | `xlsx-readiness-frontier.md` "Remaining acceptance" 5; `xlsx-current-e2e-gates-review.md`; `public-xlsx-workflow-acceptance-map.md` | No | The Base mounted target and the e2e journeys run on a Windows and a Linux checkout, both exit 0. |

### C. Oracle comparisons [T1]

| ID | Open item | Source | Resolved later? | Concrete check |
| --- | --- | --- | --- | --- |
| C1 | openpyxl and jszip oracles not replayed. openpyxl is not installable offline; the jszip script cannot resolve its package from the ticket folder. The unreferenced shared-string pool is invisible to calamine and to the zip plus quick-xml reader; only openpyxl sees it. | `codex-native-oracle-audit.md` sections 3–4 | No | `repo tools exec uv -- run --frozen --no-dev --group test --python <3.14 interpreter> python ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🔮️oracles/🔭️third-party-generators/🐍️.py verify` exits 0 (the generator's own documented command, `generate-unreferenced` included). |
| C2 | Subject-side feature rows for the oracles not executed. `repo test` on the feature file printed nothing; the project graph is unpublished; the `sut` feature laws were not run. | `codex-native-oracle-audit.md` "NOT run" | Partly: exhaustive mutation parity passed 104 phases (`xlsx-readiness-frontier.md`, Dec 12 03:42) | `repo run @semio-tech/repo-test-domain:test-parity -- exhaustive --owner '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx' --case mutate-xlsx-ecma-376`, plus a passing run of the subject feature file once the graph is published. |
| C3 | Calculation: the general calculation route still needs incremental graph evaluation. The 8,192-cell SQLite chains and 512-cell LibreOffice samples pass, but the general route does not. | `xlsx-readiness-frontier.md` "December 10 follow-up" | Partly | `repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🔮️oracles/📦️packages/🦀️rust/Cargo.toml' --test calculation-properties` passing, plus a general-expression incremental-evaluation test. |
| C4 | Formula cache after current save and reopen needs a run on the current publication. | `public-xlsx-workflow-acceptance-map.md` "Cell edit and calculation" | No | `e2e-formula-cache.ts` (Dec 10, in [T1]) against the fresh publication, with openpyxl cached values equal to the recalculated results. |
| C5 | Viewport: a current-generation reusable worksheet index needs native implementation; the index candidate needs the real render scheduler; repeated same-revision scroll testing over sparse and dense sheets not done. | `xlsx-readiness-frontier.md` "Verified behavior" (Worksheet viewport) and "Remaining acceptance" 4; `xlsx-readiness-frontier.md` Dec 12 04:44 | No | `e2e-viewport-workload.ts` (Dec 11, in [T1]) on sparse and dense sheets, plus a native index-invalidation test. |

### D. Archive and large data [T1]

| ID | Open item | Source | Resolved later? | Concrete check |
| --- | --- | --- | --- | --- |
| D1 | Shared-text archive reopen stalled: a nine-case native workload passed eight and failed shared-text archive reopen. | `public-xlsx-workflow-acceptance-map.md` (final paragraph); `xlsx-readiness-frontier.md` (Dec 12) | No | The nine-case workload (run `20261212T121701741Z-35772-yl8euc` baseline) passes all nine cases, with the shared-text reopen included. |
| D2 | 16,384-cell archive faults at the handoff to the replacement; archive replay stall hypothesis not confirmed on the maximum-size archive. | `xlsx-readiness-frontier.md` Dec 12 03:42 and 04:04; `archive-replay-stall-investigation-codex.md` | No | The maximum-size archive (16,384 cells) saves and reopens with no fault, on the current cut. |

### E. Performance [T1]

| ID | Open item | Source | Resolved later? | Concrete check |
| --- | --- | --- | --- | --- |
| E1 | No performance sign-off. Median and p95 edit time, peak memory, cancellation-to-idle latency and scaling by workbook and paste size are not measured on one revision. | `xlsx-status-development-speed-dec13.md` "Timing"; `xlsx-performance-gates-audit-dec13.md`; `xlsx-progress-next-milestones-dec13.md` "What finishes next" | No | A mounted benchmark on one revision that records median and p95 edit time, peak memory, cancellation latency and scaling at 1k and 16k cells, with receipts. |
| E2 | The existing array edit still rescans worksheet data; the faster candidate has no mounted benchmark. | `xlsx-progress-and-throughput-2249-dec13.md` "Progress" | No | Before and after benchmark on the same fixture, with the faster candidate showing a lower median. |
| E3 | Earlier numbers (16,384-cell vacancy 2.51 s, occupied 3.82 s; native Boolean packet 6.12 s) are component or pre-Store evidence, not present end-to-end performance. | `xlsx-performance-gates-audit-dec13.md` para 2 | No | The same workloads through the Store path, with the metrics in E1. |

### F. Hub descriptors, editor catalog and build [T2] and [T1]

| ID | Open item | Source | Resolved later? | Concrete check |
| --- | --- | --- | --- | --- |
| F1 | Hub `editor_catalog` not green across the catalog. Dec 9: XLSX 6 of 6 laws pass; media 8 of 8; text 15 of 16 (fixture fixed since); office 13 of 20 (DOCX fix pending verification, IDML gap); main owner 1 of 2 (harness fixed since); pdf, cad, bim, semio, mesh, image need a rerun. | `status-2026-12-09.md` "Rest of the catalog"; `📓️progress.md` "Hub editor catalog" | No | `repo cargo -- test -p semio-hub-stdio --test editor_catalog` (or `editor-laws-run.sh` for each carved owner) with every owner green and `EDITOR_COUNT` 90. |
| F2 | Hub `shipped_fleet` test not run; it still imports `semio_os_kernel::{pack::snapshot::…}` (line 665) and needs the same migration. | `editor-catalog.md` "Not migrated, same stale path" | No | `hub-cargo.sh "🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust" test -p semio-hub-stdio --test shipped_fleet` exits 0. |
| F3 | Hub catalog counts test (`full_catalog_preserves_definition_codec_and_ledger_counts`, feature `full-artifact-catalog`) never observed. The workspace lock refresh failed with "cyclic package dependency: semio-s-artifact-stdio-pdf-tests-2 depends on itself". | `xlsx-descriptor-gates.md` "1 and 2. Not completed" | No | `repo cargo -- test --manifest-path 🌎️hub/🧩️compositions/🗄️stdio/🔌️plugin/📇️catalog/📦️packages/🦀️rust/Cargo.toml --lib --features full-artifact-catalog` passes, after the pdf cycle is removed. |
| F4 | Descriptor pairs: 11 pairs confirmed fresh on Dec 8–9, but any later editor edit makes them stale again. | `semio-image-carve.md` "Descriptors regenerated (all 11)"; `descriptor-regeneration.md` (9 of 11 at that time) | Yes as of Dec 8 23:12; must be rerun after any edit | `zsh carve-descriptor.sh` (or `hub-descriptors.sh`) regenerates no pair and every `descriptor_is_fresh` test prints `ok. 1 passed`. |
| F5 | IDML: the snapshot `schema` field was added (Dec 9). The `semio-s-artifact-stdio-idml-tests`, `-story` and `-any` test crates do not compile; one lib failure `genuine_generic_issuer_decides_preflights_inverts_and_commits_idml` (480-byte allocation) is open. | `editor-catalog.md` "IDML snapshot schema identity"; `status-2026-12-09.md` "Open" | Partly (schema field added) | `-p semio-s-artifact-stdio-idml --lib` fully green and the three idml test crates compile and pass. |
| F6 | DOCX standalone pack decode fix not verified; its crate build is blocked by `semio-os-store-one-item` compile errors. | `editor-catalog.md` "DOCX standalone pack decode" | No | `test -p semio-s-artifact-stdio-docx-base sqlite_snapshot_docx_standalone_pack_decode_needs_no_caller_work_loan` passes. |
| F7 | TypeScript shell typecheck not feasible: `tsc --noEmit -p 🧰️framework/🛍️products/💻️os/tsconfig.json` runs out of heap at the default 4 GiB and at 5 GiB. Error count for the project unknown. | `ts-typecheck.md` section 1 | No | A typecheck that completes (split project or a larger heap within the guard) with zero errors in the shared shell modules. |
| F8 | Repo CLI not used in [T2]: `repo` failed there, so native cargo wrappers (`xlsx-cargo.sh`, `hub-cargo.sh`, `taxonomy-cargo.sh`, `carve-cargo.sh`) were used. CLAUDE.md requires `repo`. | `📓️progress.md` "Problems Faced and Fixed" 12; `taxonomy-v2-v6.md` "Tests run" | No | The same subcommands run through `repo cargo` with exit 0 and a receipt. |

### G. Window model and UI [T2]

| ID | Open item | Source | Resolved later? | Concrete check |
| --- | --- | --- | --- | --- |
| G1 | Navigator "Add worksheet" button never completes live: `interactive-job.publication-stalled` after the zero-unit state. Root cause not found; only the wrapper gate `receiving:adaptive-not-admitted` fires. The palette route works. | `add-sheet-stall.md` "What is established" and "Where the remaining suspicion points"; `receiving-gate-mystery.md` sections 1–3; `📓️progress.md` "Found by the Browser Journey" 2 | No (the GET-XLSX ticket records the stall still open on 2026-12-09) | After the next live press, the reactor prints `[TRACE] receiving exit=<gate>` naming the refusal; the press settles and the navigator shows the added sheet. |
| G2 | Worker-stage starvation under the interactive grant. The Base law `worksheet_lifecycle_commands_from_the_palette_settle_under_the_interactive_grant` was `#[ignore]`d in `add-sheet-stall.md` (`2 passed; 0 failed; 1 ignored`, Dec 8 10:19). A later run in `receiving-gate-mystery.md` (Dec 8 13:34) reports `45 passed; 0 failed; 0 ignored`, which suggests the law was re-enabled, but that document names only the pressed-navigator variant as passing under the interactive grant. | `add-sheet-stall.md` "Results"; `receiving-gate-mystery.md` "Tree origin" and "Results" | Partly: the 13:34 run shows 0 ignored; the palette variant under the interactive grant is not named as passing | `xlsx-cargo.sh test -p semio-s-artifact-stdio-xlsx-base --test editor_laws worksheet_lifecycle_commands_from_the_palette_settle_under_the_interactive_grant` passes, with no `#[ignore]` attribute in the source. |
| G3 | The navigator tree press origin is not mounted natively (the harness does not mount the sheet selection interaction for the tree), so the capture named in the stall is untested. | `receiving-gate-mystery.md` section 4 | No | A `shell_commands` case that mounts the tree selection before the press, and passes. |
| G4 | Protocol op ids missing for stale refusals of strict reserved verbs (copy, cut, paste, import-media, interaction verbs). A stale refusal overlapping a document commit is unattributed. | `📓️progress.md` "Incidents" (open follow-up); `note-shell-command-completion.md`; [T2] `🎫️ticket.json` summary | No | A test where an overlapping strict reserved verb is refused with its operation id attached. |
| G5 | `set-worksheet-pin` still a window action and retained tool (V1 kept: "a window option can only write its config through an action"). | `xlsx-philosophy-audit.md` row 17 and V1; `📓️progress.md` "Design audit" | No | A window-model law asserting that `set-worksheet-pin` is not a window action (extend `window_model_scope_laws`). |
| G6 | Source window still accepts typed raw-XML Apply (V8, gap G2); only Source keeps Apply and Discard. | `xlsx-philosophy-audit.md` G2 and V8 | No | Either a read-only Source window law, or a documented advanced path, with `window_model_scope_laws` updated. |
| G7 | Grid mixes table, formula input line and pin select (V11, Low); navigator mixes picking with lifecycle editing (V12, Low). Neither is marked fixed. | `xlsx-philosophy-audit.md` V11, V12 | No | A law that each window kind has exactly one purpose, or a dispositioned exception. |
| G8 | Ambient tools and the `status` panel slot are declaration-only; the Activity body is still drawn by XLSX, not the framework. | `taxonomy-v2-v6.md` "Remaining risks" | No | The shell lists ambient tools, and the status slot renders through the framework in a rendering law. |
| G9 | The scope law (`scope_violations`) is enforced only for XLSX. About 70 other editors and viewers declare interactions and panels with no owners or slots. | `taxonomy-v2-v6.md` "Remaining risks" | No | `scope_violations` returns empty for every dialect in `semio-s-artifact-stdio` (or each exception is declared). |
| G10 | Generated manifest TypeScript and the JSON schema were hand-edited (`🤖️generated/🪪️manifest/🟦️.ts`, `🧬️schema/🔣️.json`); the generator `repo run @semio-tech/framework-rs:generate` was not run. | `taxonomy-v2-v6.md` "Remaining risks" | No | Rerun the generator; `git`-free diff of the generated files is empty. |
| G11 | Taxonomy TypeScript oracle `🔬️app-scopes/🟦️.ts` was never run under bun (bun not installed); only the Python SQLite harness ran. Builder-level rejection of dangling and duplicate references has no unit test; `semio-plugin-app-builder` lib tests not run. | `taxonomy-v2-v6.md` "Remaining risks" | No | `bun test` on `🔬️app-scopes/🟦️.ts`; `repo cargo ... test -p semio-plugin-app-builder --lib` with the new rejection tests. |
| G12 | Window-model journey: `xlsx-window-model-journey.ts` doc says "never run against a server" (Dec 7), while `status-2026-12-09.md` and `📓️progress.md` record 8 of 8 steps passing in en and de on the 17:24 office build. No run artifacts (`🗑️generated/journey`, `journey.json`) remain in [T2]. Steps 4–7 (pin, rename, move, remove, Source Apply and Discard, openpyxl oracle) were recorded as passing on the same build. | `xlsx-window-model-journey.md` "Status"; `status-2026-12-09.md` | Contradictory by date; the Dec 9 claim has no artifact | `XLSX_ORACLE_PYTHON=/Users/ueli/Documents/semio/.venv/bin/python "$BUN" "<T2>/xlsx-window-model-journey.ts" en de --url=http://localhost:6272/` exits 0 with `journey.json` all passing. |
| G13 | Rules audit: remaining findings listed in `rules-audit.md`, not enumerated in this audit (grep only). | `📓️progress.md` "Rules audit" | Unknown | Each finding in `rules-audit.md` is closed or dispositioned in that file. |

### H. Ticket and goal hygiene

| ID | Open item | Source | Resolved later? | Concrete check |
| --- | --- | --- | --- | --- |
| H1 | [T1] reopened 2026-12-05 for end-to-end delivery; no close record since. Still open. | [T1] `🎫️ticket.json` | No | Ticket closed with a summary after A2 to A7 and B1 to B3 pass. |
| H2 | [T2] `🗑️generated/` (catalog, docx, pdf) remains despite the ticket summary saying it was deleted; [T1] `🗑️generated/` is about 802 MB. | [T2] `🎫️ticket.json`; [T1] directory listing | No | Before `ticket_close`, neither `🗑️generated/` folder remains. |
| H3 | Goal `RUNNING-XLSX` has no closure criteria; the ticket chain above is its only evidence. | [G] | No | Goal closed only on the explicit instruction of the dev, after A1 to A10, B1 to B3 and F1 to F3 pass. |

## Resolved since the last reopen (verify, do not re-open)

These items were closed by a later document. Each still needs the check listed, because the later evidence is narrower than the claim.

- Clipboard blank-cell and single-column TSV loss: fixed Dec 1 (`codex-xlsx-current-verification.md`), eight fixture cases and openpyxl check.
- Imported formula-cache handling and MEDIAN stale cache: fixed Dec 1 (`codex-xlsx-current-verification.md` "Excel Formula Cache").
- Transitional media-in starvation (2 failing tests on Dec 7, `transitional-media-in.md`): later Transitional lib runs show 43 passed (`add-sheet-stall.md`, `intent-route-latency.md`, `worker-admission-starvation.md`). The Base interactive-grant palette law was `#[ignore]`d on Dec 8 10:19 and shows 0 ignored on Dec 8 13:34; confirm it is enabled and passing (G2).
- Press-route latency 873–900 turns: fixed by `advance_intents` repeat (`📓️progress.md` Framework Defects 1). Native press route passes. Live not re-measured.
- Stale XLSX component in every pane (boot rebuilt only `stdio`): fixed, boot rebuilds both by default (`📓️progress.md` Incidents).
- Semio and image hub units over the 9830 MB warden cap: carved; semio 2,061 MB, image 906 MB (`semio-image-carve.md`). The hub `editor_catalog` link is still open (F1).
- Descriptor regeneration for all 11 pairs: confirmed fresh Dec 8 23:12 (`semio-image-carve.md`); rerun needed after any edit (F4).
- Hub editor catalog test crate migration to the current framework API: done Dec 9 (`editor-catalog.md`); the run is open (F1).
- Mixed clipboard, undo, redo and save path: 26-test macOS run passed Dec 13 (`xlsx-status-0755-dec13.md`), but mounted array replacement is still open (A3).

## Test commands and scripts that passed (exact)

### [T1] COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR

Recorded results are from `codex-xlsx-end-to-end.md`, `codex-xlsx-current-verification.md` and `codex-german-full-acceptance.md` (Dec 1 unless stated).

- `zsh [T1]xlsx-acceptance.sh <served-url> [step...]`. Steps: `gate-rs-check gate-rs-test gate-rs-quick gate-rs-sqlite gate-ts-check gate-ts-test contract journey-en journey-de features-en features-de revert-en revert-de history-en history-de clipboard-en clipboard-de mixed-clipboard-en mixed-clipboard-de`. The journey and history steps run `repo scheduler run --class=test --peak-mb=1536 --language=en -- repo tools exec --light bun -- [T1]e2e-<case>.ts <locale> <served-url>`. Recorded passes: journey-en 57/57 with faults `[]` (final English journey), journey-de 57/57, history-de 71/71 with empty unexpected faults. These passed on the Dec 1 Office digest, not the current one (B2).
- `zsh [T1]xlsx-acceptance.sh --verdict` (judges recorded statuses only).
- Served S host: `repo capacity run --memory=1024 --lang=en -- claude-fulls-serve.sh s 6073`, serving `http://127.0.0.1:6073/`.
- `repo capacity run ... bun [T1]e2e-journey.ts` (German full, `codex-german-full-acceptance.md`).
- `e2e-features.ts` en and de: 92 PASS, 0 FAIL each, on the served shell `http://127.0.0.1:6072/` (`claude-e2e-gaps-2026-11-28.md`).
- `e2e-journey.ts` en and de: 55 PASS each on Nov 28 (`claude-e2e-gaps-2026-11-28.md`).
- `repo cargo --store=shared --configuration=prototype -- test --manifest-path '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/🔮️oracles/📦️packages/🦀️rust/Cargo.toml' --test calculation-properties` (`codex-xlsx-current-verification.md`: 10 calculation tests and both interchange tests passed).
- `repo cargo --store=shared --configuration=prototype -- test --manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/📦️packages/🦀️rust/Cargo.toml -p semio-s-artifact-stdio-xlsx --test clipboard_laws` (25 passed in [T2]; 13 clipboard integration tests passed in [T1]).
- `repo run @semio-tech/repo-test-domain:test-parity -- exhaustive --owner '✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx' --case mutate-xlsx-ecma-376` (104 phases passed, Dec 12, `xlsx-readiness-frontier.md`).
- `repo cargo --store=shared --configuration=prototype --parallelism=1 -- test -p semio-s-artifact-stdio-xlsx-base -p semio-s-artifact-stdio-xlsx-strict -p semio-s-artifact-stdio-xlsx-transitional --lib` (Dec 13 receipts, `xlsx-array-mount-and-close-items-dec13.md`).
- `repo cargo --store=shared --configuration=prototype -- test --locked --manifest-path ✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx/Cargo.toml -p semio-s-artifact-stdio-xlsx-base --test mounted_store` (22 mounted cases passed, `xlsx-readiness-frontier.md` Dec 10; exact Dec 10 run not re-checked).
- `python3 -I [T1]replay-native-xlsx-tests.py` and `[T1]verify-browser-workbooks.mjs` (independent openpyxl and lxml replay, Dec 1).
- `[T1]calculation-properties-oracle.py`, `formula_cache_oracle.py`, `verify-calculation-schema.mjs` (formula and calculation oracles, Dec 1 and Dec 10).
- Native clipboard and calculation receipts for Dec 13 (`xlsx-array-mount-and-close-items-dec13.md`, `xlsx-restore-native-close-dec14.md`): modeled tests, not production builds.

### [T2] ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL

Scripts in [T2] (all carry the same `T=` ticket path and write under `.cache/b/tmp/…`). Each `*-cargo.sh` takes `<manifest-dir> <cargo-subcommand> [args...]`.

- `[T2]xlsx-cargo.sh test -p semio-s-artifact-stdio-xlsx-base --lib`: 24 passed (`📓️progress.md` Verification).
- `[T2]xlsx-cargo.sh test -p semio-s-artifact-stdio-xlsx-base --test editor_laws`: 45 passed, 0 ignored (`receiving-gate-mystery.md` Results, Dec 8 13:34). The earlier run recorded 42 passed, 1 ignored (`add-sheet-stall.md`, Dec 8 10:19).
- `[T2]xlsx-cargo.sh test -p semio-s-artifact-stdio-xlsx-base --test editor_laws shell_commands`: 2 passed, 1 ignored (`add-sheet-stall.md` Results).
- `[T2]xlsx-cargo.sh test -p semio-s-artifact-stdio-xlsx-strict --lib`: 29 passed.
- `[T2]xlsx-cargo.sh test -p semio-s-artifact-stdio-xlsx-transitional --lib`: 43 passed (Dec 8, `add-sheet-stall.md`).
- `[T2]xlsx-cargo.sh test -p semio-s-artifact-stdio-xlsx --test edit_rules_laws` (13 passed) and `… --test clipboard_laws` (25 passed).
- `[T2]root-cargo.sh test -p semio-plugin-instance-typed-ops --lib`: 10 passed (`add-sheet-stall.md`).
- `[T2]taxonomy-cargo.sh <manifest-dir> test -p semio-framework-manifest-app-surface --lib app_scopes`: 2 passed; `--lib` whole: 99 passed. `[T2]taxonomy-cargo.sh <manifest-dir> test -p semio-s-artifact-stdio-xlsx --test window_model_scope_laws`: 1 passed (`taxonomy-v2-v6.md`; `<manifest-dir>` not recorded in the doc).
- `python3 -I [T2]app-scopes-oracle-run.py <MAN>` (`MAN` = `🧰️framework/🔨️modules/🛂️manifest`): 15 cases checked, 0 disagree.
- `python3 -I [T2]xlsx-window-model-oracle.py <workbook.xlsx> <expectation.json>`: exit 0 on an openpyxl-built workbook only (`xlsx-window-model-journey.md`).
- `[T2]hub-cargo.sh 🌎️hub/🧩️compositions/🗄️stdio/🧩️component/📦️packages/🦀️rust check -p semio-hub-stdio-component -p semio-hub-stdio-office-component -p semio-hub-stdio-pdf-component`: EXIT 0 (`integration.md`).
- `[T2]hub-cargo.sh <manifest-dir> test -p semio-s-artifact-stdio-contract-editing-details` (39 passed); `details_node_budget` (2 passed); `table_arena_headroom` (3 passed); `details_arena_headroom` (1 passed) in `semio-s-artifact-stdio-contract` (`hub-descriptors-and-catalog.md`).
- `[T2]descriptor-regeneration.sh`, `[T2]carve-descriptor.sh` and `[T2]hub-descriptors.sh [component ...]`: each runs `cargo test -p <component> --lib descriptor_is_fresh` with `SEMIO_DESCRIBE_EMIT_DIR` set, then replaces the committed pair and confirms. Result: `test result: ok. 1 passed` for all 11 components after the carve (`semio-image-carve.md`).
- `[T2]carve-cargo.sh`, `[T2]carve-prepare.ts`, `[T2]carve-peak.sh`: carve generator and peak sampler (`semio-image-carve.md`).
- `[T2]editor-laws-run.sh`: runs the carved editor law crates one at a time, `JOBS=1` (`editor-catalog.md`). XLSX 6 of 6 passing per `status-2026-12-09.md`.
- `zsh [T2]xlsx-pane-boot.sh` (`DRY=1` prints steps; `PORT=6272` default). Used to build and serve the pane on Dec 8 (fourth attempt, 13:09), per `📓️progress.md`.
- `XLSX_ORACLE_PYTHON=/Users/ueli/Documents/semio/.venv/bin/python "$BUN" "[T2]xlsx-window-model-journey.ts" en de --url=http://localhost:6272/`: recorded as passing 8 of 8 on Dec 9 (`status-2026-12-09.md`); no artifact remains in the folder (G12).

## Priority order: top 15 open items

1. A1 Trusted source revision and build admission (zero ready workers, retired g1-m11, disk floor); blocks every production check.
2. A2 and A3 Production typecheck of the combined array replacement, then mounted paste, undo, redo, save and independent reopen on that revision.
3. B1 Current-cut English and German journeys fail ("no active local document", catalog lookup, missing sheet insertion).
4. B2 Rebuild and publish the Office component from current source and verify its served digest.
5. B3 Hub I/O matrix `stdio-office/xlsx` for en and de, plus authenticated Hub acceptance.
6. G1 Navigator "Add worksheet" never completes live; `receiving:adaptive-not-admitted` root cause unknown.
7. G2 Interactive-grant palette law (`worksheet_lifecycle_commands_from_the_palette_settle_under_the_interactive_grant`): was ignored on Dec 8 10:19; confirm it is enabled and passing, since Worker-stage starvation under the interactive grant was the cause.
8. A6 and A7 Store ownership (original loans, durable unchanged decisions) and suspension, reconnect and cancellation at every retained phase.
9. B11 Full `xlsx-acceptance.sh` run (native gates, contract, journeys, history, clipboard) never recorded on a current cut.
10. A9 and A10 Base, Strict and Transitional `mounted_store` runs on the current cut.
11. F1 and F3 Hub `editor_catalog` across all owners (only XLSX 6 of 6 confirmed) and the `full_catalog_preserves_definition_codec_and_ledger_counts` test with the pdf dependency cycle.
12. E1 No performance sign-off: median and p95 edit time, peak memory, cancellation-to-idle latency and scaling.
13. D1 and D2 Shared-text archive reopen stall and the 16,384-cell archive fault.
14. C1 and C2 openpyxl and jszip oracles not replayed; the unreferenced pool and subject-side feature rows not run.
15. B12 Native Windows and Linux cases not run (fleet admission failed for both); B6 and B7 mobile full journey and accessibility or i18n e2e also open.

## Contradictions and stale claims to resolve

- [T2] `xlsx-window-model-journey.md` says the journey was never run; `status-2026-12-09.md` says 8 of 8 passed on the 17:24 build. No artifact remains (G12).
- [T2] `🎫️ticket.json` summary says `🗑️generated` was deleted; the folder still exists (H2).
- [T1] `codex-xlsx-end-to-end.md` and `codex-german-full-acceptance.md` (57/57) state their Office cut predates later Rust work; `public-xlsx-workflow-acceptance-map.md` says not to treat them as current (B2).
- [T1] `xlsx-pane-boot.md` (Dec 7, "no route confirmed") predates the Dec 8 live use of port 6272 (B4).
- [T2] `descriptor-regeneration.md` (9 of 11) is superseded by `semio-image-carve.md` (all 11).
- [T2] `integration.md` (Dec 8 00:16) reports Transitional lib 41 passed, 2 failed; later documents report 43 passed (resolved, see the resolved section).
