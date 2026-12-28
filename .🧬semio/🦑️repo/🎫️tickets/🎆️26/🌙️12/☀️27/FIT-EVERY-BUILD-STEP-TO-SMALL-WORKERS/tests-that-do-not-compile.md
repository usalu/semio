# 🧪️ Rust test programs that do not compile on live, 27 December 2026

Source: the b7 Rust check (13:43 to 14:51) and its log `b7rust-3.log`. Read by hand: live files, git history, the replica journal (`/Users/Shared/semio-store/v1/origins/*/segments`) and the set-aside copies. No compiler, Cargo or test ran. rustc stops a program at its first errors of a phase, so a repaired program can still show later errors.

"Who" is the machine that first published the decisive version. The journal names machines, not sessions; a session is only named where marked as inferred.

| # | Test program | Cause | Since | Newer side | Who | Right repair |
|---|---|---|---|---|---|---|
| 1 | `semio-plugin`, `reserved-producer` | Missing manifest line. The test says `use semio_framework_value_testing_allocator as _`; only the ownership crate names that dependency. | 11 Nov (`83b2345070a` replaced the test's own `#[global_allocator]` by the `use`) | test | before the journal (first import by g1-m04, 20 Dec) | **In `test-manifests-stage`:** one dev-dependency. |
| 2 | `semio-plugin-instance-jobs`, lib test | Never delivered: `include_str!("🧪️tests/displaced-writer.json")` in `📥️staging/🧱️components/🦀️.rs:265`. No machine ever published the file; it is in no commit, stage or set-aside copy. `cancel_displaced_artifact_write` also has no caller in the plugin module. | 27 Dec 08:57 (uncommitted, +36 lines) | code and test (new) | g1-m15, changed again by g1-m16 12:08 | Ask g1-m15 for the unpublished file (and the caller). If it does not exist, the author writes the rows from the rule, not from the output of the code. |
| 3 | `semio-plugin-job`, lib test | Never finished: `tool_contract::admits_projection_capture_route` is defined in no commit and no journal version. Law and corpus `projection-route.json` exist. No production path calls such a function. | 17 Dec (`95907161be5`) | test | none visible (import) | Its author writes the function **and** the admission path that calls it. |
| 4a | `semio-plugin-runtime-ops`, lib test | Test bug: `port` and `schema` move into the tuple at `🫴️encoder-lending/🦀️.rs:26` and are borrowed at line 32. New untracked file, never compiled. | 27 Dec 05:11 | test (new) | g1-server (hub); inferred: the g1-m10 integration, `m10-check-stage` holds it | Compare against `(port.clone(), schema.clone(), payload)`. The assertion stays the same. |
| 4b | `semio-plugin-runtime-ops`, `original-surface-view-read` | **Lost half:** `original_manifest_burst_law` was set aside. It is only in `~/.local/share/semio/lost-all-2026-12-26/g1-m01/files/1798039725903-6d1e94b2a4b3/…/🛂️manifest/🦀️.rs` (23 Dec 16:28, 5 lines). Its callee exists on live in `metadata-tests.rs`. | 23 Dec 17:09 (test published; `142d9e7a858`) | test and set-aside code | g1-m01 | Restore only those 5 lines. Live has `refusal_answer`, which the copy lacks, so do not take the whole file. |
| 5 | `semio-plugin-tests-03`, lib test | Missing source line: the new assertion uses `ARTIFACT_OUTPUT_METADATA_BYTES`, which `use super::*` does not bring. The constant is public in `semio-plugin-decl-media`, already a dependency. | 24 Dec 11:19 (`e44eaeaa8e4`) | test | g1-m15 | `use semio_plugin_decl_media::ARTIFACT_OUTPUT_METADATA_BYTES;` in the test module. |
| 6 | `semio-plugin-tests-08`, lib test | New law reads the `pub(super)` field `opened_member` from another crate (`🏁️replacement-close-cancellation…:312`). No journal version of the two document files has an accessor. | 27 Dec 04:29 (`50d29c53c11`) | test | g1-m16 (b7 changed line 50 only, 14:55) | The author of the law adds a narrow public query on `ActiveArtifactStoreReplacement`, or states the condition with public calls (`member_open_demands` is public). Do not just widen the field. |
| 7 | `semio-plugin-tests-09-2`, lib test | Removed on purpose or lost: `MediaTransfers::retire_segmented_download`, added `95907161be5`, gone in `a4148354808` (which added paged `take_media_export_chunk`). `PluginApp::retire_segmented_download` only answers "not implemented" (`crate-repair-2026-12-25.md`). | 17 Dec 21:11 | code | none visible | The media-export owner decides: rewrite the law for the paged path, or implement retirement in production. Restoring the old method would serve only the test. |
| 8 | `semio-plugin-tests-14`, lib test | Test bug: `*value` on an `f64` (`🔬️app-window-kits:385`), in 159 uncommitted lines that never compiled. | 27 Dec 09:27 | test (new) | g1-m11 | `value == column as f64`. |
| 9 | `semio-plugin-tests-14-2`, lib test | Half published: `admit_document_archive_copy` and its law exist, but the `pub use` list in `🧪️artifact-app-laws/🦀️.rs` (about line 157) does not name it. No machine published that line. | 27 Dec 01:05 to 01:15 (`50d29c53c11`) | test and function | g1-m07 | Add the name to the `pub use` list (ask g1-m07 first for an unpublished version of the file). |
| 10 | `semio-framework-repo-fleet-status-readers`, lib test | Never landed: the test passes a cancellation closure to `read_offload`; the library never had it. The repair sits in `~/.local/share/semio/native-tests-stage` (25 Dec), which did not reach live. | 21 Dec 15:00 (`f7277870b18`) | test | g1-m03 (test); native repair session (stage) | Land the `🚀️offload/🦀️.rs` part of that stage; its diff to live is only the cancellation. Its test is in a banned group, so no run for now. |

## Stage

`~/.local/share/semio/test-manifests-stage`: one line in `🔌️plugin/📦️packages/🦀️rust/Cargo.toml` (case 1). No other case is a manifest case.

Lock: the root `Cargo.lock` needs `"semio-framework-value-testing-allocator",` in the dependencies of package `semio-plugin`. Not written. Command: `repo stage lock ~/.local/share/semio/test-manifests-stage`. Not run.

## Outside this list

The same check could not examine two programs: `semio-renderer-wgpu-contracts` (libraries `semio-ui-retained-tree-tree` and `semio-ui-prepared-staging` fail) and `semio-framework-repo-cli` (build script of `semio-framework-repo-mcp`: `cache disk` neither exposed nor excluded). Those are not test-only and were not examined here.

## Found later

| # | Test program | Cause | Right repair |
|---|---|---|---|
| 11 | `semio-framework-repo-runtime-adoption`, lib test | `🏃️script-runtime/📥️adoption/🎒️fleet-archive/🧪️tests/🦀️.rs` lines 55 and 80 use `Installation` without importing it (compiler output of the check of foreign-root-stage, 27 December 16:23). History not examined. | `use crate::Installation;`, as the compiler suggests. |
