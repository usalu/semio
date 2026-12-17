# Native Publication Stamp Removal

Removed the stale `native.publication` declaration and its two sole-use imports from the repository cache budget opening module. The authored image-stack removal explicitly retired that stamp. Scoped search confirms the removed symbols no longer occur in that module. The APFS reclaim source and TypeScript package entry currently exist; their presence alone does not establish that the retired image stack should be used. No dedicated graph/products scoped directory owner was established by the scoped search. No build was run.

The budget reader fixture retained both current `filesystemBytes` and retired `usableBytes` values. Removed the latter; the current TypeScript and independent Rust readers both report `filesystemBytes`. Focused run 20261216T224909245Z-24958-fn190v passed the declared row and then failed the retired `oversize-new` expectation: the current schema accepts its capacity. No Python oracle was found in the budget test tree. Further fixture migration remains needed.

Migrated the stale oversize cases to a schema-maximum refusal and an accepted large directory. Focused reader run 20261216T225153259Z-26528-17ue3n passed two tests and 26 assertions on snapshot 69c7d67908e5; all 1006 inputs remained unchanged.
