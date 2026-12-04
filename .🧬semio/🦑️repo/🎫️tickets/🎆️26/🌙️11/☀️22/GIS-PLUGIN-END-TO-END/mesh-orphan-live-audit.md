# Mesh Engine Orphan Error Audit

The failed 6327061431d9 capture reported one PolygonMeshSource retirement implementation and three DslField implementations under the engine crate for types now defined in the separate mesh model crate.

Live source now defines PolygonMeshSource in mesh-engine/📋️model/🦀️.rs and places artifact_retire_struct for it at line 105 in the same model crate. The three channel enums are also defined there, and model/🧬️fields/🦀️.rs is included by that owner and implements DslField for each. The old io/text/fields source is absent, and the engine root reexports the model types. The model Cargo manifest declares the DSL record, native owned value and pack dependencies used by these implementations.

This fixes the ownership location of all four reported orphan implementations in the inspected live source. It is not a compile result and does not establish which source revision a retry captures. No build, test, or code edit was performed.
