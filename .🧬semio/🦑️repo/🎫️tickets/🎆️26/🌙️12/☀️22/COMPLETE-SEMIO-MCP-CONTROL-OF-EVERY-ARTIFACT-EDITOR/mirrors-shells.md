# 🪞️ TypeScript mirrors against their Rust schemas

## Generators
| output | source | writer | checker (cargo) |
|---|---|---|---|
| 🐚️shell/🤖️generated/🟦️.ts | 🖥️shell/🧬️schema/🦀️.rs `schema_registry::TYPES` | `SEMIO_TYPEGEN_OUT=<path> cargo test -p semio-os-shell --lib schema::tests` | same test without the variable |
| 🛂️manifest/🤖️generated/🪪️manifest/🟦️.ts | 🧬️schema/📽️projection rows | `repo run @semio-tech/framework-rs:generate` | `-p semio-framework-schema-projection --lib typegen_tests::exports_typescript_bindings` |
| 🛂️manifest/🤖️generated/📜️ui-contract/🟦️.ts | 🧬️contract/🧬️schema/🟦️projection/🧬️schema/🔣️.json | `repo run @semio-tech/ui-contract-rs:generate` (in-process TS, no cargo) | native `exports_typescript_bindings` in the ui-contract typegen crate |
| 🌉️mcp/🧬️schema/{🔣️.json,🟦️.ts} | 🌉️mcp/🧬️schema/🦀️.rs `schemas()` | `semio-os-mcp schemas` + schema-mirror.mjs | schema-mirror.mjs --check |

generate.sh covers only the shell and MCP outputs. Its 15:31 run: both cargo steps failed (exit 101, serde_json missing offline), then it ran the older binary.

## Method
Row strings were re-rendered in node and compared byte for byte; field and variant names of every mirrored alias were compared with the Rust items; both mirrors were type-checked with tsc (two files). Field types and optionality of pre-existing fields were not compared.

## Still open
- `UiTreeItemNode.inlineToolbar`, `UiTreeItemNode.detail`, `UiTreeSectionNode.headerToolbar`: need `UiStackNode` (closure of 64 types through `UiNode`) and `UiComponentSceneNode` (55 types, scenes). The projection has never carried `UiNode`; needs a decision (project the graph, or import the hand-written scene types).
- `RowNest` is `TreeDragKind::RowNest` (🌳️Tree/🧲️drag-drop/🦀️.rs:66), not a contract wire type. The TypeScript twin is `TREE_ROW_NEST_MIME`. No mirror entry. The build copy lacks the variant (live and copy differ).
- action-handoff: the dropped definition alone required `fault` `minLength: 1`; the parser and the producer accept an empty fault, so the constraint was not merged.
- No Rust test or repo typecheck was run.
