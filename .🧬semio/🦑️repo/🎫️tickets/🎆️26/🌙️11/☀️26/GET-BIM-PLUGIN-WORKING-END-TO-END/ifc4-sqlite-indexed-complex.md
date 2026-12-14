# IFC4 SQLite indexed complex receipt

The staged indexed entity-pages receiver accepts the typed paid complex-row receipt in addition to the existing simple receipt. Both use the same unique-ID index and paged row custody. The candidate key includes the receipt kind and source slot identity; settlement requires the matching owner to be retired and the entity ordinal advanced.

Private manifest SHA-256: d676cdd4b3c54ca11a51520bb540044b7dac66c0cd39231e6171b4724b06231c. It depends on the staged complex-row issuer and shared model contract. Rustfmt passed, but the Rust candidate has not been compiled or run.

The independent verify-ifc4-sqlite-complex-order.py SQLite oracle passes mixed simple/complex ordering and cross-kind duplicate-ID rejection. It does not execute the Rust receiver. Native replay and registered snapshot integration remain open.
