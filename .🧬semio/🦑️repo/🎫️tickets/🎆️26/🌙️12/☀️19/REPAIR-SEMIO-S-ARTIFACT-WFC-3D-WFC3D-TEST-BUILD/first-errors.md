# 🩹 First Errors of `semio-s-artifact-wfc-3d-wfc3d` (tests)

Workspace `✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.toml`, revision `tree-20261219T0000`, checked on g1-m13 at 2026-12-19T08:16:32Z.

Reproduce: `repo cargo --store=shared --configuration=prototype -- check --keep-going --tests --message-format=json --manifest-path ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/Cargo.toml --jobs 4 -p semio-s-artifact-wfc-3d-config -p semio-s-artifact-wfc-3d-fill -p semio-s-artifact-wfc-3d-wfc3d -p semio-s-artifact-wfc-3d-transient -p semio-s-artifact-wfc-3d-inferences -p semio-s-artifact-wfc-3d-schema -p semio-s-artifact-wfc-3d-snapshot -p semio-s-artifact-wfc-3d-tests -p semio-s-artifact-wfc-3d-set-slot-positions -p semio-s-artifact-wfc-3d-mutations -p semio-s-artifact-wfc-3d-slot-connections -p semio-s-artifact-wfc-3d-mut-family -p semio-s-artifact-wfc-3d`

## Error 1 (✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🦀️.rs:22)

```text
error[E0432]: unresolved import `crate::mutations::change_solver`
  --> ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🦀️.rs:22:63
   |
22 | use crate::mutations::{change_edge, change_rule, change_seed, change_solver, change_tile_label, change_tile_media, change_tile_weigh...
   |                                                               ^^^^^^^^^^^^^ no `change_solver` in `mutations`
   |
help: a similar name exists in the module
   |
22 - use crate::mutations::{change_edge, change_rule, change_seed, change_solver, change_tile_label, change_tile_media, change_tile_weight, connect_slots, create_rule, create_slot, create_tile, delete_rule, delete_slot, delete_tile, disconnect_slots, move_slot, pin_slot, resize_slot, unpin_slot};
22 + use crate::mutations::{change_edge, change_rule, change_seed, change_seed, change_tile_label, change_tile_media, change_tile_weight, connect_slots, create_rule, create_slot, create_tile, delete_rule, delete_slot, delete_tile, disconnect_slots, move_slot, pin_slot, resize_slot, unpin_slot};
   |
```

## Error 2 (✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:494)

```text
error[E0063]: missing fields `base`, `decided`, `delta` and 3 other fields in initializer of `Wfc3dFillTickPayload`
   --> ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:494:23
    |
494 | ... = crate::editor::wfc3d::modes::edit::tools::fill::Wfc3dFillTickPayload { source_revision: source.clone(), assignments: document...
    |       ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ missing `base`, `decided`, `delta` and 3 other fields
```

## Error 3 (✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:552)

```text
error[E0063]: missing fields `base`, `decided`, `delta` and 3 other fields in initializer of `Wfc3dFillTickPayload`
   --> ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🧪️tests/🔬️unit/🦀️.rs:552:19
    |
552 |     let payload = Wfc3dFillTickPayload { source_revision: vec![7; 32], assignments: [("a".into(), Some("tile".into())), ("b".into()...
    |                   ^^^^^^^^^^^^^^^^^^^^ missing `base`, `decided`, `delta` and 3 other fields
```

## Error 4 (✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././../../../🎭️modes/✏️edit/🪟️windows/🧊️preview/🦀️.rs:397)

```text
error[E0063]: missing fields `base`, `decided`, `delta` and 3 other fields in initializer of `Wfc3dFillTickPayload`
   --> ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././../../../🎭️modes/✏️edit/🪟️windows/🧊️preview/🦀️.rs:397:10
    |
397 |     Some(Wfc3dFillTickPayload { source_revision: wire.source_revision, assignments: wire.assignments, contradiction: wire.contradic...
    |          ^^^^^^^^^^^^^^^^^^^^ missing `base`, `decided`, `delta` and 3 other fields
```

