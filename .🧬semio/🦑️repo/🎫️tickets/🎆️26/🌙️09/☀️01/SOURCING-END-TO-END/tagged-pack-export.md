# Tagged Pack Source Export

The current kernel macro refers to `$crate::os_store::tagged_pack_source`, but the public store facade omitted that symbol while the lifted publication module already exposed it. Added the explicit re-export to the existing `prepared_operation_wire` list; codec and custody behavior remain unchanged.

The focused ticket test `tagged-pack-export.test.ts` failed on the missing facade export before the change and passed afterwards (one test, three assertions). This source-level check is not a Rust type check. The canonical build must still compile the deflate and OBJ mutation crates and complete Sourcing activation. No full Rust build was started while the independent Hub build was active.
