# XLSX retirement trait scope

The matrix Rust diagnostic for `semio-s-artifact-stdio-xlsx-base-model` reported `with_retirement` missing at `🔺️diff/🦀️.rs:487` and `:1083`, and identified `NativeDecodeWithRetirement` as the implemented trait. The live file already imported that trait at the file root, but both calls occur in nested module `retained_root`, which does not inherit the root import. The trait import was moved into that module; the call bodies and custody semantics are unchanged.

The model manifest already declares the loan crate as a direct path dependency. The adjacent worksheet commit preflight source files that call the same method already import the trait themselves. Source and TOML inspection ran under repo as `20261220T070513420Z-21255-0yw6q9` and `20261220T070524913Z-21560-yymkfz`. No independent Cargo build was started while the Process standalone build was active; matrix recapture supplies the actual compile validation.
