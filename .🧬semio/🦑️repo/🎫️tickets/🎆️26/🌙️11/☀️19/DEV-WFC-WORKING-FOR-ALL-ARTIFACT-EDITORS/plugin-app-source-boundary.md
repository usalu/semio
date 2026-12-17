# Plugin App Source Boundary

Projection capture now belongs to the existing original-job-ownership crate; the command bridge moved to that same owner. The declaration job contract explicitly reexports both, preserving public paths. The only dependency edge added is original-job-ownership to semio-os-kernel; decl-app dependencies are unchanged.

WASI p2 source closure analyzer: decl-app production 26 files, 240070 bytes, 3209 lines; test 26 files, 240070 bytes, 3227 lines. Ownership production 13 files, 110614 bytes, 1234 lines; test 15 files, 125047 bytes, 1415 lines. Strict repo limits reported one near warning (decl-app test lines 3227/4000), no over limit.

Managed Cargo ingress was unavailable due to stale-binary-contract. Metadata-only fallback using managed Cargo home and RUSTC=rustc/RUSTC_WRAPPER= succeeded offline for root, WFC bridge and hub; canonical lock change adds semio-os-kernel to original-job-ownership. Rust compilation was not run.

The app-dependent declared action adapter was separated from the generic command producer after guest E0405. The public module reexports the generic API and owns the adapter. Updated WASI production/test closures: app 27 files, 241504 bytes, 3226/3244 lines; ownership 13/15 files, 109663/124096 bytes, 1228/1409 lines. No Rust build was run.
