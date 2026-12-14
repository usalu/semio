# Lane PF2 result (12/12 07:00)

## Done (written; compile confirmation pending)
- wfc 2d + 3d: all reds were stale tests (signature drift), fixed in place, no shims:
  - `windows/🕸️graph/🧪️tests/🔬️unit/🦀️.rs` (2d and 3d): removed unresolved `graph::action` import, imported `commands`, `render(.., Locale::En)`.
  - 2d `windows/👁️preview` (edit) and `👁️viewer/.../👁️preview` tests, 3d `windows/🧊️preview` test: pass `semio_ui_locale::Locale::En` to `render`.
- Before: 2d 6 errors, 3d 6 errors (PFV logs t-0c404d / t-4a38ce).
- flow handed to PF4, not touched.

## Verified-by
- wfc 2d `check --keep-going --workspace --tests` exit 0 (scratchpad/pf2/w2d.log, run started 02:45, edits 02:47-48, finished 03:55): probable, not proven that it read the edits.

## Not done
- Blocked on lane-d starvation until UPL install: wfc 3d check (re-run 06:43, log scratchpad/pf2/r3d2.log) printed no "building in lane" line and spawned no rustc for 16 min (waiting on capacity ledger / generated-source producers); I killed my own run (pid 8068). Earlier 3d runs were killed by the coordinator (exit 130/143) or hit peer reverts.
- Not run: 3d check confirmation, 2d re-check, `test --workspace --lib` for 2d and 3d.
- Retry when UPL is installed: `repo cargo --store=shared --configuration=prototype -- check --keep-going --workspace --tests` in each of the wfc 2d and 3d workspaces, then `test --workspace --lib`.
