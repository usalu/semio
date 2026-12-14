# IFC4 SQLite Reference Target

Private delta fc107c3a8779f7987c2e7d36951cb4fdf2b389412d71d14dd11757896e80a246 follows the scalar owner. The scoped proof reads a table-8 reference word, checks its cell and child relationships, and scans each table-5 entity identity one byte per turn. A unique matching target must agree with the stored SQL relationship; an absent target requires a null relationship. Matching duplicate IDs are refused. The proof lends the u64 word but does not claim the value row or certify uniqueness of unrelated entity IDs.

The IfcOpenShell and SQLite oracle verify-ifc4-sqlite-reference-target.py passed for a real placement-to-point reference and independent resolved, unresolved, wrong-target and duplicate-target SQL cases. The Rust fixture covers denial, replay, canonical decimal and these fault cases but was syntax-checked only. Registration and general decoding remain unmounted.
