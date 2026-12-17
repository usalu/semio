# 2D Move Selection Point Load Audit

The shared Rust `fem2d_gumball_tick` is the only 2D `MoveSelection` struct producer found. Both native and browser editor command routes invoke it. It collects point-load IDs for all selected regions across load cases, and the cold diff requires this exact set before moving the positions. Load IDs are enforced unique across load cases by the add-load mutation.

The 2D TypeScript, GraphQL and protobuf declarations omitted the new field; they now expose optional `pointLoadIds`, nullable `[String!]`, and repeated `point_load_ids` with tag 10, respectively. Their source parses and the field types and tag were checked using the installed TypeScript, GraphQL and protobufjs parsers.

The field uses an optional list in both editors so the DSL and canonical JSON can omit it when there are no attached loads. The mutation derive counts an absent optional target list as zero inverse rows. Both mesh libraries passed WebAssembly typechecking with this contract. The plain and owned DSL decoders still need a round-trip test for omitted `point-load-ids`.

The generic `MoveSelection` inverse law now includes changed load records. The point-load-specific test also checks the inverse row count, exact undo and replay, and preservation of a collaborator's force edit. The selected Point load currently resolves to its owning region in `fem2d_transform_targets`. Individual point-load transforms still need explicit load-only targeting and enablement.
