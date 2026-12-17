# Audit: test files unreachable from a Cargo target

Script: `audit-test-registration.py` (this folder, an input script). Method: every Cargo package manifest under the repo gives its roots (`[lib]`, `[[test]]`, `[[bin]]`, `[[example]]`, `[[bench]]` paths, `build.rs`, `src/lib.rs`, `src/main.rs`, `tests/*.rs`). From each root the script follows `mod x;` (with `#[path]`, mod-rs and non-mod-rs rules) and `include!`. A candidate is any `.rs` file below a `🧪️tests` directory.

Result (2026-12-15): Rust candidates 13672, not reachable from any target: 1076. TypeScript candidates (`*.test.ts` or any `.ts` below `🧪️tests`): 11246. Their reachability (a suite `files` or `trees` entry, or a bun test glob) is not audited here.

Orphans by tree (first four path segments):

| Tree | Orphans |
| --- | --- |
1076WS

Caveats: macro-expanded `mod` declarations and `include!` through constants are not followed, so some listed files may be reachable; `🗑️generated/crt/audit-rs.json` holds the candidate set to verify. The coordinator count of 1,513 includes TypeScript candidates; the Rust part found here is 1076.
