# glTF literal resource path export

The held `847d65bab3ca` URI helper was `pub(crate)`, so the schema crate could not import it across the snapshot crate boundary. Live source now declares it `pub`; `io` reexports the helper, the snapshot crate reexports the I/O module, and the schema crate reexports snapshot I/O. Existing neutral URI cases exercise literal path validation. This is source-level verification only; a fresh production capture must confirm compilation. No duplicate build was run.
