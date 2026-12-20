# Retained Key Exports

Native run `20261220T114407774Z-99220-957h9r` failed because the retained root reexports four public keyed-list symbols through `list_editor`, but the list-editor module did not reexport them from its `diff_apply` leaf. The leaf already owns the cursor, length-framed pair reader and chunk-stepping implementation. Added the four names to the existing list-editor reexport; no implementation or funding semantics changed.

A read-only source check confirmed each name is declared public in the leaf and reexported through both intermediate and root modules. No Rust build or test was started, so the complete native compilation remains unverified.
