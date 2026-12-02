# Durable Store Canonical Close Linkage

The terminal emitter log recorded E0425 at `🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/🧩️composition/🗄️durable-group/🧵️planning/🔗️bound/🦀️.rs:38`, twice for `self.json` and `self.wire_json`. This bound module is included under engine-stage, which imports `planning` from the separate durable-group-wire crate. Its existing `close_canonical` helper was private to that crate, so the bound module's `use super::*` could not resolve it.

Made the existing helper public in `🧩️composition/🗄️durable-group/🧵️planning/🦀️.rs` and explicitly imported it in `⚙️engine/🗄️stage/📥️lifted/🗄️durable-group/🦀️.rs`. The helper's existing grant, physical-retirement and performed-work conditions are unchanged.

The neutral fixture and source-coupled SQLite test under `🧵️planning/🧪️tests/🔐️close-link` failed before and passed after the change: one test and eight assertions. A tiny pinned-rustc oracle compiled the exact helper and stage import against stub ownership types, and executed empty, denied grant, denied work and funded cases successfully. The oracle checks isolated name visibility and logic, not the complete crates.

The ticket-local `store-close-footprint.ts` uses the real Rust source closure reader. Host-cfg checks passed: engine-stage with deflate, 4 files, 91,012 bytes and 980 active lines; durable-group-wire, 14 files, 139,044 bytes and 1,700 active lines. Both retain their unchanged 32-file, 262,144-byte, 4,000-line caps. No full compiler build was run. Generated oracle files were removed.

The fresh normal s launch produced a newly compiled Cargo artifact for semio_os_store_engine_stage during its native descriptor emitter build. This is the full crate that had failed with E0425 at the two canonical close calls. At that observation the emitter had emitted 58 new artifacts with no reported compiler errors. Emitter publication and GIS browser acceptance remained pending.
