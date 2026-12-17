# Offload path mapping and idle-fleet scheduling

Code root: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/` (abbreviated O/).

## 1. Path mapping (O/🗺️paths/🟦️.ts, `planOffloadV1`)

- Working directory no `--remap-path-prefix` covers: no longer declined. The plan uses the stable root `virtual.stableWorking` (`/semio/work`) as `SEMIO_CWD_NAME`, so the worker's rustc records that name, identical for every checkout.
- Module directory (shipped ancestor above the manifest) no remap covers: mapped to `virtual.stableModule` (`/semio/module`) instead of the requester's path.
- Environment variable (carried or read by `env!`) whose value is a path inside the shipped package and exists in the shipped files: carried as `SEMIO_REL_<name>` (virtual path) and listed in `SEMIO_ABSOLUTE`, like `CARGO_MANIFEST_DIR`. Other values that contain the working directory stay declined (`unmapped-path.environment`).
- Cargo home, rustup toolchain, target and cache-image directories appear only as absolute `--remap-path-prefix` sources (dropped, replaced by the virtual roots) or as `-L`/`--extern` dirs (already mapped to `.semio-offload/d|x|n`). Not changed.
- Outputs: the worker answer is translated back with the existing `mappings` (`offloadRealTextV1`); the stable names are never present in the translated files, and the `path-dependent-output` check still guards against requester paths in outputs.
- Counter: every mapped path is counted as `path-mapped` plus `path-mapped.<module-dir|working-dir|environment>` (`fleet status --section=offload`, metrics `exec.decline.path-mapped*`). The existing `unmapped-path.<class>` and prefix counters rank what still declines.
- Still declined (classified `argument`, `outside-manifest`, `manifest`): `--target x.json`, `-o`, `--sysroot`, `--emit-dep-info`, `--emit=kind=path`, absolute non-system arguments, source outside `CARGO_MANIFEST_DIR` with shallow depth, wrong `CARGO_MANIFEST_PATH`, dependency files outside the working directory. These need output-file collection for `-o`/`--emit` or toolchain identity for `--sysroot`; the class counters now show which dominates.

## 2. not-portable

The path-only causes (module/working directory) moved from `unmapped-path` to mapped. The `not-portable` producers (`-L`/`link-arg` host paths, unknown SDK or linker, shipped tool without file, too many outputs) are not path dependent in the sense of this change and are unchanged; SDK mismatch needs the SDK in the toolchain key (other owner).

## 3. Scheduling (O/🚦️admission/🟦️.ts, policy `limits.fleetIdleOverheadPercent`)

`local-slot.fleet-idle` counted units that were below the measured round trip overhead while a worker idled. New policy `fleetIdleOverheadPercent` (default 40, schema `🧬️schema/🔣️.json`): while an idle fleet machine exists, a unit is worth a trip when `cost * max(1,load per core) >= overhead * percent / 100`. The base stays the measured overhead (`readOffloadOverheadV1`, EWMA of real round trips); only the bar for an idle fleet is the authored percent (100 restores the old rule, 0 offloads every measured unit). Unmeasured units still compile first locally to learn their cost; cheap units under the lowered bar keep the local slot. The gate takes optional `worthWhenIdle`; callers in `⚡️caching/🦀️cargo/🗃️unit-cache/📜️core.ts` and `📜️script.ts` pass it.
The value 40 is a starting point: compare `reasons.local-slot.fleet-idle` and `out` before and after, and the measured overhead, then tune.

## 4. Tests

- `O/🧪️tests/🟦️.ts`: stable working/module roots equal in two checkouts, environment path mapping, and a third-party check: rustc with `--remap-path-prefix=<dir>=/semio/work` gives identical metadata in two directories without either directory.
- `O/🧪️tests/🚪️gate/🔣️.json` + `🐍️.py`: gate rows and worth rows for the idle bar, checked against the independent python model (also over the combinatorial rows).
- `O/🧠️verdicts/🧪️tests/🟦️.ts` adjusted to a decline that remains.
- Verification ran with `bun test` directly: `repo test-file` failed on this host (bazel not provisioned, cache health 503). Pre-existing unrelated failures: the overhead estimate EWMA test (time decay 9999.9985) and the broker preview ajv strict test.
