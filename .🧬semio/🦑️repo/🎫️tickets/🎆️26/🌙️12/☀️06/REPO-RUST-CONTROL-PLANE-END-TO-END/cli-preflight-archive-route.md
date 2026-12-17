# CLI metadata preflight from the q9 archive

The lightweight compile route is the ticket's [CLI integration preflight](cli-integration-preflight.py) under a normal `repo capacity run` reservation. It invokes the physical pinned Rust compiler with metadata-only output and reuses the established q9 release dependency lane at `.cache/b/r/m/u/l/q1f56a7/release/build`. The lane retains the generated build verbs at `semio-framework-repo-cli/5e8736465a8ab481/out/build-verbs.rs`. This observational route avoids a second Cargo command.

The only missing current path dependency in the q9 emitted roster is `semio-framework-repo-cargo-out-of-space`. Neither the retained q7 nor q9 installer-only capsule contains it. The q9 source cut contains the leaf source, but its CLI manifest did not declare the crate. The leaf's current Rust source is byte-identical to the q9 source. Its two regular dependencies are Cargo lanes and Serde JSON. Its dev-only Regex dependency is outside the metadata preflight. Evidence is in `20261216T233605935Z-70242-jk5ygl` and `20261216T233726506Z-21630-ti0m8v`.

The q9 lane provides both metadata and link archive forms of these dependencies. All 12 Rust, JSON and TOML files in the live Cargo lanes crate matched the physical q9 source bytes in `20261216T233940667Z-51626-j98yra`. The Cargo lanes metadata receipt requires the canonical Serde JSON unit `serde_json-456b6909a53a04c5` with stable version hash `07b0fdea956e1bf0db6d3bbcd13022d7`. The exact physical q9 archive has lane storage key `4996d5e773674368` and that same metadata hash. Rust's dependency lookup needs the canonical identity even when the physical archive path differs.

| Dependency | Archive path relative to the q9 release lane |
|---|---|
| Cargo lanes | `semio-framework-repo-cargo-lanes/b54df49e18f8ee38/out/libsemio_framework_repo_cargo_lanes-b54df49e18f8ee38.{rmeta,rlib}` |
| Serde JSON | `serde_json/4996d5e773674368/out/libserde_json-4996d5e773674368.{rmeta,rlib}` |

The first missing input can be supplied by compiling the live `🈵️out-of-space/📦️packages/🦀️rust/Cargo.toml` library as an additional metadata override, using the same pinned compiler and Cargo lanes-compatible Serde closure. The coordinator owns that preflight execution. This investigation performed archive and source observations only.

The standard Cargo scheduling estimate is computed from the selected package closure and learned work class, with a flat compile fallback for an unresolved selection. Neither selection size nor learned class accepts a Cargo jobs argument. Adding `--jobs=1` therefore leaves this scheduling estimate unchanged, although it limits Cargo's later worker count. The light inspection route admits only noncompiling commands. The scheduler source was checked in `20261216T234045022Z-53015-a49jrt`. The coordinator's 768 MB direct metadata attempt compiled the new leaf and reached the complete CLI, where it exposed a separate doctor import issue.
