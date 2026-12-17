# 🧭 XLSX Open Items Triage (2026-12-15)

Read-only triage of `open-items-audit.md` (items A1 to H3) against the reports written since 2026-12-14: `📓️progress.md`, `rust-tests.md`, `ts-tests.md`, `live-journey.md`. Also checked the xlsx plugin dir for CLAUDE.md rule violations (docstring emoji, comments inside definitions, en and de translations). No repo file was edited, no build or test was run, no git command and no MCP call was made. Only this file was written.

Categories:

- **(a)** closed by work recorded in the reports, with evidence.
- **(b)** open and doable without the hub or wasm build (xlsx Rust or TS, native cargo, docs, fixtures, i18n, oracle).
- **(c)** open and blocked on the hub or wasm build, which waits on a `repo` CLI reinstall and capacity admission.
- **(d)** out of scope for this ticket, not reproducible, or reserved to a human.

## Blockers as of 2026-12-15

- **`repo` CLI:** `📓️progress.md` "Fundamental fixes" records the root cause (`🛬️materialise` imported a missing `unlinkOwnedLeafV1`), the fix in source, and a passing `repo typecheck`. What is not recorded is whether the installed `repo` binary was reinstalled from that source. Treat "reinstall" as unverified, not as done.
- **Capacity admission for hub builds:** `rust-tests.md` "Hub editor catalog" (run 20261215T131948596Z-90133-smejsf) ends `NOT RUN (capacity)`. `semio_s_artifact_stdio_pdf` needs about 5876 MiB, and its parent grant is 3094 MiB. The starvation fix did not lift that cap. Raw cargo bypasses (`CARGO_BUILD_RUSTC=rustc`) were killed by the warden and are obsolete (`rust-tests.md`).
- **Disk and memory:** free disk fell to 10 GiB at the end of the live journey. The host guard (`resource-guard.sh`) requires 30 GiB for heavy admission. Keep at most 2 heavy jobs at once (build-host memory note).
- **Stale live cut:** the Rust changes of 2026-12-15 (equality crate, `RecordReply`, the boxed indexed fields in `xlsx-base-model`) postdate the office build that `live-journey.md` published on 2026-12-14. Any live check needs a fresh office build first.

## Triage table

