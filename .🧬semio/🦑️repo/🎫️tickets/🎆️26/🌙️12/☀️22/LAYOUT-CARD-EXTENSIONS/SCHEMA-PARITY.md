# 🧾️ Layout schema parity

## Audit findings, checked in the code

1. Schema graphql lacked `SetPageBackgroundDrawing`: real.
2. Text specs lacked 11 kinds: real for `🔤️.ebnf`, `🅰️.g4`, `🔣️.json`, `🔗️.graphql` and also `🛰️.proto`. `📖️.grammar.semio` was complete. `update-card-frame` was also missing from the ebnf `line` rule.
3. No parity test existed: real.
4. "11 kinds untested": false. No per-folder test, but the structure and semantic corpora cover all 11, and the TypeScript oracle asserts every variant is witnessed. Only Rust lacked an all-kinds law.
5. Layer deletion as `CreateLayer { remove: true }`: real.
6. Unmounted tests: only `🧪️tests/🔗️original-link` was orphaned. `🧬️schema/🧪️tests/🦀️.rs` is the model-tests `[lib]`, the diff laws are a `[[test]]`.

## Done (in the tree, not compiled, not run)

- Specs: schema graphql and the text ebnf, g4, json, graphql, proto name every kind (60). Binary protocol: `delete-layer` tag 61.
- `DeleteLayer { page_id, id }` replaces `CreateLayer.remove` in Rust cold and retained, TypeScript, specs, corpora, editor. Only an empty layer can be deleted, as before.
- `ReorderFrame { page_id, frame_id, to_index }` replaces `forward`, everywhere including the three editor sites; multi-selection test in `selection-scope`.
- New tests: `🧬️mutations/🧪️tests/🧾️parity` (representation parity, apply/inverse for every kind), every-tag binary round trip, `delete-layer` unit tests, five structure-corpus cases.
- Mounted `🧬️schema/🧪️tests/🔗️original-link`; removed its superseded `frames.rs`.

A static script check finds no kind missing from any spec and no `forward` left; all JSON under the subset parses.

## Not verified

No Rust build or test finished: one check stopped on a missing stdio `graph-snapshot` manifest, later runs never got a lane and are cancelled. No TypeScript test ran (`repo test-file` found no sealed partition group; the direct bun run never got capacity).

## Tests that matter

1. `semio-s-artifact-layout-layout-mutations` (`layout-mutation-laws`: parity, binary tags, retained corpora, `semantic_kinds_cover_every_variant`).
2. `layout-mutations-frames-tests-1` (`delete-layer`, `create-layer`, `set-frame-layer`), `-2`, and the frames fixtures (`reorder-frame`).
3. `layout-model-tests` (`original-link`, mounted for the first time), `layout-diff`.
4. Editor: commands (`selection-scope`), canvas, export (`pdf-drawing-laws`).
5. TypeScript: `🧬️schema/🧪️tests/🧳️retained/🟦️.test.ts`, `🧬️mutations/🧪️tests/🏗️structure/🟦️.ts`, and the canonical suite via `schema-canonical.ts` in this ticket.

## Open

- Frame groups: no code in the tree. Agreed model `Page.groups: Vec<FrameGroup { id, name, parent_id?, frame_ids }>`, io edits approved. Design note: the diff must carry the normalised groups (else the central diff inverse cannot restore them); `group-frames`, `ungroup-frames` and an inverse-only `set-page-groups` each need retained decision, output and inverse.
- Commit cost task: not started.
