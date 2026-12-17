# Dependency image sizing: why the store could not be restored (2026-12-16)

## Where 27826 MiB comes from
- Message `The "dependencies" cache image needs ...`: `ImageDoesNotFitHostErrorV1` in `.../💾️storage/🔒️enforcement/📦️budget/📐️elastic/🟦️.ts`, raised by `requireRepositoryPartitionFitsHostV1` (`📦️budget/🟦️.ts`) before an image is born.
- The number is `policy.partitions.dependencies.needBytes.darwin` (29177675776 B = 27826 MiB) in `📦️budget/🔣️policy.json`. It is not the old image's `filesystemBytes` by accident: the declared capacity is derived from it.
- `needBytes` is a law, not a guess: a test (`📦️budget/🧪️tests/🟦️.ts`, "the declared dependencies need leaves the store its install ...") proves it is the smallest capacity whose usable bytes, after the ledger's nested shares and work directories, hold `concurrentRequiredImageBytesV1` (the installed generations plus one building generation set).

## Why the "sparse, so only the physical need counts" premise does not hold on macOS
1. `nativeImageSparseAdmissionBytesV1` (`🏃️process/📦️artifacts/🏗️native-build/💾️storage/🍎️image/🪶️sparse/🟦️.ts`): `hdiutil resize` refuses any size beyond the free bytes of the host volume although the backing stays sparse. Birth needs free host bytes of `capacity + initialBytes` (second gate, message `nativeBuild.image-host-free-insufficient`: "needs 27.2 GiB free ... Free at least 7.3 GiB").
2. The install gate (`dependencies/🚦️concurrent`) refuses an image whose budget cannot hold the package cache, scratch space, installed generations and one building generation set: with a 17.1 GB image it refused with `declared dependencies image budget (16286 MiB) ... 22080 MiB needed`.

So the requirement is real on this host: an image that can run the install needs about 27.8 GiB of capacity and macOS wants that many bytes free at birth, although the finished store only occupies about 6 GiB.

## What I tried
- Added a schema-declared `physicalNeedBytes` (9 GiB) and a `birthHostFreePercent`, a birth check against the physical need, and a capacity cut to a share of the host free bytes, with tests.
- Verified end to end with a live promote of the source: the image was born at 16 GiB, then the install stopped at gate 2 above (store left partial, `.cache/b/d/fixed.dmg` 17148452864 B).
- Conclusion: such a rule only moves the failure from the birth check to the install gate and leaves a half installed image. I reverted all source, schema, policy and test edits. No source file of the repo is changed by this ticket step.

## Real fixes (need a decision)
- Free about 7.5 GiB on the host (items 7 and 8 of `DISK-USAGE-AUDIT-20261216.md`: `semio-repo` temp plans/seals about 3.4 GiB, `semio-walk-image-*` about 1.9 GiB, Codex cache 1.6 GiB, the Claude ShipIt cache 0.7 GiB; none of them is a store) and rerun the ensure, or
- Reduce the install requirement by design (for example one building generation set instead of concurrent sets, or a dependencies image that grows in place like the elastic roots) and re-derive `needBytes` through the existing law test. That is a policy change affecting concurrency, so it was not done unattended.
- Note for a growth design: the elastic roots separate `needBytes` (working set) from `maximumBytes` (image cap) but their births are also limited by `hdiutil` to the host free bytes, so they are only an answer together with in-place growth.

## Bootstrapping the live tool without the store (worked, for the next attempt)
- The live tool cannot load without `@semio-tech/*` workspace links and the launcher refuses with a registry handoff message once `node_modules` is not dangling. What worked: a temporary `node_modules` directory (`🗑️generated/claude-deps2/bootstrap/node_modules`) holding symlinks to all 134 workspace packages plus a copy of `@iarna/toml` from `.cache/b/t/m/downloads`, linked as the root `node_modules`, then calling bun directly: `SEMIO_WORKSPACE_ROOT=$PWD SEMIO_REPO_SEAL=promote bun 🧰️framework/.../🚪️door/📜️script.ts repo dependencies ensure --language=en` (promotes the source), then the same without `SEMIO_REPO_SEAL`, with the `lsof` shim in `PATH`. Bun is `.cache/b/t/m/bun/<sha>/bun`.
- Side effects: two sealed snapshots were promoted (the current source, captured with the temporary links, so third party packages such as `typescript` may show as absent until the store is back). The root `node_modules` link points to its original target again (`.cache/b/d/m/j/82816453106c24a5663a/node_modules`), which now holds a partial staging directory.

## State at the end
- The store is NOT restored; `node_modules` resolves to a directory without packages.
- `.cache/b/d` holds a 16 GiB image attached by a `diskimage` process with a partial install. It was born by this step and is too small for the install gate. Retire it while no command runs (`repo cache` reset of the dependencies partition) before the next attempt; I did not touch it because processes hold it.
- The three requested tests could not be run (`vitest` needs the store). Logs: `🗑️generated/claude-deps2/ensure-*.txt`.
