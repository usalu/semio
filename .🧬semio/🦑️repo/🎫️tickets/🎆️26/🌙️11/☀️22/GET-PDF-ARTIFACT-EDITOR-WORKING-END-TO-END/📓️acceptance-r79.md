# Acceptance r79 (PDF 1.7 artifact editor)

## Run 1 (gates)
- gates: 5 pass / 5 fail; checks 5/10, verdicts 4/5, 1 verified feature. e2e never ran.

## Fixed
- Harness drift: `acceptance.ts` passed `--lang=en` (unsupported by `repo run`); now `--language=en`, `--parallel=1`.

## Open failures
1. media-in-reload (`pdf17-media-in-tests media_in_then_archive_reload`): archive-load in `AwaitReplacement` never terminates (idle-turn livelock). Root cause not pinned: diagnostic build could not run (see 3). Debug edits were reverted (no product change).
2. registered-edit `mounted_pdf_shell_commands_settle…`: passes 2/2 in isolation; likely load/cascade flake, full-binary rerun pending.
3. Infrastructure: e2e `build-browser-plugin` hit a stale `.cache/b/n/m/storage-events.jsonl` (line 4 `namespace-created`). Every `repo cargo` call waited 30+ min on the single-flight `repo-mcp:install`, which then failed with a peer's compile error in the repo CLI (`dashboard_keymap_editor` unresolved), plus a peer crate `semio-framework-repo-cli-replica-verbs` exceeding its 262144-byte source boundary. Both are peer work in flight, not fixable here.

## UNPROVEN (expected, connected-only)
exportMediaFile and 4 presence features.

## Next
Once `repo-mcp:install` succeeds: rerun media-in test with diagnostics, registered-edit binary, then full acceptance.

## Resume (11:34-12:52)
- Added: stalled archive-load fault now carries `fixture_document_load_diagnostic` (artifact-app-laws `🎟️fixture-dispatch-steps-and-document-loading/🦀️.rs`). KEEP.
- TEMPORARY: `LAW_DOCUMENT_LOAD_MAXIMUM_IDLE_TURNS` is 45_000 in that file for the diagnostic run; REVERT to 1_000_000 after the run.
- Hypothesis (unconfirmed): displaced original store awaits outstanding snapshot read lease (`drive_retained_store`, "displaced document store awaits its outstanding read leases"); the test keeps custody of the original.
- BLOCKER: `repo-mcp:install` single flight. Failures seen: E0603 `bytes_text` private (coordinator fixed), E0433 `semio_framework_schema_validator` unresolved (peer). Still waiting at 12:52 (800+ s).
- Diagnostic run is queued: `native-retry.sh` pid 39248, log `🗑️generated/acc-r79/media-in-reload3.log` (retries every 5 min, max 12).
