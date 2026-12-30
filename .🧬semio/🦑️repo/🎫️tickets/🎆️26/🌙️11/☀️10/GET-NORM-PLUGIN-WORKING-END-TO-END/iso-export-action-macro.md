# ISO Export Action Macro

The verified Base replay 4e4faecd8604f1cab10bdb44297f4d6ae555a025ff45bfa53fc0339985b2c0e3 failed while compiling the ISO 16757 editor: its two declared geometry export actions were passed to a shared live command macro that accepted no action declarations. The existing handlers validate the geometry identifier and construct typed IFC and STEP commands.

The macro now accepts explicit action literals and handler identifiers, dispatching after the original fault guard and before unknown-action fallback while preserving the original built-in actions. The existing IFC/STEP native tests exercise valid and invalid identifiers and the host-only publication contract.

SQLite/source routing law was red in 20261221T064923892Z-66827-34rlt1 and green in 20261221T064956106Z-67413-efxpbf. Pinned rustfmt parsed the macro in 20261221T064956109Z-67412-ckz396. Pinned rustc expanded both actual macro arms in an isolated stub in 20261221T065035981Z-68109-vrt7lw; that stub deliberately lacks full crate symbols, so complete native compilation remains pending.
