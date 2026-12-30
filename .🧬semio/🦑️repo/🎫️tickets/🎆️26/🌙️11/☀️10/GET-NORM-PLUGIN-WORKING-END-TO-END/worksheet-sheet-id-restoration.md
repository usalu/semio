# Worksheet sheet ID restoration

Restored the incremental workbook sheet ID inventory and first-free ID allocator, using the existing worksheet and unsigned sheet ID cursors. Added a language-neutral fixture for empty workbooks, gaps and missing IDs, and invalid ID spelling. The existing mutation test exercises grants of 1, 2, 7, 64 and unlimited work units and checks the caller-owned allocator workspace.

Independent fixture validation uses Python's XML DOM and SQLite to check the parsed values and first free identifier. The central owner runs the locked WASI build and authored Rust test.

Restored the neighboring worksheet part ordinal cursor and its neutral fixture. It reads no more than one path byte per work unit, recognizing canonical positive numeric worksheet part names with exact case and rejecting leading zeroes, extra suffixes, and integer overflow. A standalone Rust test exercises work grants of 1, 2, 7, and unlimited, and an independent Python regular-expression oracle checks the fixture cases.

Restored the worksheet relationship slot allocator and neutral fixture. It incrementally clears caller-owned workspace, inventories exact relationship IDs, takes the first worksheet relationship's dialect or the workbook fallback, and selects the first free positive ID. The standalone Rust test exercises bounded grants and result caching; the independent fixture oracle checks the same choices using a set of IDs.
