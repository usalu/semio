# Graph reads refused on g1-server (`storage-backend`), boot recovery target kind, graph service

Host: `semio-g1-server` (macOS, case-insensitive APFS, every published partition `b/{d,l,o,p,r,t}` is a `fixed.dir` directory partition). Time of the work: 2026-12-18 02:00 to 04:10.

## Result in one paragraph

The `storage-backend` refusal is fixed and proven live (new installed binary `691b1e63`, then `e94f0f4e`): `repo show project @semio-tech/semio-tech-play` now reads past the backend admission and stops one step later with `partition image graph is missing on this machine`. The two faults hidden behind it, the capacity gate (`host sample shape` rejection and the `uncovered pressure` panic), are fixed too, so `repo graph --graph-policy=fresh` is admitted, scans and builds the generation (5889 manifests, 7507 sources), and then cannot publish: the graph partition image `b/g` does not exist and nothing that can run on this host births it, because every TS opener first needs the `rust` compiler partition, which is the fold-safe directory refused with `21d6df69`. So the graph is still not sealed and the build task list (count per project) cannot be given yet. Boot recovery handles the `images` kind (`repo cache status` no longer reports `boot-recovery:failed`). The graph service no longer fails with `Closed physical compiler lock request required`; it now fails with `Case-sensitive host filesystem required for a directory partition (21d6df69)`, the compiler lane of `install-case-sensitive-partition.md`. The disk agent report `g1-server-disk-and-graph.md` did not exist when this was written.

## 1. Root causes

### 1.1 `graph: the native read of the sealed generation was refused (storage-backend)`

- `public_catalogue::checked_storage_backend` (graph crate, Rust) chose the physical reader from the host environment only (`select_environment`) and mapped only `directory-partition`: `"directory-partition" => Directory, _ => refuse`.
- The storage declaration (`native-build/storage/backends/schema`) lists `mounted-image` first, preferring `kernel-quota`. On macOS the default selection is therefore `mounted-image`, a backend the mapping did not know, so every graph query refused: `repo show project`, `repo graph`, `repo plan-task` and the MCP tools `show_project`, `graph`, `plan_task`. (`SEMIO_NATIVE_STORAGE_BACKEND=directory-partition` moved the failure one step on, which pinned the cause.)
- The owner of a partition is the backing it already holds (TS: `selectAnchoredNativeStorageBackendV1`). The Rust reader ignored the backing, and the cache status mapper (`cache-gc/status/tasks`) ignored the `Mounted` reader that the custody crate already implements (`GraphStoreBackend::Mounted`, worker request `mounted`).

### 1.2 The capacity gate rejected every sample (found while sealing)

`repo graph --graph-policy=fresh` ended with `Tool execution failed: InvalidObservation("host sample shape")`. The `Host` schema requires `attachedImages` (integer or null); the Rust sampler (`host-capacity/sampling/🦀️.rs`) did not emit it, so no command that needs a capacity grant could pass the gate. After that fix the gate panicked: `uncovered pressure` (`gate/selection/policy.rs:42`) reads `definitions.UncoveredPressure` of the warden schema, a definition that was never declared. The neutral gate cases (`gate/selection/tests/🔣️.json`: "uncovered warning holds a native Cargo request" and the following rows) pin it as `["warn","critical"]`.

### 1.3 `boot-recovery:failed: Unsupported Native boot recovery target kind: images`

`healNativeLeakedImagesV1` (heal) builds a target of kind `images`, but `createNativeBootFsPortV1` (act), observe and plan had lost the family `leaked-image` and the action `detach-image`; the previous commit even pinned the failure in `tests/heal/failure-phase.json` (`supported:false`). Another agent landed the complete target (observe, plan, act, corpus, `heal/image-decisions.json`) in parallel while this task ran and overwrote my parallel version of the same files; the final state is theirs. My contribution that survives: the pinned failure row is now `supported:true` with the roster's own message.

### 1.4 Graph sidecar role: `Closed physical compiler lock request required`

