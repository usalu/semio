# Crate Repairs for the Native `repo` CLI Build

Verified with native cargo (no wrapper): `cargo check -p <crate> --lib --tests`; the CLI also with `--bins`. Items 1-4 and the CLI from the repo root workspace, item 5 from the `🧰️framework` workspace (the crate is not a member of the root workspace, so a root run resolves it as a plain dependency without dev-dependencies and reports a false `serde_json` error).

| # | Crate | Root cause | Fix |
|---|---|---|---|
| 1 | semio-framework-repo-mcp | `build-runner` called `build_surface::valid_plan` that never existed. | Added `valid_plan(encoded, context)` to `🔌️mcp/🏗️build-surface/🦀️.rs`: validates the `DryRunPlan` shape of the build report schema (roots, tasks with matching ids and targets, dependencies) and is false when cancelled. |
| 2 | semio-framework-repo-task-cache-status | `GraphStoreBackend` only has `Directory` after the image-stack removal, but the selector and its test still mapped `mounted-image`. | Removed both `Mounted` arms (`🎬️tasks/🦀️.rs`). The storage schema and selection fixture already refuse `mounted-image`. |
| 3 | semio-framework-repo-stage-lock | `short_base::select_parent` still carried the overlay-volume (hdiutil sparse image) parameter, `Volume`, `observe_volume`, `volume_switch`; the caller and the Rust test already used the 4-argument form. | Removed the volume placement from `🔨️modules/🏃️process/🏗️build/📸️checkout-snapshot/🏠️short-base/🦀️.rs` (the TS twin `💽️volume` and its Python oracle still exist and still model the volume; they need the same removal). |
| 4 | semio-framework-repo-dashboard-terminal-core | `ClientMsg::{Stop,Restart,Kill}` were replaced by the incarnation-guarded `ClientMsg::TaskAction`. | `📡️sessions/🦀️.rs` now builds the message with `SessionInfo::task_action(TaskAction::{Stop,Restart,Kill})`. |
| 5 | semio-framework-job-context-step | Dev-dependency `serde_json`/`testkit` features were already added by another agent; remaining blocker was the framework workspace: member `🌱️value/🛬️decode/♻️retirement/📦️packages/🦀️rust` had its manifest deleted (the directory is a `#[path]` module of `native-decoding`, not a crate), and someone had also added a dependency on it to the step manifest. | Removed the stale workspace member and the dangling dependency. |

## Further blockers found while checking `semio-framework-repo-cli`

- `📚️library/🏗️build/⌨️command/🦀️cargo/🛤️session` still used the deleted `native-image-attach` and `cargo-image-shards` crates. The store gate is now directory-only: `Host` has only `directory`, `require_at(partition, host, darwin, dedicated)` requires the published directory receipt on Darwin; lane image preparation dropped (`acquire_pooled_lane`); tests rewritten; fixture `unmounted-launch.json` replaced by `unpublished-launch.json`; the four image messages (`storeImageAbsent`, `storeMountNotEmpty`, `storeAttaching`, `storeAttachFailed`) removed from the native schema.
- `doctor/🔎️probes`: the extracted `💾️storage` module was never mounted and `partition_blocks_opening` (called by dependency admission) did not exist. Mounted the module, `partition` now uses `storage::row`, added `partition_blocks_opening`.
- `serve`: `journal::Record` fields were read through accessors by `serve` command and tests. Added accessors, fields private, direct field readers (`intent`, `logs`, `worker`) switched to accessors.
- `serve` supervisor tests: added `child_test_name()` and `Scratch` to the tests module; `run_journaled` calls pass the new `monitoring` argument (`None`).
- `entrypoint` test used `Operation::Metadata`; the operation is `Operation::Cargo { args, .. }`.
- `script-runtime`: `task_cache_status::selects` takes the environment (the status crate wants the inherited build tool); `fleet_archive::{acquire,install_download}` take the runtime stores and a slimmer `ArchiveRuntime`; `declared_registry` now returns `(DeclaredRegistry, Workspace)`.
- `installation::dispatch_installed` takes the executable (callers and tests already did); exposes `InstalledDispatch::for_executable`.

## Not done / follow-ups

- `semio-framework-repo-task-cache-status` still lists an `IMAGE` declaration (compiles, but is part of the image notion).
- TS `short-base` still imports `💽️volume`.
- `semio-framework-repo-cli` tests were only type-checked, not run.

## 2026-12-17 second round

Check: `cargo check -p semio-framework-repo-cli --lib --bins` now exits 0; `--tests` for the touched crates (repo-cli, dashboard-wire, task-cache-status, graph-generation-reader) also finishes clean.

