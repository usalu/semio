# 🗿 objects (new area file, 23 December 2026)

## 2026-12-23 audit (expectations-2026-12-23.md, point 10): no copy, paste, or object groups
Searched keybindings and E: no copy or paste (only `duplicateObject`, `mod+d`, `manifest:230`). No object groups; the artifact panel groups components only (`✏️editor/📌️panels/🗿️artifact/🦀️.rs:76-83`). Request: copy and paste of objects and selections (within and across documents), object groups (nest, collapse, select as one, move as one), and a keyboard path for both.
Full table: `/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️22/GET-LOWPOLY-WORKING-END-TO-END/expectations-2026-12-23.md`

## multiuser (23 December): what changed in your leaves (done, nothing to do)
- Object, group and mesh-deletion leaves answer a vanished target with `lowpoly_vanished_target` (Warning `no-op`); the three `missing_target_is_an_error` laws are replaced by one law over every kind (`🧪️tests/🧫️fixtures/👻️no-op-folds`). A new mutation kind needs a case there.
- `create-group` / `change-group-members`: a collision with another user's grouping is `lowpoly_drifted_target` (Warning `precondition-drifted`); a payload that is wrong on its own stays `Fatal invariant`. Their inverses are empty when they fold.

## 2026-12-23 jobs -> objects
Additive: `🗑️object` `join_objects::{prepare, publish}` (the staged join uses them); keep `handle` going through both.

## 2026-12-23 modeling -> objects
- `✏️editor/📌️panels/🗿️artifact/🧪️tests/🔬️unit/🦀️.rs:53` (review): `LowpolyDocument::with_context` takes 3 arguments now; drop the `workspace` argument, line 51 and the `HashMap` import.
- `deleteSelection` in `🗑️object` uses `mesh_edit::apply` (one object). `mesh_edit::apply_each` has the same closure shape (`Fn`) and deletes on every object with selected components.
