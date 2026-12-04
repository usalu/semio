# XLSX OPC Leaf Authority

`MutationLeaf` binds provenance to the Rust derive identifier's physical source file. Each flat XLSX operation must be declared in its own canonical `🦀️.rs` directly under the owner named by its existing descriptor; the macro does not provide an attribute to override this authority. The four OPC leaves were restored to their original descriptor-adjacent source paths and mounted directly under the same public module names. Their payloads, semantics, inverse logic, descriptors, and schemas were preserved. No registry changes were needed.

`audit-xlsx-opc-leaf-authority.py` passes for all four canonical paths, exact descriptor owners, payload schemas, derive declarations, and aggregate mounts. `repo limits` reports the XLSX mutations test host at 32/32 files, 259,439/262,144 source bytes, and 3,806/4,000 active lines. The native build has not been rerun.
