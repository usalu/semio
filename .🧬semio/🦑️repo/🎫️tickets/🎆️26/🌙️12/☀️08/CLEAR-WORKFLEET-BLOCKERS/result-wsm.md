# Result WSM (wasm repair tickets)

## Done
- Only five open *-WASM-BUILD tickets exist under 🌙️12 (all in ☀️08); all five now check green on wasm32-wasip2.
- Fixed three crates, each missing an item for targets that are neither unix nor windows (wasm); added `#[cfg(not(any(unix, windows)))]` variants that report "unavailable" honestly (no shim):
  - semio-framework-repo-cache-status: `observe/anchor` `identity` and `single_file` return None (probe unavailable).
  - semio-framework-repo-launcher-workspaces: `same_file` is false; `prepare_parent` and `create_link` return `ErrorKind::Unsupported` (no resolver links on wasm).
  - semio-framework-replica-git: `heal` `probe_symlinks` `made = false`.
- BCF and DOCX test-oracle crates were already green (stale tickets).

## Verified by
`repo cargo --store=shared --configuration=prototype -- check --keep-going --lib --target wasm32-wasip2 --jobs 1 -p <crate>` rc=0 for the three framework crates (one run), and with `--manifest-path` for both oracles (rc=0). The target was present; no toolchain setup needed.

## Not done
Not run: the full 23-crate command of the framework tickets; native build/tests of the three edited crates (cfg additions affect only non-unix/non-windows).

closable:
- 26/12/08/REPAIR-SEMIO-FRAMEWORK-REPLICA-GIT-WASM-BUILD
- 26/12/08/REPAIR-SEMIO-FRAMEWORK-REPO-CACHE-STATUS-WASM-BUILD
- 26/12/08/REPAIR-SEMIO-FRAMEWORK-REPO-LAUNCHER-WORKSPACES-WASM-BUILD
- 26/12/08/REPAIR-SEMIO-S-ARTIFACT-STDIO-BCF-TEST-ORACLE-WASM-BUILD
- 26/12/08/REPAIR-SEMIO-S-ARTIFACT-STDIO-DOCX-TEST-ORACLE-WASM-BUILD
