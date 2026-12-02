# editor_app unknown-key and editor_actions transfer law (2026-11-29)

## Root cause: the tests are stale, the product moved
- 2026-11-29 the sourcing manifest (`📋️manifest/🦀️.rs`) migrated every app verb (`setFilterQuery/Module/Typology/MinAvailability`, `sortTable`, `curationAdd`, ... ) from `ActionDefinition` (`.action_with`) to `CommandDefinition` (`.command`, `hidden_view_command`). Only `setGridInstanceDisplay` stayed an action.
- The shell resolves a surface dispatch id with `semio_framework::resolve_declared_command_address`: an id that is a declared app/mode command becomes a `CommandAddress` and goes through the command endpoint (`handle_command`); only action ids go through `handle_action`. That is why the browser works.
- The native harness `dispatch_wire_unsettled` (`✏️editor/🧪️tests/🧰️harness/🎬️dispatch/🦀️.rs`) always called `dispatch_fixture_action` (`handle_action` -> `registry.get(action)` which only holds actions), so every wire dispatch of a command id was refused `interactive-job.unknown-key` ("UI dispatch rejected unknown action key ...", `🚦️actions/🦀️.rs:210`). The product registration (`SourcingCurationApp`, `app_commands!`) is correct and shared by hub and native test app; nothing to fix there.
- `editor_actions` failure ("saveArtifactFile is declared as a command"): Save File / Open File are mounted by the plugin builder at registration (`mount_natural_file_commands`, `builder/🦀️.rs:524`, `native_editor`), not by `create_sourcing_curation_app()`. The test read the bare manifest.

## Fix (tests only, no product change)
- `✏️editor/🧪️tests/🧰️harness/🎬️dispatch/🦀️.rs`: `dispatch_wire_unsettled` now resolves the verb with `resolve_declared_command_address("sourcing", &create_sourcing_curation_app(), None, action)` and dispatches through `dispatch_fixture_command` for a declared command, `dispatch_fixture_action` otherwise (same pattern as the puzzle 3d test driver `dispatch_declared`). Same arguments, assertions untouched.
- `✏️editor/🧪️tests/🌉️actions/🦀️.rs` (`the_document_and_file_transfers_are_footer_transfer_commands_and_no_window_actions`): the definition is now built as the product registers it, i.e. `create_sourcing_curation_app()` plus `mount_natural_file_commands` with the editor's own `natural_file_codec()` (the JSON codec). All assertions unchanged.

## Runs
Env: shared wave env plus `CARGO_BUILD_RUSTC=rustc` (the repo `.cargo/config.toml` rustc launcher `📜️script.ts` is not executable natively; see `editor-app-run.sh`), `-j 1`, one target per run, under `repo capacity run`.
- `editor_app`: 23 passed, 0 failed (`🗑️generated/editor-app-run3.log`).
- `editor_actions`: NOT yet verified. Runs 2-6 failed before reaching the test: run 2 a peer's half-edited `semio-s-artifact-stdio-semio-brep-viewer`; runs 3, 4 and 6 had rustc SIGTERMed by the host capacity warden mid-compile (4608/5608/6144 MB grants); run 5 asked 8192 MB, which the host can never give (gate refused). Run 7 (5632 MB) is queued: `🗑️generated/editor-actions-run7.log` (ends with `exit 0` and `test result: ok. 30 passed` when green). The edit's `mount_natural_file_commands` path was corrected after run 1 (E0433) but the final form has not yet been compiled to the end (runs were killed mid-compile), so it is unverified.

## Wasm
No rebuild needed for the unknown-key fix (test harness only; the browser already resolves commands). The transfer-law fix is also test-only. The separate finding "staged wasm still exposes Save/Open as window actions" is resolved by the coordinator's combined rebuild, not by this change.

## Open items
- Re-run `sh editor-app-run.sh editor_actions <log>` under `repo capacity run --memory=5632 --cpu=2 --` once the host is calm and confirm 30/30; delete the `🗑️generated` logs afterwards.
- `editor-app-run.sh` (ticket folder) is the plain-cargo runner for one editor-tests target.