`PhysicalLockErrorV1("request")` is thrown by `tryLock(mode)` of the physical lock backend for a mode other than `shared` or `exclusive`. The backend gained the `mode` parameter while a promoted snapshot still contained a caller of `tryLock()`: version skew between snapshots during the install, not a live-tree fault. In the live tree every caller passes a mode (grep: none left outside tickets), the `physical/tests` pin `tryLock("shared"|"exclusive")`. Observed after the consistent install: `repo service host start` no longer prints it; it prints `Case-sensitive host filesystem required for a directory partition` (21d6df69, fault log `.cache/f/faults/21d6df69.log`, frame `compiler/🟦️.ts:106`, called through the partition opener `budget/opening/🟦️.ts:430`).

### 1.5 Why the graph still cannot be published

- `native_graph.rs` publishes only into an existing graph store (`write_existing_repository_graph`); the partition image `b/g` (`fixed.*` plus `image.json`) must already be born. On this host `b/g` holds only the orphaned `native/` tree of the 21:00 seal (generation 0, 5749 projects), no anchor, no image: `graph custody store refused the publication: ImageMissing("graph")`.
- The birth of `g` runs through the TS opener (`withRepositoryCacheStoreV1(workspace,"graph",...)`), reached by the graph service and by `repo run`. Both fail on this host with 21d6df69 because the compiler `rust` partition (`b/r`, fold-safe directory, born 04:11 on 2026-12-17) is refused; `repo test-rust` shows the same wall (`Compiler partition custody refused: Unavailable(Identity)`). `repo doctor --only=storage` additionally reports `darwinCompilerParent` with a receipt and no backing.
- Observation, not fixed: `repo graph --graph-policy=fresh` ended with exit code 0 although it printed `graph custody store refused the publication` (`native_graph.rs` `serve_fresh`/`with_seal`). A caller cannot tell that nothing was sealed.

## 2. Fixes (files, relative to the checkout)

