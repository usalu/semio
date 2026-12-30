
## slice: os+ui+other
- FIXED 🧰️framework/.../🌳️retained/🌳️tree/🔀️reconcile/🦀️.rs: after the projection crate split `record_intent_bindings` was no longer imported while 🌳️ui-tree-reconcile still calls it (E0425). Added to the `use semio_ui_retained_tree_tree_projection::{...}` line.
- checked, no fault found by reading: projection crate (Cargo, workspace member, visibility, imports, testkit re-exports, test paths/fixtures), nodes Cargo deps, plugin file_transfer (+tests), import_size_code hook chain, notice RetireOwned/bilingual_line, extension-routing byte answers (router, wgpu invoke, tests), completed receiver, clock stride, canvas2d retained paths, board port rule, node-graph-edit list value.
- not read: os neural files (other fork).

## slice: flow+neural

Read: flow plugin draw extension, os flow module (drawing store, scene pages, host, preview drawing, snapshot, wasm request, schema), neural engine diffs. Nothing compiled. No compile fault found by reading; 2 certain runtime faults fixed.

| file | fault | fix or doubt |
|---|---|---|
| ✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/🦀️.rs `controls()` | drops `table()` rows: their Dictionary defaults hit the ordered-map "retired before drop" assert, so `extension_manifest_json` panics | fixed: borrow the inputs, then `ColdRetire::retire_cold` inputs and outputs |
| ✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw/🧪️tests/🔬️unit/🦀️.rs `typed_hex_colors_read_as_the_shared_parts` | plain `Dictionary` dropped, same assert | fixed: `ColdOwner::new(..)` |
| 🧰️framework/.../🌊️flow/🖼️preview/✏️drawing/🦀️.rs `received_text_layer` | no caller left after remove-readtext | doubt (compiles, pub): delete later |
| draw `📦️packages` and component | crate `semio-s-plugin-flow-draw-text` removed | doubt: locks must be refreshed and the extension repackaged, else `packaged_descriptor_lists_the_registered_operators` fails |

Checked, no fault: no remaining reference to the removed text-read API or crates; `FlowControlKind::Points` matches (node facts, composition, 2D inspection); `refuse_cycles`/`cycles` imports and borrows; `project_blocked_ports` visibility; `DrawingScenePager`/`drawing_scene_stamp` exports; new fixtures present; `cycleAmong` words en/de.

## slice: generation2d

Read-only check of the 87 changed generation2d files and the ✏️s/🧑‍💻dev mounted-text test; nothing compiled. E = `✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor`.

### Fixed in release27

- `E/🧪️tests/🔬️unit/🦀️.rs`: `set_preview_off` (used by `every_command`), `import_drawing` and `import_drawing_request` (already missing in next27) were not imported: unresolved in the `editor-routes` test. Added, with `evaluate` and `flow_eval_cancel`.
- `E/🧪️tests/🔬️unit/🎛️command-surface-laws/🦀️.rs`: `every_command` lacked `FlowEvalCancel` and `Evaluate`; keywords lacked `flow-eval-cancel`, `evaluate`, `set-preview-off`; route counts said 22/27/22, the lists give 25 bounded tools, 30 proofs, 25 publication contracts (run-time failures of the laws).
- `E/🧵️retained-commands/🦀️.rs`: `setPreviewOff` without `ids` handed the raw graph selection (prefixed canvas targets) to `apply_selected`; it now strips the prefixes with `generation2d_target_id`, as the marks do (behaviour, not compile).

### Doubts (not changed)

- `semio-s-procedural-core-graph-authoring` sits outside the generation2d workspace (its own `workspace = "../../.."`): manifest and workspace membership are the foundation slice's; every generation2d user of it declares the dependency. Lock files not refreshed.
- Call sites into other slices were matched by name and signature only where listed below: graph-authoring, flow-preview drawing, plugin `import_size_code`, UI contract builders. Macro expansions (`app_commands!`, `bounded_first_step_tool_proofs!`, derives, `config_diff!`, `field_set_mutations!`) were not expanded.
- `E/📌️panels/🔍️inspection`: largest new code (retained UI builders, closure lifetimes); read, the likeliest place for a type error.

## slice: foundation+playbook (incl. graph-authoring crate)

| file | fault | fix |
|---|---|---|
| playbook procedural `🦀️.rs` | port took the patch side over the newer base: topic label became "Building Component"/"Bauteil"; `🛂️actor.json` and the packaged descriptor say "Parametric Column" (runtime test fault) | restored "Parametric Column"/"Parametrische Säule", still localized for both topics |
| playbook procedural `🧱️learning-program-and-geometry/🦀️.rs` | same merge dropped `"" =>` default example; `a_question_without_an_example_starts_from_the_provider_default` would fail | `learning_program_json("")` answers the first program again |
| `🧫️fixtures/📤️solid-export/🔣️.json` | refusal row `exampleId: ""` contradicts that default | row removed |

Read against definitions, no compile fault found: graph-authoring (imports, row variants, retire_cold, manifest, workspace deps, lock entry, law includes), host-scratch wires, generation fold `Insert`, preview_scope removal, playbook builder/labels/fault notices.
