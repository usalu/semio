# Rebase of `integration-8` onto the live tree (2026-12-23, checked 03:33)

Result: `O` = `/private/tmp/claude-501/s/120007659144/scratchpad/i8-live` (`tree/`, `base/`, `stage.json`, `apply.py`). `Z/integration-8` is unchanged.
Not done: no Cargo, nothing compiled, no `repo land`, no type check, nothing applied to the live tree.

616 files to write (351 new, 265 changed), 1 delete, 7.6 MB, longest relative path 162 (190 absolute).

## Apply

```
.venv/bin/python -I <O>/apply.py --check      # 0 drifted at 03:33
.venv/bin/python -I <O>/apply.py --apply      # new files, then changed (sources, manifests, locks) in sets of 250, then the delete
.venv/bin/python -I <O>/apply.py --rollback   # originals are in <O>/rollback/
```

`--check` and `--apply` write nothing when any base differs. Live moves quickly: two files drifted between the first merge and the
final check. On drift, `.venv/bin/python -I <O>/../refresh.py` repeats the three-way merge, moves the recorded base and reports
conflicts (the script is in a session scratchpad, so it can disappear).

`apply.py` tested on a copy of the affected paths only: check, apply (result equals `tree/`), second apply refused, rollback
(files and directories as before), drift refused with nothing written, interrupted apply rolled back, a later foreign change kept
and reported by rollback. A process kill between two writes was not tried (an exception exit was).

## Merged files (15, all `git merge-file` against `base/`, line endings as live)

Clean: `📚️I18n/🟦️.tsx`, `🧾️action-arg-definition/🦀️.rs`, `🧱️app-surface/🦀️.rs`, `🌉️mcp/🔀️dispatch/🦀️.rs`,
`🧳️wasm-program-exchange/🦀️.rs` (merged as LF, live's form), `📐️layout-hotkeys/🔸️apply-named-layout/🟦️.ts`,
`📤️document-transfer-tabs/🔸️document-transfer-ref/🟦️.tsx`, `🎬️shell-actions/🎯️dispatch-action/🦀️.rs`,
`🎨️theme-file-import-and-accessibility/🦀️.rs`, `🔌️plugin/🦀️.rs`, `🚰️frame-pumps/🪞️agent-shell-state/🦀️.rs` (drifted during the work).

Resolved by hand:

| file | resolution |
|---|---|
| `📦️packages/🦀️rust/🦀️.rs` (both re-export blocks) | live's lines plus the stage's `action_arg_declarations`, `recordable_args`, `ViewHostClock` |
| `⌨️window-scope/🟦️.ts` | stage's `YIELDING_SHELL_CONTROLS` record plus live's `"ui.nav.up": "bound"` |
| `🧫️fixtures/⌨️window-scope/🔣️.json` | stage's object plus `"ui.nav.up": "bound"` |
| `🧭️input-funnel/🟦️.ts` | live's media paste; stage's `route.kind === "markup"` block dropped; stage's `recordableActionArgs` import and use kept |

Also changed: the XLSX `Cargo.lock` in the stage gains `semio-framework-pixels-adjust` and `-tiles` (live's pixels split), computed by
`split-base-tools/locks.py`, not by Cargo.

## Consistency

- TypeScript import/export walk over 32902 files: live and live plus stage give the same 425 findings, so the stage adds no missing
  name or module.
- Rust: of the `pub` names that left their file, three are gone from the stage (`cut_active`, `format_custom_calendar`,
  `inverse_transfer`) with no live user, plus `mod clipboard` (the name is too common for a word search; covered only by `hunt.py`).
  No live struct literal misses the new fields (`ViewModel.host_clock`, `ArtifactView.ui_locale`, `TablePicks.edit`); the one match on
  `ArgPresentation` handles `Password`; the one changed public arity has no live caller outside the stage.
- `hunt.py`, `verify.py`, `dups.py`, `compile-rules-check.py`: identical output for `Z/integration-8` and the rebased stage.

## Tests

In a clone of the live tree with the stage on top (scratchpad, removed afterwards).

- bun, the 10 test files the stage adds or changes: 136 pass, 0 fail (11, 12, 59, 14, 8, 9, 10, 3, 7, 3). The `ui.nav.up` shortcut
  failure noted in `browser-7.md` is gone.
- Vitest (renderer config, level `long`, filtered to the interpreter, window-scope, keybinding, history-key, canvas-footer,
  document-transfer, settings, shell-model and mode-windows suites): 7 files, 339 tests pass.
- The Vitest run needed throwaway stubs in the clone for modules that live imports but does not have yet (list below). Without them
  six of seven files fail to load. Not run again on live without the stage; with all passing there is nothing to compare.
- Not run: other suites that only import changed sources.

## Open doubts

1. **Live does not load as it is** (03:33, another worker's change in flight): absent are `🖼️media-clipboard/🧭️route`,
   `📡️wire/🫧️blob`, `📡️replication/🧪️tests/🧪️history-load`, `🔲️pixels/🖊️pressure`, `🏪️store/👷️worker/🫧️blob-transfer/🙋️want`
   and more under `blob-transfer`. The merged input funnel imports the first. Land only after live is complete, and check again.
2. The dropped `markup` branch: live's `planDroppedFilesV1` yields a `paste` step for shared markup. No paste law was run for it, and
   the route module it depends on is absent.
3. Nothing is compiled. A clean merge and name checks do not cover Rust types, borrows or trait bounds.
4. `locks.py` fails for `✏️s/Cargo.lock` and `🌎️hub/Cargo.lock` (live names `🎹️pixel-keys/📦️packages/🦀️rust/Cargo.toml`, which is
   absent); only the XLSX lock is in the stage.
5. `repo land` and its gates were not run; `apply.py` bypasses them and takes no landing lock or claim.
6. During the work one command redirected a report to `/Users/ueli/Documents/scratchpad` by mistake; the file was moved back to the
   scratchpad.
