# 🔍️ Precompile review: Flow plugin and plugin framework (2026-12-22)

Read-only compile review, no cargo run. Static scripts (module paths, Cargo dependencies, cross-crate `use` resolution, call arity, struct fields, match variants) plus manual reading.

## Fixed

| Kind | Where |
| --- | --- |
| Product panel compiled in a crate lacking what it now imports (`commands`, `internal_actions_and_context_menu`, `node_names`) | Inspector moved from the `…-flow-flow-tests` crate to the editor crate: editor `📦️packages/🦀️rust/🦀️.rs` mounts it, inference-tests mirror no longer does, the flow artifact root and the three test mirrors re-export from the editor crate |
| Private module used from a sibling | `✏️editor/🦀️.rs`: `pub(crate) mod internal_actions_and_context_menu` |
| Unresolved paths in tests | artifact-access unit and end-to-end tests (`widget_from_node`, `widget_params`, `FlowCommand`), inspector unit test (`widget_id`) |
| Stale struct literal (`FlowExtensionContributes`) | flow test context and generation2d flow-window test |
| `response_action` now `Option<String>` | generation2d preview-eval invocation |
| Missing dev-dependencies (`Cargo.lock` not updated) | `📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts` |
| Missing `include_str!` file (values guessed) | `typed-operation-slots/projection-birth.json` |

Extensions: no errors found. `ext-harness/generate.py` was run once and rewrote the harness manifests.

## Doubtful

- `projection-birth.json`: the test may fail at run time if `deniedItems: 0` returns `Err`.
- `lent!` macro in `🚪️io/🛂️authority/🪶️snapshot`: loan type and `??` generics unchecked.
- `🧩️extension/🎟️claims` accessors on `parse_bytes`, `🚪️retirement` signatures, `IMPORT_STAGING_MAXIMUM_BYTES` re-export.
- brep sub-crate dependencies against their own manifests.

## Not reached

- Flow artifact: types, borrows, lifetimes and trait signatures were not read line by line (composed-source, retained jobs, routes, laws); only the scripted checks ran there.
- Plugin framework: `🫴️file-action-laws`, registered-app-construction laws, app-builder and extension-continuation tests, `🚚️scene-resources` test, media `📥️natural-source.rs` bodies.
- Extensions: dictionary, most of bim, draw, math and brep bodies and tests; fixtures.

## Correction

`projection-birth.json` was created with guessed values and has been removed again: it belongs to the author of the typed-operation-slots test. The original has to arrive by sync or be read from its machine.
