# IFC4 SQLite Entity ID Index

Private delta 080cb84c2eb3893984434334d1d0c573f31f1d0be1befe808ec36acb3faa5205 and write-budget successor 14678d24a1269b9d5b4b8dcd6b1cfa1c91c76379ab34c3d75efa554d93a2ab04 replace sequential duplicate scanning and lookup with the existing paid numeric AVL lower-bound and insertion cursors. The ID index transfers together with its paged row custody. The insertion budget includes a conservative eight-node write allowance, which still requires native accounting verification.

The SQLite oracle verify-ifc4-sqlite-entity-index.py passed 1024 keys, present and absent lookups and duplicate rejection. The Rust fixture uses a cold-populated multi-page AVL to stage funded lower-bound denial and lookup cases, plus the single-row custody chain; it was syntax-checked only. Actual funded AVL insertion, its write bound, type and borrow checking and a real multi-row receipt fixture remain unverified. Actual IfcSnapshot migration and decoder registration remain unmounted.
