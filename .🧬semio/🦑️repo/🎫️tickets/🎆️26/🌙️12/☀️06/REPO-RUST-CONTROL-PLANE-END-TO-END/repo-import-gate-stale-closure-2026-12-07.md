
## Native package binding (`repo cargo -p <package>`)

- Native Rust `repo cargo` now binds each `-p <package>` to the nested workspace that owns it, like the TS `cargoPackageManifestArgumentsV1`: `🚪️launcher/🎯️package-manifest/🦀️.rs`, called from `⌨️command/🦀️cargo/🦀️.rs`.
- Source of truth: the indexed owner data `📋️build-owners.json` (same source in TS and Rust). No `Cargo.toml` tree walk per call. Words stay unchanged for: explicit `--manifest-path`, package not named exactly once in the index, packages of different workspaces, packages of the root workspace, cwd outside the root.
- One shared fixture `🚪️launcher/🧪️tests/🎯️package-manifest/🔣️.json` (8 cases), run by TS (`repo test-file`: 9 pass, 0 fail) and Rust (`-p semio-framework-repo-cargo-request --lib`: 4 passed, 0 failed).
- Timing per call for `-p semio-s-artifact-raster-raster-model`:
  - before (workspace discovery): 90267 ms, 61664 ms, 62064 ms
  - after (owner index, TS): 11.5 ms, 5.7 ms, 4.4 ms
- TS-only discovery logic (`selectedCargoArguments`/`cargoRepositoryPackages` use) removed from the launcher; the TS launcher remains for inherited-snapshot and `--help` paths.
- `workspace is not defined` has not recurred since the promotions; `ui-styling-tokens:generate` passes now.
- Pending: `SEMIO_HOST_CAPACITY=off repo run repo-mcp:install` (bootstrap only) once cleared, promotion of the TS launcher change, then the raster check without `--manifest-path`.
- Logs kept in `T/🗑️generated/`.
