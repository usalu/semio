# DWG foundation and interaction support restoration

The DWG Cargo workspace listed four missing members. This work restored the edit foundation and interaction-support members; the export and viewer packages are handled separately.

The foundation types and validation functions came from the Outcome and Arguments regions of the committed `🧭️edits/🦀️.rs` at HEAD. The six validation functions now have public visibility because they cross the new package boundary. The original geometry module remains in its existing source location. The Cargo dependencies match the foundation entry in the existing DWG lockfile.

The interaction-support package exposes the existing editor input, shapes, command-line and session modules. Its dependencies match the support entry in the lockfile. No source was fabricated.

The replica restore dry run found no recorded deleted paths for the subset. The native metadata baseline was blocked by the first missing manifest (run `20261226T175610829Z-15940-033283`). Full workspace metadata and compilation require the other missing members to be restored first.

With all four manifests restored, `repo cargo --store=shared --configuration=prototype -- metadata --offline --locked --no-deps --format-version 1 --manifest-path <DWG Cargo.toml>` passed (run `20261226T175818906Z-52483-9gtfu3`). Metadata does not establish compilation. A focused Cargo check was started for foundation and support.

Focused `repo cargo check --offline --locked` for foundation and support did not reach compilation. The repository gate reported 49 crates missing from the shared registry (first `ahash-0.8.12`) and Cargo reported that the DWG lockfile needs updating, which `--locked` forbids. No lockfile was edited. Metadata with `--no-deps` alone does not establish lock resolution or compilation.
