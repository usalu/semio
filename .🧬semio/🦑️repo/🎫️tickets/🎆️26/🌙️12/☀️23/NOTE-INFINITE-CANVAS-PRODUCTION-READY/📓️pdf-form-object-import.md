# PDF form object import

The PDF 1.7 annotation/form model references `PdfObject::Array` and `PdfObject::Int` when selecting choice indices but did not import `PdfObject`. The canonical object model already publicly defines that enum and both variants. Added the missing name to the existing crate import; no form behavior was changed.

A neutral fixture and AJV/tree-sitter syntax check verify the import and canonical enum variants. Red run 20261228T010338812Z-72680-02d8tl reproduced the missing import; green run 20261228T010357219Z-73412-kxeuk4 passed. This checks source syntax and the identified name binding, not Rust type checking or a full WASI build; a coordinated compiler retry remains necessary.

The PDF page-model dependency returned successfully through the fleet at 03:23:42 UTC. Its completed offload included a 6.3-second worker compile and verified transfer, recorded in `20261228T032541677Z-74465-8mb8hk`. Cargo continued through the combined PDF model and additional format crates. This clears the exact dependency that failed with missing `PdfObject` references in the previous build. The full component link and browser evidence remain pending.
