# WGPU roster birth oracle audit

The independent SQLite law in 📄️raster-sources/🧪️tests/birth-credit.test.ts:8 still assigns two items and two work units to turns=2. The revised neutral fixture birth-credit.json assigns one each to the new lease-no-items row at turns=2, so the existing TypeScript test will fail. Its law must model all four one-item phases.

The Rust test 🧪️tests/🦀️.rs:179 only covers interruption after one or two birth turns. The new lease ownership appears after three. If extended, the one-close-turn terminal assertion at line 183 must become a loop over the paid close path. The eight-turn complete-birth loops at lines 161 and 172 still allow four phases. The existing less-than-128-byte roster layout assertion at line 158 may be stale after adding ControlledRetirement and binding; its actual size was not compiled or measured.

No source edit, test execution or build was performed in this audit.
