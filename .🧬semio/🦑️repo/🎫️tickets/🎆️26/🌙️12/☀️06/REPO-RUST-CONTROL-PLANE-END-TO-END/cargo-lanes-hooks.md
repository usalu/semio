# Cargo lanes: the hooks the session needs

The Launcher-lanes work exposes small public APIs under `semio_framework_repo_cargo_native` (`🛤️native`). The Launcher-capture agent owns `⌨️command/🦀️cargo/🛤️session/🦀️.rs`; this page lists the exact calls it makes, in the order the TypeScript launcher (`🚪️launcher/🟦️.ts`) makes them. Every effect is a port; the session supplies the real one. Everything is synchronous and thread-safe; cancellation is a `&dyn Fn() -> bool` probe.

Order of one `repo cargo` command in a shared lane:

1. `lock::ensure` (before Cargo reads the lock)
2. `generated_sources::prepare` (before Cargo reads generated outputs)
3. `image_shards::require_host_above_critical` (before a lane is born or an image grows), with the snapshot recovery world
4. `lanes::retention::with_lane_retention` around
5. `seeded_lane::with_seeded_lane` around
6. `image_shards::retry_lane_growth` + `retry_when_full` around the compile, and `image_shards::run_pass_attempts` around each pass

## 1. Lock ensure (`🔒️lock`)

```rust
use semio_framework_repo_cargo_native::lock::{self, ProcessPort, Request};

let port = ProcessPort { program: &cargo, prefix: &prefix, cwd: &workspace_root, environment: &env,
                         lease_directory: &lease_directory, cancelled: &cancelled, sink: &report };
match lock::ensure(&Request { workspace_root: &workspace_root, manifest: &manifest, receipt_directory: Some(&receipts),
                              offline, force, immutable }, &port) {
    Ok(outcome) => report(outcome.name()),                    // "current" | "refreshed"
    Err(lock::Failure::Refused(refused)) => /* refused.en / refused.de / refused.diagnostic */,
    Err(lock::Failure::Cancelled) => /* end cancelled */,
}
```

`ProcessPort` runs the caller's Cargo (`program` + `prefix`), takes the per-workspace try-lease from `lease_directory` through `lanes::try_claim`, and pauses with the cancellation probe. A test may pass any `lock::Port`.

## 2. Generated sources (`🏭️generated-sources`)

```rust
use semio_framework_repo_cargo_native::generated_sources::{self, ProcessRunner};

let contracts = generated_sources::read_contracts(&workspace_root)?;   // once per command
let ran = generated_sources::prepare(&workspace_root, &manifest, &env, bun_runtime.as_deref(),
              Some(&contracts), &ProcessRunner { cancelled: &cancelled }, &cancelled)?;
```

`prepare` is a no-op below a task (`SEMIO_TASK_PROJECT` set). It refuses with both texts when a producer is missing the admitted Bun runtime (`runtime: None`). The Rust manifest-closure port it needs lives in this module (`closure_directories`).

## 3. Critical host free space and the source-snapshot recovery (`🖼️image-shards`)

```rust
use semio_framework_repo_cargo_native::image_shards::{self, SnapshotRecovery, SnapshotWorld};

// The session implements SnapshotWorld over its own control: collect_after_out_of_space (the unit cache
// collection + its line), check (cancellation), host_free (statfs of the cache root volume), partition
// (image_shards::partition_of(&space_root)), quiet_milliseconds (the `source-snapshots` area of the cache
// ledger), prune (snapshotPruneBackingV1; TS-only today, see gaps).
let free = image_shards::require_host_above_critical(&store_root_text, &mut SnapshotRecovery(world))?;
```

An `Err(HostCritical)` displays both texts and carries `free_bytes`; the session ends the command with the `ENOSPC` family (`image_shards::HostCritical`).

## 4. Lane retention (`🛤️lanes::retention`)

Around the body that runs Cargo in a lane, replacing the TS `withLaneRetentionV1`:

```rust
use semio_framework_repo_cargo_native::lanes::retention::{self, Failure};

let outcome = retention::with_lane_retention(&lane_paths.target, &lane_paths.build, &lane_id, &shared_build,
        &mut report, || release_lane(), || run_cargo_in_lane());      // body: Result<T, E>
match outcome {
    Ok(value) => value,
    Err(Failure::Body(error)) => error,                // the body failed; receipts were still retained
    Err(Failure::Retention(io)) => /* conflicting receipts: show io */,
    Err(Failure::Both(error, io)) => /* join both as the TS AggregateError */,
}
```

