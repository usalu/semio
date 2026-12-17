# Window Model Items (B6 B7 B8 B9 G3 to G7 G10 G11 G13)

Status as written during the run. Rust results are appended below once the capacity queue admits the runs.

| Item | Status | Changes | Tests |
|---|---|---|---|
| B6 mobile e2e | Written, run blocked (needs a served pane) | `T1/e2e-journey-mobile.ts` (en and de, 412x915 touch, undo and redo through actions, save, third-party oracle) | `T1/e2e-journey-mobile.test.ts`: 4 pass |
| B7 i18n | Done in code and laws; Rust pending queue | No English fallback in `workbook.rs` fault (machine code with no locale), exhaustive locale match in `worksheet-pin/control.rs`, `parse_xlsx_boolean` without English default; label law in `window-model-laws` | see Rust results |
| B8 external-references | Dispositioned | The framework ledger requires every artifact resource to be `unimplemented` with a policy, so the resource stays policy-only. Law pins policy and that no xlsx source opens sockets | `🧪️tests/🔬️external-references-laws/🟦️.ts`: 3 pass |
| B9 declared-action coverage | Done | `T1/e2e-declared-actions.json` (39 ids: 16 e2e, rest classified with reasons), claim equals what the e2e scripts reference | `T1/e2e-declared-actions.test.ts`: 3 pass |
| G3 tree-selection | Written, Rust pending | `PickedPress` route in `shell-commands` tests: press after an `interactionSelect` pick on the navigator (two new laws) | pending |
| G4 stale strict verbs | Deferred, framework wire | `validate_framework_reserved_commit` raises `interactive-job.stale` and `AppFrame::Error` has no operation id; outside xlsx crate scope | none |
| G5 pin | Done (narrower) | Law: the pin stays a window-owned, palette-hidden option writer of the grid, editors only. Moving it to an app action would change framework action resolution | `window_model_laws` pending |
| G6 Apply | Done | Law: `replaceSnapshotSource` is a non-palette editor command, Source tabbed behind Details | pending |
| G7 purposes | Done | Purpose table with exceptions V11 and V12 | pending |
| G10 generator | Blocked | `repo run @semio-tech/framework-rs:generate` was refused twice with `HostCapacityRefused` (resident service capacity); the generated files are unchanged (sha comparison) | none |
| G11 | bun: done; builder rejection: written, Rust pending | bun app-scopes test 1 pass 16 expects; new `app-scope-rejection.rs` runs the shared fixture through `try_build_definition` | pending |
| G13 rules-audit | Done | xlsx findings already resolved (bilingual `Select a cell range` and array unavailable messages); fixed the `[shell-effect]` eprintln in the shell-commands harness; remaining findings (region markers, other artifacts, framework TRACE output) are outside the xlsx scope | none |
