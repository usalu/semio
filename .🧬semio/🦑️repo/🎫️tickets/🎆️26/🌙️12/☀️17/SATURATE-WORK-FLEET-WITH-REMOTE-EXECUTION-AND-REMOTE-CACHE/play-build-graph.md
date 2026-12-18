# Play build graph and fleet offload

Project: `@semio-tech/semio-tech-play` in `🏢️semio-tech/🎡️play/`. Read-only mapping, no edits and no build run.

## Data gaps

- `repo show project`, the MCP `show_project` and `graph` queries all fail with `graph: the native read of the sealed generation was refused (storage-backend)`. The sealed graph could not be read, so task counts below come from `📋️project.json`, not the sealed graph. A fresh seal (`repo graph --graph-policy=fresh`) would fix this but writes cache state, so it was not run.
- `mcp__repo__plan_task` rejects `graph_policy`, and the `remote-cache status --json` flag is unknown to the CLI. Both were retried through the CLI or without the flag.
- Each failure triggered a hook suggesting `blocker_report`. Not filed: this task is read-only and limited to one report file.
- `repo cache status` (CLI) started background build-implementation work (a promotion in flight, `build:implementation-source`) and reported `boot-recovery:failed: Unsupported Native boot recovery target kind: images:phase:image-sweep`. Worth a look by the owner.

## 1. What "the build" is

- The `build` target (`📋️project.json`, `targets.build`) runs `repo ./🔨️modules/📦️site/📜️script.ts build`. It does not run the root `📜️script.ts`, which only routes `test`.
- Script: `🔨️modules/📦️site/📜️script.ts`, router with `build`, `map-tiles`, `bundle`, `pages`, `verify`, `export`, `accept-release-norms`. `build` calls `runBuildScript` from `🔨️modules/📦️site/🟦️.ts`.
- `🏗️builder/🌐️vite/🟦️.ts` is the Vite bundler used by the `bundle` step. `🏗️builder/` only holds `🌐️vite/`.
- Its own `dependsOn` is empty. Its `metadata.semio.release.prerequisites` are `workspace:deps-wasm`, `@semio-tech/s-dev-composition:generate`, `@semio-tech/assets:build`.
- `metadata.semio.release.jobs` declares 14 jobs: `stdio-catalog-definition`, `describe-tool`, `native-transpile`, `font-assets`, `fonts`, `support`, `canvas-runtime-assets`, `flow-wasm`, `surface-wasm`, `editor-wasm`, `graph-wasm`, `puzzle-wasm`, `map-tiles`, `bundle`. Each has a `workerProtocol` (`jobserver`, `reserved` or `exclusive`), `target` (`host` or `wasm32-unknown-unknown`) and `policies`.
- `build` does not need `prepare-prototype` or `activate-prototype`. Those belong to the dev/serve path: `serve` and `dev` depend on `activate-prototype`, and `activate-prototype` depends on `prepare-prototype`. Neither is a dependency of `build`.

## 2. Task graph and settings

Play project (from `project.json`): 26 targets, all `executor: repo:script`.

| Target | cache | dependsOn | Notes |
|---|---|---|---|
| `prepare-prototype` | true | 44, all `@semio-tech/framework-os-dev:prepare-*-react-prototype` | `prototype` configuration; deterministic |
| `activate-prototype` | true | 45 (`prepare-prototype` + 44 `framework-os-dev:activate-*`) | outputs `dist/♻️activation/prototype` |
| `test` | true | 0 | runs `repo ./📜️script.ts test` |
| `build` | false | 0 (plus 3 release prerequisites) | orchestrator, `executionSource: snapshot`, outputs `.🧾️store/build.json` |
| `accept-release-norms` | false | 4 | orchestrator |
| `dev`, `serve`, `serve-e2e`, `serve-forms-e2e`, `serve-standards-e2e`, `serve-changed`, `serve-standards` | false | 0-5 | continuous |
| others (`select`, `prepare-e2e`, `prepare-standards-e2e`, `release-export`, `release-verify`, `test-e2e*`, `test-release*`, `test-matrix-forms`, …) | false | 0-6 | |

