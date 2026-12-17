# 3D Draw Solid Catalog Fixture Review

Updated the neutral retained-command fixture with all five draw-solid actions in the typed command and publication-contract order. The first, second, third and fifth use the Model `WindowTransient` lane; `finishDrawnSolid` uses `WindowTransient` and `HostOnly`. Added all five action argument and required-field vectors, strengthened the Rust catalog law to compare the complete typed tool-ID order, and added corresponding independent TypeScript lane checks.

A source comparison matched all 59 ordered typed IDs, retained IDs, contracts and fixture rows. The complete portable 3D window-config contract passed using Bun. To restore strict Ajv compilation, its harness registers the already-declared `uint64` schema format, and the Results-window buckling conditional explicitly declares the same string-or-null type as its outer property. A regression confirms null still works as the default buckling source. The Rust fixture test was not run because no Cargo cache was available.

The existing Results-window JSON schema validates only a scoped source prefix while the TypeScript parser also validates encoded segment length; that pre-existing broader schema/codec gap is separate from this conditional type repair.
