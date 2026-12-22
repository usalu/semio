# Grid2D Solver Codec

Browser run 20261220T235012302Z-22885-rmxp30 hit actual E0560 in Grid2D inference original binary decoding: ChangeSolver was built as a nested solver field, but its canonical leaf has flattened settings and exposes From<WfcSolver2d> and settings(). Text encoding and decoding had the same obsolete assumptions. Binary original and text decoding now use ChangeSolver::from(solver), and text encoding uses change.settings(); the on-wire DSL still carries the original solver block.

The authored retunes fixture contains mrv, 1000 backtracks, geometric base 10/factor 1.5 and four attempts. Portable Ajv validates the persisted solver schema and SQLite independently reproduces its exact before-to-after projection. Its source wiring test failed before and passed after the repair (20261221T004410721Z-74506-8brto6; 20261221T004427994Z-75336-eiefk1); it does not execute Rust codecs. The existing native mutation round-trip law now includes the same non-default settings across text, binary, and original receiving; that native law is pending execution. WASI source walker remains 30/32 files (20261221T004603901Z-79822-3p5vf9); scoped limits pass. The active Browser has an older captured source and continues for additional errors.

The WFC2D and WFC3D leaves genuinely contain a nested solver field, and their binary adapters construct that matching shape. No analogous repair was indicated there.

The active captured run completed Cargo exit 101 after 1,010 units. Its four Rust diagnostics are the binary E0560 and text E0026, E0027, and E0560 caused by those exact three old Grid2D bridge sites; no other error[E...] appeared in its completed log. This is diagnostic coverage of the old cut, not validation of the live fix.
