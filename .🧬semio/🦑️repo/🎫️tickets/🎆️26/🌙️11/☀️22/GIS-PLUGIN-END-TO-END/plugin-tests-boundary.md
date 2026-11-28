# Plugin tests-05 source boundary

## Cause
`semio-plugin-tests-05` mounted the whole `plugin-runtime-plugin-builder-contract` test tree (about 218 KB) plus `job_close_fixture` (19 KB) unconditionally. The source closure was 271482 bytes against `maxSourceBytes = 262144`. The tests-NN crates are hand-declared (no generator); each carries its own `rust-source-boundary` in its Cargo.toml. The rule lives in `framework/.../process/artifacts/native-build/source/admission` (`source.boundary-exceeded`).

## Fix (no limit raised)
- New crate `semio-plugin-tests-05-4` (`companions/tests-05-4`) mounts the contract tree and `job_close_fixture` by `#[path]`. Estimated size about 238 KB, about 91% of the limit.
- `tests-05` keeps only `fixture_projection_retirement_tests` and `publication_window_owner`.
- Registered in root `Cargo.toml` members, `framework/Cargo.toml` members, `build-owners.json` and `Cargo.lock`. `dependencies.json` is generated and already lacks tests-05-3, so it was left alone.

## Other crates
Per-file-size estimates (unreliable, lower bounds): tests-03-2 about 162 KB, tests-04-2 about 157 KB, tests-17 about 145 KB, tests-06 about 144 KB, all 55-60% of the limit. Exact numbers need the admission progress lines of a finished run.

## Verification
`env -u SEMIO_REMOTE_CACHE_TOKEN -u SEMIO_REMOTE_CACHE_ENDPOINT SEMIO_OFFLOAD=distribute repo cargo --lang=en --store=shared --configuration=prototype -- check --manifest-path <root Cargo.toml> -j 4`

Status: NOT FINISHED. After over 60 minutes the run was still queued by the capacity gate (cargo-orchestration, swap crowded) and had not reached source admission. No exit code. Log: `GIS-PLUGIN-END-TO-END/🗑️generated/plugin-tests-boundary-check.log` (ends with an `exit N` line when done).
