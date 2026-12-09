# Post-crash promotion failure (2026-12-06)

## Root causes (three independent defects, one symptom)
1. **The dependency image was not attached after the reboot.** `.cache/b/d/m` (mount point of `fixed.dmg`, the image behind `node_modules`) was empty, so `node_modules` was a dangling symlink. The capture then threw `Cannot find package '@semio-tech/process'`.
2. **The real error was masked.** On a failed capture the promoter swept the paths of the last receipt's tree with `syntaxRowsOfPathsV1`, which turned every ENOENT file into an empty file and reported `JSON Parse error: Unexpected EOF` for files that were deleted days ago (`📤️stream.json`, `📪️exit.json`, `📜️queue-read.json`). The files never existed on disk; the inventory was the old receipt.
3. **No fallback group.** Someone added the kernel `graph-pinned` on Dec 4, so the kernel set of `test`/`build`/utility commands changed. Group lookup was keyed by the exact kernel set; with the promotion blocked there was no group for the new set and the older group was ignored: `No coherent authenticated partition group is available`.

## Unblock (done with the system's own attach arguments)
`diskutil image attach --nobrowse --mountOptions owners --mountPoint .cache/b/d/m .cache/b/d/fixed.dmg` (the closed argument list of `nativeImageAttachArgumentsV1`). No state was deleted. Other fixed images (`c`, `g`, `l`, `n`, `o`, `p`, `r`, `t`) are also unattached after the reboot and attach on demand.

## Root fixes (sealed/promotion area)
- `📤️promotion`: `syntaxRowsOfPathsV1` skips ENOENT/ENOTDIR (a deletion); the capture error is now what the block record names. An empty JSON file (zero-length after a crash or a half-finished write) is "tree in flux": the capture loop waits and re-captures up to `captureAttempts`, and only then blocks with a bilingual row (`treeInFlux`).
- `🔀️partition/📌️retention`: `acquirePartitionGroupV1` falls back, in order, to the current group, earlier groups of the same kernels, then the best usable group of the same door that covers the kernels (or is a subset; the missing kernels are answered in `missing` and announced in en+de by the trampoline, key `partitionFallback`). A zero-length or corrupt `partition.sqlite` is set aside (`.corrupt-<ms>`) and rebuilt.
- `🧊️memo`: the source memo is flushed (`fsync`) before the rename; zero-length or torn memos were already "no memo".
- Texts: `🔣️.json` + `🧬️schema/🔣️.json` of sealed (`treeInFlux`, `partitionFallback`, en+de).

## Tests
- `🧪️tests/🔀️partition/🛟️fallback.ts`: covering fallback, degraded fallback with `missing`, no group for a foreign door, earlier-group fallback, corrupt store rebuilt.
- `🧪️tests/🗂️store/🌊️flux.ts`: listed-but-missing files are skipped, empty JSON is flux (bilingual), torn/empty memo is no memo, memo write leaves no temporary file.
- Existing `📌️retention.ts` and `🗂️store/🟦️.ts` still pass (26 tests).

## Zero-touch recovery after reboot or crash (the former open item)
- One shared function: `🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🖼️fixed-images/🟨️.mjs` (`attachFixedImagesV1`, node built-ins only, `.d.mts` typed). It lists `.cache/b/*/fixed.dmg` (dependency image `d` first), skips images that are already mounted, refuses an image whose inode differs from `image.json` or a mount directory that holds files, and attaches with the storage layer's own arguments (`diskutil image attach --nobrowse --mountOptions owners --mountPoint`). Idempotent; a failure is reported and never stops the caller. Notices are en+de.
- **Login/boot:** the LaunchAgent starts the boot shim, which starts `boot.mjs` (`🔁️replica/🥾️entry/🟨️.mjs`, version 8 to 9). `runBootV1` now imports the worktree's shared module and attaches every fixed image before it starts the daemon, in the same path that raises the fd limits (shim `ulimit`, plist `SoftResourceLimits`). The existing service-definition and code-digest reload paths deliver the new boot program to every machine.
- **Sealed door self-heal:** `🚦️trampoline` checks, before any promotion, whether `node_modules` is a dangling link (`danglingModulesV1`) and attaches only the dependency image `d` through the same function, reporting in en+de.
- **Linux and Windows:** nothing to attach. Mounted images exist only on macOS (`platform/🟦️.ts` throws unless `darwin` with the mounted-image backend); the other platforms keep the caches in plain directories, so the function returns an empty result there (tested), and the `.sh`/`.ps1` shims need no change.
- Tests: `🤝️shared-worktree/🖼️fixed-images/🧪️tests/🟦️.ts` (order, idempotence, failure in en+de, foreign image refused, other platforms no-op, dangling-link detection); entry and trampoline suites unchanged.

## Verdicts through `repo test-file` (launcher 1.1.0 first on PATH; the stale `~/.local/bin/repo` caused the earlier "Source binding" error)
- `🧪️tests/🔀️partition/🛟️fallback.ts`: 3 pass, 0 fail.
- `🧪️tests/🗂️store/🌊️flux.ts`: 3 pass, 0 fail.
- `🤝️shared-worktree/🖼️fixed-images/🧪️tests/🟦️.ts`: 4 pass, 0 fail.
- `🧪️tests/🚦️trampoline/🟦️.ts` (includes the self-heal import): 13 pass, 0 fail.
