# DIN 18599 Fan Schedule SQLite Archive

The optional fan schedule is stored as a nullable checked text column with the three camelCase wire values. Rust and TypeScript projection and reconstruction preserve it; native borrowed admission and physical schema limits include the additional column. A shared JSON fixture exercises present and absent values. Rust and TypeScript archive tests cover all variants and malformed values.

The independent Node 24 test `verify-din18599-fan-schedule-sqlite.mjs` passed using `--experimental-transform-types`. It exercised the actual TypeScript projection, all three choices and null, a real SQLite constraint, and reconstruction after independent SQL edits. Python SQLite also accepted all authored tables and confirmed the zone column count and position.

The repository test-file runner did not complete during this investigation. Direct offline Cargo testing stopped before compilation because the DIN18599 workspace editor manifest inherits a missing `semio-ui-contract` workspace dependency.

## Combined PV And Schedule Recheck

The live PV SQLite schema, Rust and TypeScript projections, reconstruction, native admission and row and file preflight retain the restored monthly evidence fields. Native field positions match the restored model: mean peak power, performance factor, and twelve-month irradiation tuple. The semantic limits fixture and both test implementations were corrected for the additional schedule column (31 columns, 8164 schema bytes, 2296 full-case value bytes).

The reproducible Node witness parses all eight combinations of absent/present PV and four schedule states using the actual full TypeScript snapshot parser. It then projects populated PV and schedule data, checks all twelve PV rows with independent SQLite, edits both the schedule and one PV value including its binary64 companion, and verifies complete reconstructed snapshot equality. The witness passes under Node with `--experimental-transform-types`.
