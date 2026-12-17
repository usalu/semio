# Active Editor Crate Dependency Audit

A read-only source scan followed `#[path]` modules from the active editor, play, commands, placement, panels, modes and kit crate roots. After the panel manifest fixes, no missing declared `semio_*` dependencies, unresolved explicit `extern crate` declarations, or missing module files were found in that scan. The same dependency scan of the active editor's integration test targets found no undeclared `semio_*` crates. The tree builder types, window helper and tree inference exports used by the panel are public.

The scan is lexical and does not replace Rust name resolution or compilation. The non-test active editor library source closure is approximately 240 KB, below the 262,144-byte default. A conservative traversal that also includes `#[cfg(test)]` sources totals approximately 345 KB; whether the repository's exact cfg-aware admission counts those files for a particular test unit remains to be verified. No build was started by this audit.
