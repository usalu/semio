# Native Layout capacity preflight

## Active run

`repo run-record show 20261227T062230158Z-53829-17gzhs --json` remains `running` and identifies `publish-layout-release-component` with the pinned snapshot source `/Users/ueli/.l/3f08/c/fdfe09c3d889`. Its output shows the `components` / `build:source-admission` stage, 1,139 processed Cargo units, 200 reused, one active unit, and no component staged yet. This is still pre-link/post-link; no optimization or browser stage has begun.

The active Layout owner (PID 53872) holds the managed writer `/Users/ueli/.l/3f08/x/p-16c1dec9/m`, its unit-cache leases under `/m/u/...`, the source snapshot, compiler host-capacity, CPU slot, Cargo configuration and native image/storage mappings. These are active provenance/custody leases and must not be reclaimed.

## Floors and signal

`repo capacity status` reports the enforced machine admission floor as 2,457 MiB. The observed machine state was 4,817 MiB available (4,727 MiB in the guard line), with 3,432 MiB swap in use; the guard reports no trigger but a negative headroom relative to the aggregate reservations. The run’s compiler volume was reported by the owner at about 4,628 MiB free, down from 5,761 MiB. Historical pass-entry evidence in `20261227T061142967Z-94154-hq11wu` records the storage gate at 6,632 MiB: 4,584 MiB predicted need plus a 2,048 MiB reserve. The already-admitted-writer helper `nativeBuildStorageFloorV1` in the component-pass storage gate preserves that 2 GiB floor; compiled runtime may separately check the published stage-lane allocation. Current ~4.6 GiB free is therefore above the known 2 GiB reserve and requires no action unless the owner-specific stage-lane check refuses.

## Safe recovery/expansion

There is no safe disposable Layout output identified while PID 53872 owns the writer and source/managed artifact leases. Published guest cores and the approved baseline must remain. The supported expansion path is a new managed native image/volume admission through the repo capacity/runner owner, after the active writer retires; manually deleting files, unmounting `/Users/ueli/.l/3f08/x/p-16c1dec9/m`, or reclaiming its unit cache would violate active custody and provenance. The immediate safe action is to leave the run alone and let its current Warden admission decide the next phase.

No files, leases, caches, or volumes were modified.

## Reserve-shortfall recovery semantics

The exact recovery code is in `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🧩️component-pass/💾️storage-gate/🟦️.ts`:

* `nativeBuildStorageFloorV1(available, reserve, confirm)` only returns a reserve shortfall after re-confirming the physical free bytes. It does not delete outputs or grow a volume.
* `retryComponentBuildStorageV1` catches a `NativeBuildStorageShortfallV1`; a lane-specific shortfall retries with the returned `minimumLaneFreeBytes`. A backing shortfall calls the supplied `recoverBacking`, then retries. The high-level component closure supplies `recoverBacking: async () => false`, so it will not silently expand backing storage.
* The successful-unit ledger is created once per component closure (`retainedUnits`) and passed into each retry. The warm lane remains the default (`generation: "warm"`, `freshLane` is false unless explicitly selected), so completed unit outputs under `/Users/ueli/.l/3f08/x/p-16c1dec9/m/u` remain eligible for reuse after a settled retry; provenance still comes from the same source cut and lane receipt.
* `storageGateV1` charges each other running pass only for `predictedBytes - writtenBytes`, and `reclaimDemandV1` determines whether a finished pass may give up outputs while preserving the reserve. This is the supported recovery boundary; manual cache removal is not.

The parser in `🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🖨️describe/🧩️component-stage/🟦️.ts` accepts a positive integer `--minimum-lane-free <bytes>` and forwards it to `withRepositoryComponentLaneV1(... minimumFreeBytes)`. The precise owner invocation, matching the active run, is:

```text
repo ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🎛️commands/🚀️release/📜️script.ts components describe layout --profile release --facet browser --snapshot-root /Users/ueli/.l/3f08/c/fdfe09c3d889 --minimum-lane-free <bytes>
```

It must be issued only after the current writer settles. A larger fixed compiler lane is therefore a new managed owner admission with the same source snapshot and a requested minimum free-lane value; it is not an in-place resize or a reason to interrupt PID 53872. The current 3.7–3.9 GiB free remains above the 2,048 MiB reserve, so no recovery is warranted now.

## a048 release compiler mount recovery

Native a048 run `20261227T142503288Z-90682-x5nt0h` refused entry to `release-00-lean` at 6,655 MiB required versus 6,563 MiB available after retiring four stale component runs (632 MiB). The required amount consists of 4,607 MiB predicted growth and a 2,048 MiB reserve. The fixed 16,282 MiB funded compiler image could not grow in place. Subsequent read-only probes on `/Users/ueli/.l/3f08/x/p-16c1dec9/m` showed 6,498, 6,637 and 6,653 MiB free in `20261227T150811874Z-74194-iyeure`, `20261227T150927996Z-79072-uqlm8u` and `20261227T151109174Z-84880-gce96c`. Block counts move with concurrent live ownership. The coordinator started replacement native run `20261227T150945535Z-80307-rgspuy` after obtaining room.

The explicit `repo cache gc --area=unit-cache --dry-run --reclaim=<size>` route opens the actual mounted compiler image under its canonical shared lease and invokes the lock-aware Cargo collector. The same route also inspects `published`, `pinned` and `pinned-pair` on that mount, keeping two newest per owner/mode, entries younger than one hour, active readers and changed identities, and at most 16 retirements per call. Native unit GC, interrupted relayout leftovers and idle incremental stages have their own guards. Broad cache collection or compaction of another partition cannot guarantee capacity inside this fixed mount. Observed directories `t/p` (882 MiB), `t/r` (753 MiB), `u/l` (4,839 MiB) and `6d3390d7b4aeb20c3436` under each of `published` and `pinned` (~381 MiB each) are allocation observations. The latter may share physical bytes. No external cleanup was performed by this audit. [Scoped compiler collector](</Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/⌨️command/🟦️.ts:269>) [Guarded published output retirement](</Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/📤️published-outputs/🟦️.ts:54>)

`repo fleet run cargo carried --source=<source-dir-or-digest> --action=build --configuration=release --target=wasm32-wasip2 --packages=<crate> --output=<folder> <relative-Cargo-workspace>` admits out-of-tree content and returns digest-checked raw WASM. The ordinary `cargo build` operation uses the live replica cut. `--source` is closed to `cargo carried`; the retained-cut request is closed to Process Matrix. Neither path publishes the managed described browser Layout component, and the audited operation catalogue has no exact-cut remote `components describe` or authorized adoption of its returned raw WASM. Existing per-unit offload remains available within native components. [Carried command registration](</Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧳️carried-source/🧬️schema/🔣️.json>) [Exact operation admission](</Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts:107>)
