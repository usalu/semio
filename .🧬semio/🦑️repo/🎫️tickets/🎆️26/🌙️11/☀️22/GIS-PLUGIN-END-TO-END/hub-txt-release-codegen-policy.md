# Hub TXT release codegen policy

The managed Cargo profile policy now issues a package-specific `codegen-units=8` for `semio-s-artifact-stdio-txt-tests` only when the repository owner is `🌎️hub/Cargo.toml`, the mode is release, and the producer resolves to a native artifact. It keeps global release `opt-level=3`, `codegen-units=1`, ThinLTO, and host settings. Prototype, wasm, other workspaces and other package selectors do not receive the override. Package matching is Cargo's exact named-package selector; the named package is a transitive production dependency, so selecting only the top-level Hub package cannot identify it.

The profile schema authors the override, the immutable plan includes it in its digest, rendering emits it, and the strict effective-configuration check requires its exact value. The neutral corpus covers macOS, Windows, Linux and negative scopes; Bun TOML and the independent @iarna/toml parser agree on the emitted table, with a tampered value rejected. The complete lightweight profile suite passed 17 tests with 800 assertions, including the neighboring-package exclusion.

This proves policy emission and effective-table validation, not Cargo unit-graph consumption or peak-memory reduction. The consuming Hub run must inspect the selected TXT library unit or rustc invocation and measure peak memory. Because the authored protocol is hashed into profile identities, this policy edit can invalidate previously captured policy digests even when selectors are otherwise unchanged.

The active Hub Cargo process (81402) received the exact package selector `profile.release.package."semio-s-artifact-stdio-txt-tests".codegen-units=8` with release optimization level 3 and ThinLTO. This verifies consumption of the authored selector at Cargo ingress on the real signed Hub build. The individual TXT release compiler flags and memory measurement are still pending.

## Actual trusted Hub release witness

At 23:19 Berlin, the live `semio_s_artifact_stdio_txt_tests` rustc child had effective `opt-level=3` and `codegen-units=8` arguments. It returned a successful Cargo compiler-artifact on cut `d7fb6610a344` at record 801 before 23:21:30. The current run provides a compile verdict for that package. Its whole-tree samples do not isolate the package's peak, and the complete native release has its own pending result.