| ID | Decision | Reason (evidence) |
| --- | --- | --- |
| A1 | (c) | No ready worker and no trusted source revision (fleet). Disk and fleet admission are the blocker. |
| A2 | (b) | Combined patch not yet compiled as one unit. Native cargo on the xlsx base and store crates, no hub needed. See brief B-1. |
| A3 | (c) | Mounted paste, undo, redo and reopen on a trusted revision need the served pane. |
| A4 | (b) | Mounted test for the Store dispatcher loan. Native `mounted_store`. See brief B-2. |
| A5 | (b) | Minimum-grant worksheet close test and read-only item-demand projection. Native. See brief B-2. |
| A6 | (b) | Failed and cancelled edit cases per retained phase. Native `mounted_store`. See brief B-2. |
| A7 | (b) | Suspend, reconnect and cancel cases. The cancellation part passes (`rust-tests.md` defect 8 and the mounted suite). The reconnect case is native. See brief B-2. |
| A8 | (b) | The Dec 14 quotes landed (`xlsx-restore-native-close-dec14.md`). The three named factory selector tests are not in any report, so they are open. Native. See brief B-1. |
| A9 | (a) | `rust-tests.md` (Dec 15 15:10): `xlsx-base :: mounted_store` 35 passed, 0 failed, on the current cut. Caveat: run through `rust-cargo.sh` (native nightly), not `repo cargo`. Record a `repo cargo` receipt when one is available. |
| A10 | (b) | `rust-tests.md` shows `mounted_profile_history` 3/0 for Strict and Transitional. The literal `--test mounted_store` run for both crates is not recorded. Native. See brief B-1. |
| A11 | (b) | Compile budget 2,599 MB against 2,048 MB. A carving or budget change needs the `repo` limits report. No hub needed. See brief B-6. |
| A12 | (b) | The ticket folder itself has 0 paths over 256 bytes (checked). `live-journey.md` still has 15 target files over 256 bytes under `.cache/b/tmp/xlsx-align/target`. See brief B-6. |
| B1 | (c) | The e2e journey logs were from an earlier cut and cannot be checked without `xlsx-acceptance.sh` against a served URL. `live-journey.md` covers the window-model journey, not `e2e-journey.ts`. |
| B2 | (c) | Office component must be rebuilt after the Dec 15 Rust changes. Needs wasm build. |
| B3 | (c) | Hub I/O matrix needs the served hub. |
| B4 | (c) | Pane boot needs a wasm build and the 6272 server. `live-journey.md` stopped the server. |
| B5 | (c) | Live German reopen needs the served pane. The WGPU locator check is source-level, see brief B-5 for the static part. |
| B6 | (b) | Author the mobile-viewport variant of `e2e-journey.ts` (en and de, save, reopen, undo, history). Authoring is TS work. Running it is (c). See brief B-4. |
| B7 | (b) | The sheet-tree `ui::Label::default()` is gone. `xlsx_editor_labels(locale)` now serves per-locale labels, so that part is closed. Still open: grid axis, definition name and mode, and window labels need en and de assertions. Two English fallbacks remain (see code check). See brief B-3. |
| B8 | (a) and (b) | (a) `moveSnapshotValue` and `renameSnapshotKey` have no occurrence anywhere in the xlsx dir (grep, Dec 15), so the declarations are gone. (b) `external-references` is still `unimplemented` in `📜️artifact-definition.json`. See brief B-4. |
| B9 | (b) | Static check that every declared action id has an e2e case. Pure TS. See brief B-4. |
| B10 | (c) | Flicker probe needs the served shell. Reported fixed (`claude-status-2026-11-29.md`), not reproduced since. |
| B11 | (b) | Native gates `gate-rs-check`, `gate-rs-test`, `gate-ts-check`, `gate-ts-test` are covered by `rust-tests.md` and `ts-tests.md` on Dec 15. Run `xlsx-acceptance.sh` for those steps with a receipt. The served steps stay (c). |
| B12 | (c) | Windows and Linux checkouts need fleet admission. |
| C1 | (b) | `live-journey.md` and `ts-tests.md` show the openpyxl 3.1.5 `.venv` verify run green. Still open: the `generate-unreferenced` case and the jszip package resolution. See brief B-7. |
| C2 | (b) | Subject feature rows: `repo test` printed nothing. Investigate the `repo test` path on the feature file. See brief B-7. |
| C3 | (b) | General-expression incremental evaluation. Native Rust. See brief B-8. |
| C4 | (c) | Formula cache after a save and reopen needs the served publication. |
| C5 | (b) | Native worksheet index (`xlsx-base-viewport-index`) and its invalidation test. The e2e viewport run is (c). See brief B-8. |
| D1 | (b) | Nine-case shared-text archive workload. Native. Partly covered: `mounted_paste_replaces_shared_text_at_clipboard_capacity` passes (`rust-tests.md` defect 6). See brief B-2. |
| D2 | (b) | 16,384-cell save and reopen case. Load and close already pass (`rust-tests.md` defect 6). The save and reopen path is native. See brief B-2. |
| E1 | (b) | Performance sign-off. Native mounted benchmark, run under `resource-guard.sh` at most 2 heavy jobs at once. See brief B-9. |
| E2 | (b) | Before and after benchmark on one fixture. See brief B-9. |
| E3 | (b) | Depends on E1. Same workloads through the Store path. See brief B-9. |
| F1 | (c) | Hub `editor_catalog` needs the hub build. Blocked on capacity (see Blockers). |
| F2 | (c) | Hub `shipped_fleet` test. The import migration itself is a small code edit, but the run needs the hub. |
| F3 | (c) | Hub catalog counts test. The pdf dependency cycle fix (`semio-s-artifact-stdio-pdf-tests-2`) is a manifest edit outside xlsx and can be done as (b). The run is (c). |
| F4 | (c) | Descriptor freshness needs the component build. Dec 15 Rust changes may have made the 11 pairs stale again. |
| F5 | (b) | IDML test crates do not compile and one lib test fails. Pure Rust, outside the xlsx dir. Native. |
| F6 | (b) | DOCX decode test is blocked by `semio-os-store-one-item` compile errors. Pure Rust, outside the xlsx dir. |
| F7 | (b) | TypeScript shell typecheck runs out of heap. Split the project or set the heap within the guard. Pure TS tooling, outside the xlsx dir. |
| F8 | (b) for the xlsx commands, (c) for the hub commands | Re-run the native cargo subcommands through `repo cargo` with a receipt. |
| G1 | (a) | Live journey step 5 (navigator add, rename, move, remove) passes in en and de with no `receiving` stall fault (`live-journey.md` defect 4, Dec 14 04:30). Root cause still unknown; not needed for the symptom to be closed. |
| G2 | (a) | `worksheet_lifecycle_commands_from_the_palette_settle_under_the_interactive_grant` exists in `🏅️…/🧱️base/✏️editor/🧪️tests/🔬️shell-commands/🦀️.rs` (line 311), and a grep of the xlsx dir finds zero `#[ignore]` attributes. `rust-tests.md` records `editor_laws` 59 passed, 0 failed on Dec 15. |
| G3 | (b) | Add a `shell_commands` case that mounts the tree selection before the press. Native. See brief B-5. |
| G4 | (b) | Attach operation ids to stale refusals of strict reserved verbs. Native. See brief B-5. |
| G5 | (b) | Add a window-model law that `set-worksheet-pin` is not a window action. Edit `🧪️tests/🔬️window-model-scope-laws` and the pin declaration in `📌️worksheet-pin/`. See brief B-5. |
| G6 | (b) | Design decision needed; this audit recommends keeping Apply as a documented advanced path, because live journey step 6 now relies on it. Then update `window_model_scope_laws`. See brief B-5. |
| G7 | (b) | One-purpose law per window kind. Native. See brief B-5. |
| G8 | (d) | Ambient tools and the status slot are framework-wide shell features, not xlsx. Raise as a framework ticket. |
| G9 | (d) | `scope_violations` for about 70 other editors is framework-wide. Raise as a separate ticket. |
| G10 | (b) | Run `repo run @semio-tech/framework-rs:generate` and confirm no diff. Framework-wide, outside the xlsx dir. Needs the `repo` CLI. |
| G11 | (b) | `bun test` on `🔬️app-scopes/🟦️.ts` and the `semio-plugin-app-builder` lib tests. Bun is installed (`ts-tests.md`). Outside the xlsx dir. |
| G12 | (a) | `🗑️generated/journey/journey.json` (in this ticket) has 16 of 16 steps `pass`, 8 en and 8 de, from the Dec 14 fresh-build run in `live-journey.md`. The file lives under `🗑️generated` and must be copied into the report before the folder is deleted at close. |
| G13 | (b) | Read `rules-audit.md` (61 KB, in the ALIGN ticket `🌙️12/☀️06`) and enumerate every open finding. Read-only work. |
| H1 | (c) | Ticket close depends on A2 to A7 and B1 to B3. |
| H2 | (b) | Delete `🗑️generated/` in this ticket and in the ALIGN ticket only after the evidence is copied out (`journey.json`, `live-journey.md`). The COMPLETE ticket's `🗑️generated/` (about 802 MB) is cleaned at its close. Deletion is destructive; confirm first. |
| H3 | (d) | Goal closure is reserved to the dev (CLAUDE.md: MUST NOT open, close or reopen goals without explicit instruction). |

