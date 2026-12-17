# Cargo lockfiles change only through an explicit lock operation

## Cause
`ensure` of the Cargo lock (Rust `semio_framework_repo_cargo_lock::ensure`, TypeScript `ensureCargoLockV1`) refreshed a stale lock (`cargo update --workspace`, duplicate-row repair) before every `repo cargo` compile, `refreshCargoLockBeforeAdmissionV1`, `healCargoMembershipV1`, the native build and unit-graph capture. Each machine's cargo re-serialised differently, so the replica published differing `Cargo.lock` puts.

## Policy (one place)
`🧰️framework/🔨️modules/🏃️process/🦀️cargo-workspace/🔒️lock/🧷️locked-arguments/`
- `🧬️schema/🔣️.json`: reading subcommands get `--locked` (before `--`; `--frozen` satisfies it), lock operations `update`/`generate-lockfile` stay unlocked, EN+DE `outOfDate` message naming the lock command `repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path <manifest>`.
- `🟦️.ts` (TypeScript) and `🦀️.rs` (Rust, mounted into the `repo-cargo-request` and `repo-cargo-lock` crates).
- Tests: `🧪️tests/vectors.json` (subcommand -> expected argv), `🐍️oracle.py`, `🟦️.test.ts`, `🔒️refusal.test.ts`; Rust unit tests in `🦀️.rs`.

## Call sites changed
- `🧰️tools/🏃️run/🟦️.ts`: `runToolV1`, `runToolSyncV1`, `startToolV1` seal every registered `cargo` run (also under `rustup run`). This covers the plugin generators/probes, manifest gate, repo process runner, watcher provisioning.
- Rust `repo tools exec` (`⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🦀️.rs` `prepare`): seals every native cargo launch, i.e. the `repo cargo` verb and MCP tool.
- Rust session `Machine::capture` (graph planning), native-build scheduler spawn, unit-graph capture.
- `ensureCargoLockV1` / `lock::ensure` (default): probe `update --locked`; a stale lock is refreshed by the minimal `cargo metadata --offline` and kept only when the sorted registry/git entries (name, version, source, checksum) are unchanged (`Policy.pathOnly`, vectors `path-only.json`, Python oracle); otherwise the lock is restored and refused with the EN+DE `registryChanged`/`outOfDate` message naming the explicit `repo cargo … -- update` command. The compile then runs `--locked`. `refresh` (full repair + update) is passed only by `refreshCargoLocksAfterDependencyEditV1` and the private staged snapshot lock.
- Rust hook `verify_lock` (was `ensure_mutable_lock`) runs with `refresh: false`.
- Explicit lock operation: `repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path <manifest>` (kind `lock`, never sealed). `repo dependencies lock` only refreshes the Bun lock.

## Not covered / follow-up
- `healCargoMembershipV1` still rewrites member lists in `Cargo.toml` (now without refreshing the lock).
- Tools that spawn cargo themselves (wasm-pack, trunk) are not argv-controlled.
- Test `🦀️cargo-workspace/🔒️lock/🧪️tests/🟦️.ts` cannot load: `🧫️fixtures/recovery.json` and `recovery.schema.json` are not in the tree (never committed).
- `lock-settle` test "only completed workspace settlements renew watchdog progress" fails on the snapshot; unrelated to the argv change (custom `ensure`).
- Rust tests could not run: the Cargo workspace is broken by a missing path crate (`🖱️ui/…/📄️raster-sources`) and the installed repo contract is stale.

## Lock refresh (one explicit operation, online, default CARGO_HOME, pinned toolchain)
Script `refresh-stale-locks.py`: per stale tracked lock, `cargo metadata` (no `--locked`), keep only when no registry/git entry changed. Result: 179 refreshed, 1 current, 1 unchanged, 1 restored (`✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757`: a registry entry would change), 5 broken by peers' in-flight moves and left untouched (root `.`, `✏️s/🧑‍💻dev/💡️services`, `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services`: missing `raster-decode` path crate; `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml`: missing workspace member; one more, see ticket output). `cargo metadata --locked` passes afterwards for `🌎️hub`, `✏️s` and the draw bridge; `🧰️framework` fails on a missing member of a peer.
