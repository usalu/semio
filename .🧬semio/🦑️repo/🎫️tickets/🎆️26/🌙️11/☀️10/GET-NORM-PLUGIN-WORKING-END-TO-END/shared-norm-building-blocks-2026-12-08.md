# Shared Norm Building Blocks (2026-12-08)

## Status
- Norm root (`semio-s-plugin-norm-app-surface`, `check --tests`): PASSES (exit 0), including `blocks` and `handcrafted-windows`.
- 15 norms: first sweep compiled and found only these defects, now fixed (not yet re-verified by a build): duplicate mount of the standard-windows tests inside each `🧰️standard/🦀️.rs` (E0432 `crate::unit_tests`; removed, integration targets mount them), en1997 edit mode still mounting the removed checks/outliner/properties windows (now mounts `standard`), unused `LocalizedLabel` import in en1990 handcrafted (removed), leftover old `✅️checks`/`🌲️outliner`/`🧾️properties` window folders and din18599 tests for them (deleted). en1990 E0716 came from the live-acceptance macro and was fixed by the coordinator.
- Re-sweep blocked: installed `repo` generation fails every run with exit 2 ("Script provider designation required in SEMIO_SCRIPT_PROVIDERS", actor-typegen). Rerun `ONLY="<15 norms>" check.sh` once `repo` is reinstalled.

## What moved where
- `📇️registry/🧬️contract/🖥️app-surface/🖐️handcrafted-workspace`: new `blocks` (body_key, viewer_drops, tabs, mobile, one, stacked, joined, window_kinds, SignatureWindow, window_definitions, docked, token, paths, group_row, add_row), `WorkspaceMode::new/about`, `Workspace::window_id/register`; tests appended.
- `🖐️handcrafted-windows` (new, mounted in the facade): `StandardWindows` (checks, outliner, properties; editor + viewer checks; optional reorderable rules) with tests.
- Each norm keeps `standard()` + `ChecksWindowConfigOwner` macro literal, composition and signature windows.
- EN 1992/1993/1994 workspaces moved to norm-root `🖐️handcrafted/`; EN 1995/1996/1999 `🎬️scene/🖐️handcrafted` moved to `🖐️handcrafted/📐️drawings`; `#[path]` mounts and Cargo deps rewired.

## Notes
- Viewer handcrafted test lines adapted from removed `handcrafted::body_key` to `blocks::body_key(VARIANT, viewer, role)` (din4108, din16798, din18599, en1995-1999); nothing else touched there.
- DIN 4108/16798/18599 keep the `editor` flag; shared API uses `viewer`.
- EN 1992-94 viewer trees now derive from the editor tree; fixtures adapted (window order).
- Editor checks/outliner windows are selectable for all norms.
- EN 1995/96/99 signature windows now carry interaction refs.
- Pre-existing: DIN 4108 test asserting `ids.len() == 4` left untouched.
- Stale duplicates remain (not mine, unmounted): `🎭️modes/✏️edit/` trees of the norms whose windows live at editor-root `🪟️windows`.
