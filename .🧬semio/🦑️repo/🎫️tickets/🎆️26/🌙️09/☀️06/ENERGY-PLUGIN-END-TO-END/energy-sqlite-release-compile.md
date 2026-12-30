# Energy SQLite release compilation

The release report identified ambiguous error inference in portable-weather reconstruction and ambiguous controlled conversion trait methods in native record conversion. The reconstruction stage now specifies `ValueError`, and the native conversions explicitly select `FromValue` and `ToValue`.

The existing language-neutral portable-weather fixture and SQLite test cover multi-chunk reconstruction, invalid rows, and native binary and text round trips. `repo test-file --dry-run` successfully resolved the test to the Energy model Rust library suite; it did not execute the suite. The owning release build is responsible for compilation and execution validation, avoiding a concurrent duplicate build.
