# Floor Saw Control Joint Archive And Static Stages

The SQLite stage produces seven guarded paths using `floorSawJointPrefix`, with 38 exact binary64 words, signed station/feed and four signed two-dimensional support-strip corners. Provisional tables 125/126 have widths 116/29; there is no pose or separate support boolean. Float descriptors belong to the shared projection columns owner. Its direct in-memory SQLite fixture compares all 38 binary64 words.

The public physical SQLite roundtrip passed 131 assertions with negative placement and strip values, full table census, no pose and foreign-key validation: `repo tools exec --light bun -- test <ticket>/staged-floor-saw-joint-sqlite.test.ts`. Native exact-word test and public suite regression are staged but not natively compiled.

Static stages provide Flow serialization of signed coordinates and required strips, 38-word native/text semantic census, native Flow and text law, EN/DE distinct tree kind and preview, inspector of wheel/guard and supports, and wheel-track guidance. `compose-floor-saw-joint-static.mjs` dry-composes against mounted CNC and virtual Nail/Rotary/Grinder predecessors, including the authored wire/record stages. Rust outputs passed pinned rustfmt parsing. The virtual Nail predecessor remains partial and replay is separate; no production files were changed.
