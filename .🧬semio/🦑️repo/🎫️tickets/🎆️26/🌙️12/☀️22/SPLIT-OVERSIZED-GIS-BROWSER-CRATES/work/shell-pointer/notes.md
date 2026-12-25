# shell-pointer split: new crate `semio-renderer-wgpu-shell-activation` (not compiled)

Folder `…/🎯️targets/🧊️wgpu/🎇️shell-activation`, modules in `…/🐚️Shell/…/📥️staging/{🎇️activation, 🖐️pointer}`. Regenerate the tree from live files: `python3 split.py`; check: `python3 check.py`.

## Seam
What a press, chord or settle step sets off: context menu + suggestion submenu, menu bar, pump/activation (palette, find, panel tab, keybinding, drop, extension call, pump crossing), context-menu row helpers, canvas edit gate. It calls only lower crates.

## Sizes (build counter)
- pointer: 261690 B / 4110 lines (4166 testkit) -> 209806 B / 3383 lines, 20 files
- activation: 64862 B / 1050 lines, 7 files

## Moves
- Whole files (only `impl PointerCtx` -> `ActivationCtx`; identity doc line): pump-activation, menu-bar, identity-and-types.
- `open_context_menu`, `release_suggestion_search`, `focus_suggestion_trace`, `sync_suggestion_submenu`, `CONTEXT_MENU_TREE_HIT_DOMAIN`: deferred-menus -> `🎇️activation/🍔️context-menu`.
- `canvas_edit_allowed(_at)`: access-and-routing -> `🎇️activation/🖼️canvas-edit`, now free `pub fn`s.

## Visibility and API
- No private item widened; moved items were already `pub` (new: `ActivationCtx`, the two free fns).
- Old crate: `pub use semio_renderer_wgpu_shell_activation::*;`, `PointerCtx::as_activation()`.
- Delegates on `PointerCtx`: activate_search_item, activate_find_item, dispatch_widget_drag_values, finish_tree_drag, open_context_menu, canvas_edit_allowed_at (view-chrome and shell tests call these).
- Removed from `PointerCtx` with no delegate (no external callers): the other moved methods, incl. canvas_edit_allowed. Call sites in keyboard, shell-hit, access-and-routing, deferred-menus use `as_activation()`.
- Unused explicit imports removed from the old root. Old dependencies all kept.

## Redo on the newer live files
- `split.py` cuts items by signature and closing brace, and routes calls to every moved, non-delegated method in all remaining old files (hoisting a `self.x.clone()` argument into `let path`; it stops if an argument still borrows `self`).
- Picked up: `context_holds` + new `open_context_menu` body, `keybindings_in_force`, `fill_context_menu_shortcuts`, `keybinding_invokes_with_args`, `activate_palette_action` (moved; no external caller, no delegate), menu-bar routing in shell-hit and keyboard.
- `semio-framework-pack-json` is dropped from the old manifest while no old code names it; the new crate declares it.
- Likely live breakage, not from the split, not edited: `🚪️wgpu-host-door-remainder` line 315 looks for the `strip_prefix` routes in `activate_search_item`; live code now has them in `activate_palette_action`.

## Also in tree
- test-support `SHELL_SOURCE_ROOTS`: new root listed BEFORE shell-pointer, so source-reading tests find the real `activate_search_item` body, not the delegate. Other splits may edit this list too: merge by hand.
- wasm compiler fixture `🔣️.json`: new crate entry.

## For the coordinator
Root `Cargo.toml` members/workspace deps, `Cargo.lock`, `📋️build-owners.json`: not touched.

## Not verified / unsure
- Nothing compiled. Imports were checked textually (check.py; its `path:str` is the primitive, the "unused" FRAMEWORK_COMMAND_CATEGORY_TAB_PREFIX is used inside a format string).
- Trait-method imports, borrow errors and unused-import warnings cannot be seen by the text check.
- Pruned new-crate dependencies may miss one reached only through a macro (`action_args_json!` needs semio-framework and serde_json, both declared).
- If another split changes `shell-actions` method placement, `self.as_actions().…` calls in the moved code must follow.
- Live files can move under this tree: compare `bases.txt` before landing (rerun split.py; it asserts on each edit).