## Briefs for (b) items

Use the shared worktree rules: no `git` command that changes the tree (`git apply` included), and no git worktrees. Stage patches in an isolated copy.

- **B-1 Native Rust on the array-close candidate (A2, A8, A10).** Apply `…/🌙️11/☀️20/COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR/🗑️generated/array-close-items-final/restore-close/combined.patch` to an isolated copy, not the live tree. Run `repo cargo --store=shared --configuration=prototype -- test --locked --manifest-path …/📕️xlsx/Cargo.toml -p semio-s-artifact-stdio-xlsx-base --test mounted_store`, and the same for `-p …-strict` and `-p …-transitional` with `--test mounted_store`. The three factory selector tests from the Dec 14 receipts (`xlsx-array-mount-and-close-items-dec13.md`, named in `open-items-audit.md` A8) are not in any report read here: locate them, and if absent, write them under `✏️editor/🧪️tests/`.
- **B-2 Mounted Store cases (A4, A5, A6, A7, D1, D2).** Add cases under `📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🧪️tests/🔌️mounted-store/` next to the existing `cancellation.rs` and `worksheet-pin.rs`. Cover: the Store loan reaching Edit and Replay (A4), a minimum-grant worksheet close (A5), failed and cancelled edits per phase (A6), suspend and reconnect at each reply boundary (A7), and a 16,384-cell save and reopen (D2) and a nine-case shared-text workload (D1). Each case runs with native `repo cargo`.
- **B-3 i18n and accessibility (B7).** Replace the English fallback in `📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs` lines 536 and 547 (`if locale == Some(Locale::De) {…} else {…}`) with a locale parameter that is required, so no default language is used. Add en and de assertions for grid axis, definition name and mode, and window labels in `✏️editor/🧪️tests/🔬️unit/🦀️.rs`.
- **B-4 Declared actions and e2e coverage (B6, B8, B9).** Implement or remove `external-references` in `📕️xlsx/📜️artifact-definition.json`. Write a static check that every action id in that file has an e2e case in the mobile-variant and `e2e-features.ts` files under `…/🎫️…/🌙️11/☀️20/COMPLETE-…/`, and fail on an empty-set mismatch. Author the mobile-viewport variant of `e2e-journey.ts` for en and de (save, reopen, undo, history). Run it later only with the served shell (c).
- **B-5 Window model (G3, G4, G5, G6, G7).** Add the tree-selection `shell_commands` case in `✏️editor/🧪️tests/🔬️shell-commands/🦀️.rs`. Attach operation ids to refusals in the same file. Add a law to `📕️xlsx/🧪️tests/🔬️window-model-scope-laws` that `set-worksheet-pin` is not a window action. Decide G6 (recommended: keep Apply as a documented advanced path) and encode it in `window_model_scope_laws`. Also the static half of B5: check the WGPU catalog locator in source.
- **B-6 Limits and paths (A11, A12).** Get the XLSX aggregate compile budget from the `repo` limits report, then split one of the three crates within 20% of its line limit, or update the carving entry. Remove or shorten the 15 target files over 256 bytes under `.cache/b/tmp/xlsx-align/target` (`live-journey.md`).
- **B-7 Oracles (C1, C2).** Run `repo tools exec uv -- run --frozen --no-dev --group test --python <3.14> python 📕️xlsx/🔮️oracles/🔭️third-party-generators/🐍️.py verify` including `generate-unreferenced`. Fix the jszip package resolution used by `🔁️calculation.ts` (the package is not found from the ticket folder); resolve it from the repo's dependency tree. For C2, find why `repo test` printed nothing on the subject feature file.
- **B-8 Calculation and viewport (C3, C5).** Add incremental evaluation for general expressions in `📕️xlsx/🏅️…/🧱️base/🧬️schema/🧮️calculation/` and cover it in `🔮️oracles/📦️packages/🦀️rust` `--test calculation-properties`. Add a native index-invalidation test for `xlsx-base-viewport-index`.
- **B-9 Benchmarks (E1, E2, E3).** Add a mounted benchmark on one revision that records median and p95 edit time, peak memory, cancel-to-idle latency and scaling at 1k and 16k cells, through the Store path. Run it under `resource-guard.sh` with at most 2 heavy jobs at once. Write receipts under `🗑️generated/`.

