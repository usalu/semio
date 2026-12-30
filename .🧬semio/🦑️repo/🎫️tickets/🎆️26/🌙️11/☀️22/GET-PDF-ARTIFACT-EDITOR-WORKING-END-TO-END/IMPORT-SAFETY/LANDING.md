# Landing package A

**Superseded by `../LANDING-ALL.md` and `../LANDING-ALL/land.py`.** The commands below are repeated there.

## Compile and test, smallest first
From the repository root, `T` = the ticket folder, `R` = `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf`. One at a time, through the gate. "Rebuilt" is counted from the lock files: crates that depend on a changed one. It is an upper bound for workspaces whose other crates are already built; no times are given because none were measured.

| # | Command | Rebuilt |
| --- | --- | --- |
| 1 | `sh "$T/cargo-gate.sh" a-manifest test --lib --no-fail-fast --manifest-path 🧰️framework/Cargo.toml -p semio-framework-manifest-actions` | 1 |
| 2 | `sh "$T/cargo-gate.sh" a-port test --lib --no-fail-fast --manifest-path Cargo.toml -p semio-os-store-backbone` | 1 |
| 3 | `sh "$T/cargo-gate.sh" a-route test --lib --no-fail-fast --manifest-path 'R/Cargo.toml' -p semio-s-artifact-stdio-pdf-pdf17-natural-route-tests -- natural_file_route natural_source_route media_route_opens --nocapture` | 254 of 765 |
| 4 | `sh "$T/cargo-gate.sh" a-rest test --lib --no-fail-fast --manifest-path 'R/Cargo.toml' -p semio-s-artifact-stdio-pdf-pdf17-save-route-tests -p semio-s-artifact-stdio-pdf-mut-family-11 -- component::controlled registered_pdf_over_the_output_ceiling` | few beyond 3 |

- Steps 1 and 2 belong to two other workspaces (framework and root). They need 230 and 231 repository crates; only one changes, but whether the others are already built there is not known. If they are not, run step 3 first and look at the free disk before 1 and 2.
- Step 3 is the real compile check. Cargo builds from the bottom up, so an error in a small crate stops it early. A separate `cargo check` is left out on purpose: it would store a second set of files for every crate.
- No new feature or profile is used. The build folder in use holds 24 GB now. Watch the free space during step 3; builds refuse below 8 GiB.
- Step 2 runs the port law, which now lives in `semio-os-store-backbone` instead of the root workspace (813 crates).
- **Not in the list:** `semio-plugin` tests of the root workspace and the native hosts. They compile about 170 crates again in a separate target and need more disk than is free. They have to run once before a release.

TypeScript, no Rust: `bun test` on `🔸️open-document/⏳️archive-wait` (5 pass on copies), the host suites (107 pass, 1 known failure), the `ts-typecheck` run. The generated manifest types need `repo run @semio-tech/framework-rs:generate`, which compiles; compare its output with the patch.

## Expected result
All tests pass except `natural_file_route_exports_images_to_the_recorded_bytes`, until its bytes are recorded. `media_route_opens_a_pdf_under_every_small_turn_fuel` must now pass for every fuel; if it stalls below 192, another flat price exists.