## Error 5 (✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././../../../../👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️preview/🦀️.rs:50)

```text
error[E0061]: this function takes 2 arguments but 3 arguments were supplied
   --> ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././../../../../👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️preview/🦀️.rs:50:36
    |
 50 |         instances_delta_json: Some(editor_preview::instances_delta_json(document, transient, None)),
    |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^                      ---- unexpected argument #3 of type `std::option::Option<_>`
    |
note: function defined here
   --> ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././../../../🎭️modes/✏️edit/🪟️windows/🧊️preview/🦀️.rs:300:8
    |
300 | pub fn instances_delta_json(document: &Wfc3dSnapshot, transient: &Wfc3dTransient) -> String {
    |        ^^^^^^^^^^^^^^^^^^^^
help: remove the extra argument
    |
 50 -         instances_delta_json: Some(editor_preview::instances_delta_json(document, transient, None)),
 50 +         instances_delta_json: Some(editor_preview::instances_delta_json(document, transient)),
    |
```

## Error 6 (✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🦀️.rs:22)

```text
error[E0432]: unresolved import `crate::mutations::change_solver`
  --> ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/././../../../🦀️.rs:22:63
   |
22 | use crate::mutations::{change_edge, change_rule, change_seed, change_solver, change_tile_label, change_tile_media, change_tile_weigh...
   |                                                               ^^^^^^^^^^^^^ no `change_solver` in `mutations`
   |
help: a similar name exists in the module
   |
22 - use crate::mutations::{change_edge, change_rule, change_seed, change_solver, change_tile_label, change_tile_media, change_tile_weight, connect_slots, create_rule, create_slot, create_tile, delete_rule, delete_slot, delete_tile, disconnect_slots, move_slot, pin_slot, resize_slot, unpin_slot};
22 + use crate::mutations::{change_edge, change_rule, change_seed, change_seed, change_tile_label, change_tile_media, change_tile_weight, connect_slots, create_rule, create_slot, create_tile, delete_rule, delete_slot, delete_tile, disconnect_slots, move_slot, pin_slot, resize_slot, unpin_slot};
   |
```

## Error 7 (✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././../../../🎭️modes/✏️edit/🪟️windows/🧊️preview/🦀️.rs:397)

```text
error[E0063]: missing fields `base`, `decided`, `delta` and 3 other fields in initializer of `Wfc3dFillTickPayload`
   --> ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././../../../🎭️modes/✏️edit/🪟️windows/🧊️preview/🦀️.rs:397:10
    |
397 |     Some(Wfc3dFillTickPayload { source_revision: wire.source_revision, assignments: wire.assignments, contradiction: wire.contradic...
    |          ^^^^^^^^^^^^^^^^^^^^ missing `base`, `decided`, `delta` and 3 other fields
```

## Error 8 (✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././../../../../👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️preview/🦀️.rs:50)

```text
error[E0061]: this function takes 2 arguments but 3 arguments were supplied
   --> ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././../../../../👁️viewer/🎭️modes/👁️view/🪟️windows/🧊️preview/🦀️.rs:50:36
    |
 50 |         instances_delta_json: Some(editor_preview::instances_delta_json(document, transient, None)),
    |                                    ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^                      ---- unexpected argument #3 of type `std::option::Option<_>`
    |
note: function defined here
   --> ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/🪞️mirror/./././././../../../🎭️modes/✏️edit/🪟️windows/🧊️preview/🦀️.rs:300:8
    |
300 | pub fn instances_delta_json(document: &Wfc3dSnapshot, transient: &Wfc3dTransient) -> String {
    |        ^^^^^^^^^^^^^^^^^^^^
help: remove the extra argument
    |
 50 -         instances_delta_json: Some(editor_preview::instances_delta_json(document, transient, None)),
 50 +         instances_delta_json: Some(editor_preview::instances_delta_json(document, transient)),
    |
```