Outside the xlsx dir, but doable without the hub: F3 (pdf cycle removal), F5 (IDML), F6 (DOCX store compile errors), F7 (TS heap), G10 (generator), G11 (bun tests), G13 (rules audit read-through).

## Code check (xlsx plugin dir, CLAUDE.md rules)

Scope: `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx`. 622 Rust files and 69 TypeScript files were scanned (excluding `target`, `node_modules`, `.cache`).

- **Translations (en and de): pass for JSON and TS.** All 156 `label`, 80 `description` objects under `x-semio-ui` in JSON schemas have both `en` and `de` (0 missing, 0 parse errors). No bare-string label was found. TS has no label literals. Rust labels come from the catalog (`xlsx_editor_labels(locale)`), and the edit-rules constants are paired (`ARRAY_RANGE_REQUIRED_EN` and `_DE`, `ARRAY_COPY_RANGE_REQUIRED_EN` with its `_DE` pair). Violations:
  - `📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs:536` and `:547`: English is the fallback when the locale is absent (`else { … en }`), which breaks "no default language".
- **Docstrings start with an emoji: 1 violation.** 5180 Rust doc blocks checked, 5179 pass. All 90 TypeScript `/** */` blocks pass.
  - `📕️xlsx/🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🧭️canonical-edit/🦀️.rs:468` ("The caller retires the creation …" has no leading emoji).
- **No comments inside definitions: 39 violations** (indented `//` lines, all in Rust, none in TS; the `/*` hits are string literals). Breakdown: 15 `// 🚫️async:` annotation comments, 12 `//#region` and `//#endregion` markers inside impl or module bodies, and 12 others. The full list follows.


### Violation list: comments inside definitions (path: lines)

- `🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/🚪️io/🦀️.rs`: 49, 78, 80, 107, 116, 120, 140, 198, 221, 249
- `🏅️standards/🔖️ecma-376/🪆️subsets/🌉️transitional/🧬️schema/🧪️tests/🔬️derived-analysis-unit/🦀️.rs`: 8, 16
- `🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/🚪️io/🦀️.rs`: 49, 78, 80, 110, 121, 125, 146, 209, 232, 262
- `🏅️standards/🔖️ecma-376/🪆️subsets/🔒️strict/🧬️schema/🧪️tests/🔬️derived-analysis-unit/🦀️.rs`: 8, 16
- `🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🚪️io/🦀️.rs`: 72, 92, 133, 135, 158, 167, 173, 175, 221
- `🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🦀️.rs`: 70, 81
- `🦀️.rs`: 206, 211, 216, 222

### Violation list: docstring without a leading emoji

- `🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/🧬️schema/🧬️mutations/🧭️canonical-edit/🦀️.rs`: line 468

### Violation list: English default when the locale is absent

- `🏅️standards/🔖️ecma-376/🪆️subsets/🧱️base/✏️editor/🦀️.rs`: lines 536, 547 (paths relative to the xlsx dir)