Counts per project: 26 play targets. Cross-project edges come from `framework-os-dev` (44 for `prepare-prototype`, 45 for `activate-prototype`) and `@semio-tech/s-dev-composition`, `@semio-tech/assets`, `workspace` (for `build` prerequisites). The total transitive `build` task count cannot be given without the sealed graph.

## 3. Remote execution and remote cache

**Dispatch model.** Offload in `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/` only moves Cargo rustc units. In `🚀️offload/🟦️.ts` and `⚡️caching/🦀️cargo/🗃️unit-cache/📜️core.ts` (line 324), a unit is declined with `source-kind` unless its source ends in `.rs`, and with `crate-type` for unsupported crate types. Mode comes from `🚀️offload/📐️policy/🟦️.ts` (`never`, `distribute`, `finals`, `pin:<origin>`, with a `--offload` CLI flag).

**Consequence.** `repo:script` tasks are not offloadable. Neither is `build` as such. Only the Rust `cargo` units the build's native jobs run (`describe-tool`, `native-transpile`, `font-assets`, `fonts`, the wasm engines) can go to workers, and only through the `distribute`, `finals` or `pin` modes.

**Operation capabilities.** `🚀️offload/🛰️remote-operation/🧬️schema/🔣️.json` declares `policy.capabilities`: `graph`, `tools`, `doctor`, `leases`, `cache`, `typecheck`, `test`, `cargo`, `clean`, `process-matrix`. They are advertised to workers as platform properties `semio-operation=<name>` (see `📐️policy/🟦️.ts`, `REMOTE_OPERATION_PROPERTY_V1`).

**Live fleet** (`mcp__repo__remote_execution_status`): endpoint `http://192.168.178.70:8980`, scheduler `:8981`, instance `main`, gRPC reachable. 12 workers online, all `full` confinement and `network: denied`. Each advertises `graph`, `tools`, `doctor`, `leases`, `cache`, `typecheck`, `test`, `cargo` and `clean`. None advertises `process-matrix`. No `build` operation exists, and no `repo:script` capability is advertised. Three workers (`g1-m04`, `g1-m12`, `g1-m16`) were reported with `headroom: false`.

**Is `test` offloadable?** The `test` capability exists for repo's own catalogue operations (`test-file`, `typecheck`). Nothing I read shows that an arbitrary `repo:script` target such as play's `test` is dispatched to workers via this capability. Treat it as unproven.

**Remote cache.** `repo remote-cache status`: endpoint `http://192.168.178.70:6094`, instance `main`, access `read-write`, upload `true`, compression on, timeout 30 s, 3 retries. `SEMIO_REMOTE_CACHE_TOKEN` is not set in this shell (`present: false`). Probes returned 404 with reachable and authorized true. Server counters over 24 h: AC hits 10299, misses 140380, puts 16197; CAS hits 137285, misses 158905. CAS free space on the server is about 59 GiB (`freeBytes`); the local-store `maximumBytes` is 2.5 GiB. Build cache is `false`, so `build` never reads or writes the remote cache. `prepare-prototype`, `activate-prototype` and `test` are cache-eligible.

## 4. Recommended command

`build` is an orchestrator. Its Cargo units are the only offloadable parts.

```
env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT \
  repo --language=en run @semio-tech/semio-tech-play:build --offload=distribute
```

- `--offload=distribute` lets the Rust units of the native jobs use the 12-worker fleet. Use `finals` to limit it to primary linked units. `never` stays local.
- No remote-cache flag is needed: `build` has `cache: false`. Pass `--skip-remote-cache` only if remote cache is enabled for other tasks in the same run.
- `build`'s `metadata.semio.executionSource.kind` is `snapshot`, so it runs on an immutable source snapshot.
- The dashboard parameter `generation=fresh` (env `SEMIO_NATIVE_BUILD_GENERATION=fresh`) starts from a cold generation. Use only if retained native builds are suspect.
- MCP equivalent: `mcp__repo__run` with `target: "@semio-tech/semio-tech-play:build"`, `language: "en"`, optional `workers`, `parallel`, `snapshot`.

Not run in this task. The sealed-graph blocker above should be cleared before a real run, or the run may fail to plan.