- `semio-framework-value-native-decoding-retirement`: abandoned split (the decode crate already compiles `♻️retirement/🦀️.rs` as private module `retirement_loan`). The job-context-step manifest had re-gained the dependency (stale replica write). Removed that dependency line and deleted the standalone package manifest `🛬️decode/♻️retirement/📦️packages/🦀️rust/Cargo.toml`, matching the owner's note in `☀️07/BUILD-SEMIO-TECH-PLAY-ON-WORKER/native-decode-retirement-ownership-2026-12-17.md`. Consumers use the existing `native_decoding` reexport.
- `semio-framework-repo-task-cache-status`, `semio-framework-repo-graph-generation-reader`: sources already moved to `semio_framework_native_storage_backend_selection` (`SCHEMA_SOURCE`, `select_environment`, `platform_for_target`); both manifests lacked the dependency. Added it to each.
- `semio-framework-repo-mcp`, `-cache-status`, `-fleet-status-reader-context`, `-capacity-command`: the missing modules (`pressure_history`, `task_plan`, `structured_result`, `result_preview`, `remote_cache_status`, `fingerprint`, `build-result-code.json`) and `Session::dispatch_wire` were an in-flight feature of another agent; they landed in the replica while waiting. No edits from this round.
- `semio-framework-repo-dashboard-wire` (`🎛️dashboard/🌀️daemon/📼️replay/🦀️.rs`): let-chain in a 2021-edition crate; rewritten as a tuple `if let`.
- `fleet-status/⌨️command/🦀️.rs`: caller adapted to the new `readiness::read(store, requested, now_fn) -> Result<Vec<Blocker>, &str>` (pass `session_store::now` as fn, map `Err(reason)` to `emit(&[], Some(reason), ..)`).

## 2026-12-17 third round

Status: blocked, nothing created. The extraction is not a mechanical move, so completing it would mean inventing peer code.

Polled 13:32 to 13:55 (every 2 min, 12 polls). Nothing appeared.

### What is missing

- `semio-renderer-wgpu-raster-decode`: `🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🪣️pending-raster/🖼️decode/📦️packages/🦀️rust`. Used by scene-state (dep and dev-dep with `testkit`) and `✏️s/🧑‍💻dev/💡️services` and `✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services`.
- `semio-ui-wgpu-raster-index`: `🧰️framework/🔨️modules/🖱️ui/🎯️targets/🧊️wgpu/⚙️engine/🪟️surfaces/🚚️resource/📄️raster-sources/📦️packages/🦀️rust`. Used by the surfaces crate (added 12:32, with the `📄️raster-sources/🦀️.rs` and tests rewritten) and by scene-state. This blocks `🧰️framework/Cargo.toml`. It was not in the original report.
- `✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🚪️io/📝️text/📸️snapshot/🧵️writer/📦️packages/🦀️rust`. It is a member of the xml workspace, but the `🧵️writer` directory does not exist at all. Only the sibling `🧵️document-cursor` and `🧵️validation` exist, and the snapshot `🦀️.rs` was modified.

### Why the decode extraction cannot be finished from HEAD

- `🪣️pending-raster/🦀️.rs` went from 437 lines at HEAD to 822 in the working tree, last edited 12:32. It is a rewrite, not a split.
- It declares `#[path = "🪪️surface.rs"] mod surface_admission` and `#[path = "🪪️row.rs"] mod staged_row`. Both files are missing, and neither exists at HEAD or in `.cache/f/lost`. They define `RasterSurfaceAdmission`, `OwnedRasterAdmission`, `OwnedMountedRasterRow` and related items.
- It also declares `#[path = "🧪️tests/🦀️.rs"]`, which is missing too. The directory holds only `🦀️.rs`.
- It `use`s about 30 symbols from `semio_renderer_wgpu_raster_decode`. These include `PendingRasterQueue`, `RasterFifoSlots`, `ReadyRasterPages`, `CachedRaster` and `note_raster_upload_pressure`. They partly differ from HEAD's in-file definitions.
- The `testkit` feature and the new raster-decode APIs have no source anywhere in the tree.
- So `semio-renderer-wgpu-scene-state` cannot compile even with a decode crate. Reconstructing that crate from HEAD would produce a crate that disagrees with the peer's rewritten consumer.

### Consequences

- The root workspace does not resolve, so `repo` cannot be built on any machine from the replica.
- The root lock was not touched and `--locked` is unaffected.

### Needed from the owner

Re-sync or finish the 12:32 batch: the decode crate (Cargo.toml and sources), `🪪️surface.rs`, `🪪️row.rs`, the pending-raster tests, the raster-sources crate `📦️packages/🦀️rust`, and the xml `🧵️writer` crate. After that, run the verification commands from the task: repo-cli `cargo check`, scene-state `--lib --tests`, and `cargo metadata` to refresh the root lock.