`with_lane_retention` records the destination marker (`lane.ledger`) before the body, publishes the receipts after it (also when the body failed), then releases the lane. A ledger without a recorded destination is refused before the body runs. Callers that release lanes elsewhere (the pool, the cleaner) call `retention::retain_lane_outputs(&lane_build, &shared_build, &lane_id, &mut report)` directly and read the returned `Summary { published, same, conflicts, refused, bytes }`. `retention::lane_build_directory_owned`, `compiler_origin_owned`, `ledger_unresolved` and `read_destination` are the pure checks the pool and the cleaner use.

`lanes::target_namespace` was corrected to hash `{"version","build","target"}` in the TypeScript key order; native and TypeScript lanes now share one pool (`t-ce555540` for the pinned vector).

## 5. Seeded lane (`🌱️seeded-lane`)

```rust
use semio_framework_repo_cargo_native::seeded_lane::{self as seeded, Graph, LaneInput};

let graph: Graph = serde_json::from_value(unit_graph_json)?;      // {workspaceRoot, units:[{provenance, manifest,
                                                                  //  packageName, packageVersion, name, kind,
                                                                  //  operation, platform, features, profileDigest, compiler}]}
let code = seeded::with_seeded_lane(&LaneInput { cache_root: &cache_root, lane_root: &lane_paths.root, lane: &lane_id,
        graph: &graph, fleet: fleet.as_deref(), cas: &cas, language: "en" /* or "de" */, report: &report,
        cancelled: &cancelled, cold, now: &|| lanes::now_ms() },
    || run_cargo_in_lane() /* i32 exit code */, |code| *code == 0);
```

Ports the session supplies: `seeded::Fleet` (the remote-cache client: `usable`, `upload`, `state`, `slot_keys`, `get_result`, `get_blob`, `store_blob`, `store_result` and `obtain_manifest`, which takes the unit manifest of a slot into the local manifest store and answers whether it came from the fleet) and `seeded::Cas` (`has`, `read` of the local object store). `fleet: None` is the off tier. Compiler wrappers that read the lane seed wrap their client with `seeded::SeededFleet { inner, lane_root, cas }` and call `seeded::record_slot(Some(&lane_root), &slot)` for every unit slot they look up. `cold` is true for a new lane or a lane reused for other crates (only then the closure is prefetched).

The body runs between prefetch and publication; a panicking body still publishes nothing, removes the seed and rethrows. The seed never fails the run.

## 6. Full image recovery (`🖼️image-shards`)

The retry ring of the launcher (`retryCargoLaneGrowthV1(attempts, retryAfterOutOfSpaceV1, run)`):

```rust
use semio_framework_repo_cargo_native::image_shards::{self as shards, Execution};

let result = shards::retry_lane_growth(shards::relief()["attempts"].as_i64().unwrap(),
    |run| shards::retry_when_full(|| run(), || collect_after_out_of_space(), || report_still_full(), None),
    |growth_remaining| run_cargo(growth_remaining));
```

`retry_when_full` needs `impl Execution` (`fn full(&self) -> bool`) on the command result. Inside the run, after a full lane:

```rust
let verdict = shards::lane_full_verdict(&shards::FullLane { platform, rule: &rule_json, capacity_bytes, used_bytes,
        peak_bytes, host_free_bytes, host_keep_bytes, budget_room_bytes })?;       // Grows{target_bytes} | Capped{reason}
shards::require_lane_growth(result.full, store_is_shared, fresh_lane, lane_present,
        if matches!(verdict, shards::LaneVerdict::Grows{..}) { "grows" } else { "capped" }, growth_remaining)?;
// Err(LaneGrowthRequired) is the retryable ENOSPC signal: retire the lane, grow its image, run again.
```

A writer that writes into an image (receipts, leases) uses the relief ring: implement `shards::ReliefPorts<E>` (image name, facts, reserve release, reclaim, sleep, say, check, retryable, `full`) and call `shards::retry_on_image_full(|| write(), &mut ports)`; it ends in `ReliefError::Full { facts, cause }` (both texts through `.message()`), `Cancelled` or the untouched foreign error. `shards::io_disk_full(&io_error)` and `shards::disk_full_text(&text)` decide "full".

Source-snapshot recovery is hook 3. The pass retry (`runCargoPassAttemptsV1`):

```rust
let outcome = shards::run_pass_attempts(
    |suffix, may_retry| compile_pass(suffix, may_retry),          // may_retry: Option<Rc<dyn Fn(&Drift) -> bool>>
    |outcome| source_drift_of(outcome),                           // Option<shards::Drift { path, expected, observed }>
    |drift, suffix| admit_graph(drift, suffix))?;                 // Result<(), E>
```

Shard layout, selection and the ledger for the cache partition (`shards::select`, `shards::layouts`, `shards::partition_of`, `shards::read_ledger`, `shards::fold`, `shards::append_event`, `shards::born_event`, `shards::aggregate`, `shards::admission`, `shards::path_budget`, `shards::lifecycle_command`) are pure or file-only; the hdiutil lifecycle itself is not run by this crate (see gaps).
