# repo-cli crate split (status: verdict reached, split not yet performed)

## Restored
- `⚡️caching/🔣️policy.json`: `semio-framework-repo-cli` library row back to 3145728 B / 192 files / 18500 lines; the 8 MiB / 512 / 32768 rows removed.
- Per-unit `maxSourceFiles` maximum back to 256 in `⚡️caching/🧬️schema/🔣️.json` and `🎟️admission/🧬️schema/🔣️.json`.
- Added a `kind: "test"` row with the same limits as the library row (3 MiB / 192 / 18500). Without any test row the test unit fell back to the default 32 files / 256 KiB. Remove it again if the split makes the test unit fit a smaller row.

## Verdicts
- `repo cargo --store=shared --configuration=prototype --parallelism=1 -- check -p semio-framework-repo-cli --tests`: success (74 min on an over-committed machine). It does not run the Source boundary on the test unit.
- `repo cargo --store=isolated --configuration=prototype -- test -p semio-framework-repo-cli lock_queue`: refused by the Source boundary. First without a test row (25 of 32 files, 978607 of 262144 bytes), then with the 3 MiB / 192 test row (161 of 192 files, 3703538 of 3145728 bytes, refused before the closure was fully read). So the split is required.

## Closure analysis
The crate folder is only ~45 files. The closure is ~131 `.rs` files (1.12 MB) plus ~141 files (3.73 MB) pulled by `include_str!`, mainly test fixtures and schemas: 272 files, ~4.85 MB, matching the earlier 257 / 4.77 MB. Per top-level module (bytes including data, files, `super::` coupling) from `🧭️repo-cli/🦀️.rs`:

| module | bytes | files | couples to |
|---|---|---|---|
| host_capacity (+host_profile, capacity_observation) | 1.53 MB (+0.16 MB) | 16 (+9) | repo_cli only |
| help | 0.88 MB | 8 | command_tree, entrypoint, version |
| fleet | 0.37 MB | 23 | scheduler |
| scheduler (holds lock_queue) | 0.32 MB | 20 | none |
| resident | 0.17 MB | 17 | none |
| lease_status | 0.15 MB | 10 | none |
| limits (+limits_inventory) | 0.22 MB | 18 | repo_cli |
| script_runtime, tools, version, entrypoint, session_store, build_queries | 0.04 to 0.35 MB each | | mutual `super::` coupling |

## Plan
First wave, all independent of the shared core (script_runtime, version, entrypoint):
1. `semio-framework-repo-cli-host-capacity`: host_profile, host_capacity, capacity_observation. Removes ~1.7 MB, ~25 files.
2. `semio-framework-repo-cli-scheduler`: scheduler plus fleet. Removes ~0.7 MB, ~43 files. The `lock_queue` test moves with it.
3. `semio-framework-repo-cli-resident` and `semio-framework-repo-cli-lease-status`. Removes ~0.32 MB, ~27 files.
Estimated result: ~2.4 MB and ~177 files, inside the 3 MiB / 192 row. Each new crate needs a workspace member, a Cargo.toml, a policy row (library and test) and a `package.metadata.semio` entry. The repo-cli lib then re-exports only what clients use (`pub use ... as ...`).

Not done: no crate was moved, because it is a multi-crate edit in a hot crate and each verification takes over an hour on this machine.