Rust, graph read
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/💾️storage/🔌️backends/🧭️selection/🦀️.rs`: `observe_anchors` (backings of one partition, links not followed, a non regular backing refuses), `select_anchored` (port of `selectAnchoredNativeStorageBackendV1`, same neutral fixture), `select_anchored_environment`; `select_environment` now shares `selection_of`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph/🕰️generations/📖️documents/public_catalogue.rs`: `checked_storage_backend` observes the backing of the graph partition (directory taken from the authored `📦️budget/🔣️policy.json`, routed through machine state), selects with `select_anchored_environment`, and maps `mounted-image` to `GraphStoreBackend::Mounted` beside `directory-partition`. An unborn partition follows the host selection, an existing backing keeps its owner, an explicit backend never overrides the owner.
- `.../📖️documents/📦️packages/🦀️rust/Cargo.toml`: dependency on `semio-framework-process-machine-state`.
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📋️status/🎬️tasks/🦀️.rs`: `storage_backend` maps `mounted-image` to `Mounted`; its fixture test covers both backends.

Capacity gate
- `🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/📡️sampling/🦀️.rs`: `Counters.images`, host sample carries `attachedImages` (null where the platform does not count, as before; the darwin counter is not read from `hdiutil` in the gate path on purpose, a stalled `hdiutil` must not hold admission).
- `.../📡️sampling/📦️packages/🦀️rust/Cargo.toml`: dev-dependency on the capacity schema with `validation`.
- `.../🛡️warden/🧬️schema/🔣️.json`: `UncoveredPressure` (`["warn","critical"]`, bilingual description).
- `.../🧪️tests/📡️sampling/compressor.json`: the fixture the existing Rust sampler test already `include_str!`s but that was missing (the test did not compile).

Boot recovery
- `.../💾️storage/🌐️platform/🥾️boot/🩹️recovery/🧪️tests/🩺️heal/failure-phase.json`: `images` is supported; the other files of this feature belong to the parallel landing (section 1.3).

Workspace repair (not mine, but it blocked every Rust build)
- `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/👷️job/🎟️request/🏭️reserved/📦️packages/🦀️rust/{Cargo.toml,📋️project.json}` had been deleted at 02:27 while `🧰️framework/Cargo.toml` still lists the member, so `repo run repo-mcp:install` failed with `failed to load manifest for workspace member`. Restored byte for byte from HEAD. Whoever deleted them should confirm that the member stays.

## 3. Tests

- `…/backends/🧭️selection/🧪️tests/🦀️.rs`: `every_environment_row_selects_the_authored_backend` (the orphan `environment.json`, rewritten to the current contract: macOS default `mounted-image`, explicit and required capabilities, unknown preference), `every_anchored_row_equals_the_authored_expectation_of_the_neutral_fixture` (the same `anchored.json` the TS test `anchored.test.ts` replays against SQLite), `the_anchors_of_one_partition_decide_its_owner` (real files).
- `…/📖️documents/public_catalogue.rs`: `the_physical_reader_follows_the_backing_of_the_graph_partition` (temporary workspace: unborn partition follows the host, `fixed.dir`, `fixed.dmg`, explicit conflict, non regular backing).
- `…/🧪️tests/📡️sampling/🦀️.rs`: `every_physical_sample_satisfies_the_closed_host_schema` (real sample and a counter set validated against the `Host` schema).
- Existing gate cases (`warden_predicate_matches_the_neutral_cases`) cover `UncoveredPressure`.

Run state of these tests:
- TS and bun (pass): `repo test-file` of `heal/🟦️.ts` (7 pass, includes the real `hdiutil` sweep tests), `observed.test.ts`, `anchored.test.ts`, `scoped.test.ts`: 3 files passed, 0 failed.
- Rust unit tests (not run): `repo test-rust` cannot start a cargo test on this host (`Compiler partition custody refused: Unavailable(Identity)`, same wall as 1.5); the earlier binary panicked in `mounted/🦀️.rs` (`inventory time bound`, a schema/code skew of that snapshot). The non-test code of all Rust edits compiled in the full native install (installed generations `691b1e63`, `e94f0f4e`); the test modules did not compile on this host. Run `repo test-rust semio_framework_native_storage_backend_selection::tests semio_framework_capacity_sampling::sample_tests semio_framework_repo_graph_generation_reader::public_catalogue` on a worker with a case-sensitive lane (g1-m*) or after the compiler lane works here.

## 4. Verification on g1-server

| Check | Before | After (installed `e94f0f4e`) |
|---|---|---|
| `repo show project @semio-tech/semio-tech-play` | `refused (storage-backend)` | `refused (partition image graph is missing)`: storage admission passes |
| `repo graph --graph-policy=fresh` | `host sample shape` (exit 2) | admitted, scans and builds, refused at publication: `ImageMissing("graph")` |
| `repo cache status` | `boot-recovery:failed: Unsupported ... kind: images` | exit 0, no `boot-recovery:failed` |
| `repo service host start` | `Closed physical compiler lock request required` | `Case-sensitive host filesystem required for a directory partition` (21d6df69) |
| graph role running | no | no (blocked by 21d6df69) |
| sealed graph fresh | no (the 21:00 generation sits in the orphaned `b/g/native`) | no |

## 5. What is still needed (owner and command)

1. The graph partition must be born on g1-server. It needs the TS opener, which needs a usable compiler partition: finish the funded case-sensitive lane (`repo tools setup all` births `darwinCompilerParent`, then retire the fold-safe `b/r`, `install-case-sensitive-partition.md` open items 0 to 2; the reset still fails with `c420ba58` and the dependency store step stalls). Until then, option for the owner of the opener: let the graph partition (and every non-compiler store) open without admitting the compiler partition first.
2. Then `repo graph --graph-policy=fresh` publishes into the born `b/g` (a fresh partition follows the host selection, `mounted-image` here unless `SEMIO_NATIVE_STORAGE_BACKEND=directory-partition` is set for the host); `repo show project @semio-tech/semio-tech-play`, `repo plan-task @semio-tech/semio-tech-play:build` and `repo graph` then answer, and the service starts.
3. Make `repo graph --graph-policy=fresh` exit non zero when the publication is refused.

## 6. Task list of `@semio-tech/semio-tech-play:build` (count per project)

Not available: the sealed graph does not exist, so no transitive task list was computed, and a guess from `📋️project.json` would be wrong (the `build` target depends on three release prerequisites and `^build` edges that only the graph resolves). Static facts remain in `play-build-graph.md` section 2: 26 play targets, `build` is `cache:false`, prerequisites `workspace:deps-wasm`, `@semio-tech/s-dev-composition:generate`, `@semio-tech/assets:build`. Re-run `repo plan-task @semio-tech/semio-tech-play:build --language=en` once section 5 is done and append the counts here.
