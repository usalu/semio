# Hub workspace manifest fix (2026-12-14)

## Cause
`semio-s-artifact-norm-din4108-rain-cases` and `-roof-cases` were never created: the workspace in `✏️s/🔌️plugins/📕️norm/🗿️artifacts/🧱️din4108` listed members `…/💧️part-3-moisture/🌧️rain` and `…/🏠️roof-cases` and workspace.dependencies for them, but neither directory exists, and no `RainCases` / `Din4108RoofCases` type exists anywhere (not in git HEAD either). The rain/roof entries are still owned by `Din4108PeriodCases` in `💧️part-3-moisture/📇️catalogue`. Hub loads the din4108 `checks` crate by path, so cargo failed on the missing manifests. It was an unfinished split by another session, not a move.

## Fix (stale references removed)
- din4108 `Cargo.toml`: removed the two members and the two `[workspace.dependencies.*-{rain,roof}-cases]` tables.
- `⚖️checks/📦️packages/🦀️rust/Cargo.toml`: removed the two dependencies.
- `⚖️checks/📚️design-cases/🦀️.rs`: removed the two `use` lines, the `entries.extend`, the vocabulary `.chain`, and the `new_document_case` / `evaluate` branches for them. Their entries are already served by `Din4108PeriodCases`.
- `🌎️hub/Cargo.lock`: `cargo update --workspace --offline` (minimal; adds 5 din4108 case crates, drops stale entries; `generate-lockfile` was tried first, rejected and restored because it repins everything).
- `🌎️hub/🧩️compositions/🪵️sourcing/Cargo.lock`: same command; the stale `semio-plugin-window-transient` edge is gone.
If the split is resumed, recreate the crates and their code together and re-add the references.

## Verification
- `repo limits --strict 🌎️hub/Cargo.toml`: pass (exit 0).
- `repo limits --strict 🌎️hub/🧩️compositions/🪵️sourcing/Cargo.toml`: pass (exit 0).
- `cargo metadata --locked --offline --filter-platform aarch64-apple-darwin` passes in both. Unfiltered `--locked --offline` fails only because other-platform crates (e.g. `android-activity`) are not in the offline cache; `--no-deps` also passes.

## Notes
- `repo cargo` fails with the "ledger format 9 / stale-binary-contract" error. Native fallback: `~/.cargo/bin/cargo` with `RUSTUP_TOOLCHAIN=nightly-2026-07-20`, `RUSTC=<toolchain>/bin/rustc`, `RUSTC_WRAPPER=` (the repo config points rustc at the launcher shim).
- Not compiled: `design-cases` edit is unchecked by rustc (no heavy build per brief). Backups: `/Users/ueli/t/hub-Cargo.lock.bak`, `/Users/ueli/t/src-Cargo.lock.bak`.
