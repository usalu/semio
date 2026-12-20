# Offline Cargo cache diagnosis

The installer run `20261220T045939983Z-2-rk8u2r` reports that `.cache/b/r` did not have the current format and was moved to `.cache/b/birth-cf117af59bc9467350103286`; its new managed Cargo home has an empty registry, so lock settlement reports `serde_json` missing. The moved directory currently holds no registry data.

A separate older cache exists at `.🧬semio/🦑️repo/⚡️cache/rust/fixed/m/cargo/home/registry`, including archives and a sparse index. Its `serde_json-1.0.154.crate` has SHA-256 `e7e9cc8b1b85264074fbcc02a88680c4096b1e47df8f739dceb03bf482f04bd6`, exactly matching the root lock. Every present archive below was hashed against the corresponding lock checksum:

| Lock | Registry packages | Missing | Bad checksums |
|---|---:|---|---:|
| root | 709 | pin-project-lite 0.2.19 | 0 |
| puzzle 3D | 383 | pin-project-lite 0.2.19 | 0 |
| puzzle 5D | 376 | pin-project-lite 0.2.19 | 0 |
| hub | 783 | pin-project-lite 0.2.19 | 0 |
| puzzle 2D | 412 | aes 0.9.4, geo-types 0.7.20, inout 0.2.5, pin-project-lite 0.2.19, sha2 0.11.1 | 0 |

The legacy sparse index also lacks 0.2.19. With the legacy CARGO_HOME and explicit native RUSTC, `cargo metadata --offline --locked --no-deps` for 3D succeeds, but full `cargo metadata --offline --locked` fails on pin-project-lite 0.2.19 (only 0.2.16 and 0.2.17 available in the index). The locked archive checksum is `f120c8d5021b34abd2f2ffd7ee96687cbcd6c54a3e68d86b6169f4a5cd480ffe`. DNS for static.crates.io failed in this environment. A network-enabled, repository-managed `workspace:deps-cargo` fetch is the proper route to populate the current store, followed by locked Cargo validation. No cache transplant, lock or dependency change was made. Source-native checks and no-deps metadata remain useful but do not validate native compilation.
