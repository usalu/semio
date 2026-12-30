# Holder callers, Rust: cache-gc-reader

Check: `sh apply.sh`. Apply after `../holder-callers` (the new test reads its shared cases). NOT compiled: in ab58's compile set.

- The reader asks `semio-framework-holder-census`; the Linux branch uses `proc_paths`, so an unreadable own process is `None` and no longer "nothing open". One dependency (Cargo.toml, one line of Cargo.lock).
- `OpenFiles` keeps the listing's warnings; a capture they concern is unknown, as in TypeScript (`🧹️cache-gc/🧪️tests/👁️open-covers`).

The git daemons, index lock and the other three crates moved to sync-ready's r5-6. `cargo metadata --locked` was not possible in the partial copy.
