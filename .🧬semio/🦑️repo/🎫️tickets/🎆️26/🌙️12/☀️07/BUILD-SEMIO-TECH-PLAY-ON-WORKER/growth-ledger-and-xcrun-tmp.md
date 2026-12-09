# Growth ledger `InvalidData` and the xcrun cache error

Log: `🗑️generated/play-build-5.txt` (three `Capacity growth` lines at lines 17804, 17885, 17980; `xcrun` at 18009 to 18014).

## A. `Capacity growth: Admission(Ledger(Kind(InvalidData)))`

### Not the admission schema split

The error is not a regression of the split of `🎟️admission/🧬️schema/🔣️.json`. The growth worker (`repo --hold-capacity-growth-v1`, `🌡️host-capacity/🎫️gate/🚪️selection/growth.rs`, reached through `🏃️run/🦀️.rs` `run_capacity_worker`) never reads `ObservationV1`, `LearnedPeaksPolicyV1` or `Policy` keys of the admission document. `Admission(Ledger(..))` is `InheritedError::Admission(Error::Ledger(io::Error))` and it is produced only by `BorrowedAdmission::open` (`🎫️gate/📜️receipt/🤝️borrow/🦀️.rs`), which reads grant rows of the physical ledger. No `semio-build-scheduler` or `🚪️standalone.rs` code is on that path. The three failures are 15 s apart (the `refusedBackoffMilliseconds` of `🌱️growth/🟦️.ts`), every one fails immediately, and the build finished: the failure is deterministic for the parent grant, not transient.

### Cause

`BorrowedAdmission::open` answered a bare `ErrorKind::InvalidData` for eight different reasons; the one-word Debug text hid which. Of them, two are structural and match what the compile pool passes:

1. `borrowable_scope`: a parent grant that has `rebuildScope` or `rebuildScopeMode` other than the fixed native scope (`rebuildScope == id`, `fixed-retained`) is refused. Grants held by the TypeScript gate (`🎫️gate/🟦️.ts` line 641) of a retained or resizable run get a fresh random `rebuildScope`, so they are never the fixed native scope.
2. `resolve_plan`: a non-retained grant without an issued `plan` has no authority to borrow. The TypeScript writer (`offeredGrant`, line 525) never writes `plan`.

`openCargoJobPoolV1` (`📦️artifacts/🏗️native-build/🌱️growth/🟦️.ts`) hands the run's `SEMIO_HOST_CAPACITY_GRANT` and `SEMIO_HOST_CAPACITY_PLAN` to `holdPhysicalGrowthV1` unconditionally. The twin in `createGrantGrowthPortV1` (`🦑️repo/.../🌡️host-capacity/🟦️.ts`) removes both variables and pins the scoped parent first; the pool never did. So every growth request under a TypeScript-held parent was refused by the Rust worker and logged as `growth step failed`, and the compile stayed at the 1 granted core.

The exact `invalid()` site of the worker of that run cannot be proven from the log (the ledger of the worker machine is gone); the diagnostic below makes the next occurrence name it. The fix does not depend on which of the two structural reasons fired: both are "parent not borrowable".

### Fix (schema and code agree, no migration)

- `borrowable_parent(grant)` in `🤝️borrow/🦀️.rs` (exported from the ledger crate) is the one predicate: plain or fixed native scope, and an issued plan or a retained reservation. `open` and `resolve_plan` refuse with a self-describing English and German `refusal` text per reason (still `ErrorKind::InvalidData`), replacing the bare `invalid()` for: grant missing, scoped parent, owner not an ancestor, stale or changed owner, no plan authority.
- `growthParentBorrowableV1` in `🌱️growth-worker/🟦️.ts` is the TypeScript twin. `holdPhysicalGrowthV1` reads the parent row; when it is provably not borrowable it starts the worker without `SEMIO_HOST_CAPACITY_GRANT` and `SEMIO_HOST_CAPACITY_PLAN`, which `growth.rs` serves as an independent `unit-growth` supplemental booking in the machine queue, and attests it with that label. An unreadable parent row keeps the environment unchanged.
- One language-agnostic corpus, `🤝️borrow/🧪️tests/borrowable-parent.json`, is read by both implementations.

Left as is: the rebuild pin of the TypeScript port (`requestHostRebuildCapacityV1`, purpose `compiler-growth`) is not done by the pool; the independent booking is accounted by the machine queue like any other.

### Tests

See the result section at the end.

## B. `xcrun: couldn't create cache file '/var/folders/v6/...'`

### Cause

Not a `TMPDIR` of the build. Measured on this host (`xcrun --kill-cache` then a call):

- `xcrun` writes `xcrun_db-*` to `confstr(_CS_DARWIN_USER_TEMP_DIR)` of the calling user (`getconf DARWIN_USER_TEMP_DIR`, here `/var/folders/gd/...`) and ignores `TMPDIR`, `DARWIN_USER_TEMP_DIR`, `DARWIN_USER_CACHE_DIR`, `xcrun_nocache=1` (each tried; the file appeared in the `confstr` directory every time; `--no-cache` still refreshes it).
- Every shim (`/usr/bin/cc`, `/usr/bin/xcrun`) writes it, with or without `DEVELOPER_DIR` and `SDKROOT`. Only a direct `/Library/Developer/CommandLineTools/usr/bin/clang` does not.
- The `v6` directory does not exist on this host (`/var/folders` holds `gd` and `zz`), so it is the `confstr` directory of the worker's user context, and its write is denied there (a sandbox that allows only its own `TMPDIR`).

The build already owns its temp directory: `📦️artifacts/🏗️native-build/🟦️.ts` (line 393) sets `TMPDIR`, `TMP` and `TEMP` of the cargo child to `<storage root>/tmp`, checked by `requireNativeStoragePathV1`; `🧹️scratch` owns the other roots. No schema, ingress or environment-pass document sets `TMPDIR` to `/var/folders/...`; `passEnvironment` in the admission schema is `SEMIO_BUILD_PASS`.

### Effect and decision

Only warnings (`output of xcrun while finding MacOSX.sdk`, `linker stderr`): cargo printed `Finished` and the unit linked. Redirecting is impossible by environment. Bypassing the shims (explicit `SDKROOT` and a direct linker) would change the Cargo unit keys that `🍎️sdk-environment` normalizes on purpose (it removes `SDKROOT` so shell and launcher builds key the same). No code change was made for B; it needs a decision on that key contract. Worker-side remedy: let the sandbox write `$(getconf DARWIN_USER_TEMP_DIR)`, or run the build outside it.
