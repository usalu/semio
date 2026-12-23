# Task after the XLSX stage has landed: port the older XLSX paths (2026-12-23)

Decided by the coordinating session: nothing of the 333 files is deleted; `Z/retired-paths` is closed, not to be landed. **Until this task is finished keep: `retained-paths-remount.patch` and the folder `🗑️generated` of ticket 26/11/20 COMPLETE-THE-WELL-KNOWN-XLSX-ARTIFACT-AND-EDITOR.**

## 1. Array formulas with progress and cancel (first)
The registration `work: …array_command_job::xlsx_native_edit_work::<Editor>` is **missing** in live, `stage-full`, `integration-7`, `integration-8`, `Z/speed` and `Z/xlsx-multi-user`: they only have the job type and `work_items`. The multi-user change therefore does not remove it; the restored work of `stage-full` does not contain it. Searched by name, not run.

Archives (paths below the `🗑️generated` folder), both with the same lines:

| File in `xlsx-coordinator-dec12-0349.tar.gz` and `xlsx-coordinator-second-wave.tar.gz` | Line | What |
|---|---|---|
| base `✏️editor/array-command-job.rs` | 252 | `pub fn xlsx_native_edit_work<E>(tool_id) -> Box<dyn ArtifactCommandWork<EditorApp<E>>>` (this file is longer than today's 137 lines) |
| base `✏️editor/🦀️.rs` | 755 | registration, `XlsxEditor` |
| strict `✏️editor/🦀️.rs` | 334 | registration |
| transitional `✏️editor/🦀️.rs` | 332 | registration |

Older single copies: `worksheet-scalar-write/editor-root.rs:753`, `worksheet-value-equality/editor-root.rs:757`. Notes of that time: `xlsx-readiness-frontier.md` (December 10 follow-up), `lost-work-audit.md` item 6. Also lost: publishing formula and cache together.
Before porting compare today's array files with these archives, also the 29 that nothing mounts (`range-cache` and siblings).

## 2. Then
Redesign per group: `retained-paths-out-of-proportion.md`. State and evidence: `retained-paths-status.md`. Order: array path, single-cell insert, replace and remove, numeric batch writer, viewport index.
