# Cache image exec hang (macOS TCC), 2026-12-05

## Root cause
Disk image volumes mounted below `~/Documents` (a macOS privacy-protected folder) block exec of every non-platform program (hang at exec, 0% CPU). Images mounted at `/private/tmp/...`, `~/.l/<id>/...` or `~/Library/...` work. The mount point is fixed by `nativeImageRootV1(directory)=directory/m` (hardened, symlink-free identity checks in `🧱️fixed`), so the only clean lever is where `<checkout>/.cache` lives: the existing `SEMIO_MACHINE_STATE_DIRECTORY` mechanism.

## Code changes (all under `🧰️framework/🔨️modules/🏃️process/🏗️build/🏠️machine-state/` unless noted)
- `🧬️schema/🔣️.json`: `Protection` (protected folders, default state folder, probe budget) and bilingual `ProbeTexts`.
- `🟦️.ts`: `machineStateProtectedV1`, `machineStateDefaultDirectoryV1` (`~/Library/Caches/semio/state/<sha256(root)[:8]>`), `machineStateDeclareV1` (sets the env default for all children, never overrides), `machineStateProbeProgramV1`, `machineStateExecProbeV1` (spawns `bun --version`, settles in 8 s with an en/de `hung` diagnostic).
- `🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🚪️door/📜️script.ts`: declares the default state directory at door start and, when the state is still protected, runs the exec probe and exits 1 with the diagnostic instead of hanging.
- Tests: `🧪️tests/🛡️protection.test.ts` (6 pass, run with the boot bun outside the checkout cwd), language-agnostic fixture `🧪️tests/🧫️fixtures/protection.json`, independent oracle `🧪️tests/🐍️protection.py` (passes).
- Not done: the Rust launcher still looks for the runtime at `.cache/b/t/m` first (it falls back to the user cache bun); fleet Rust reads the env var only.

## Live host state (NOT fully migrated)
- Detached (force) all nested and top-level images that were under `~/Documents/semio/.cache/b`.
- Attached at `~/.l/3f08/m/<l>`: l, n, r, d, p, g (working, non-protected).
- `o`: detached, re-attach pending. `t`: wedged, see below.
- The machine state has NOT yet been moved to `~/Library/Caches/semio/state/3f08bbea` (images still sit in `.cache/b/<l>/`), so the code does not yet resolve the new mounts.

## Blocker
The `t` volume (disk10/disk11) cannot be released: five bun processes (5092 at ~825% CPU, 54900, 78701, 88365, 94205) are unkillable (`kill -9` has no effect, kernel state R/U), the volume is gone from `mount` yet returns "Resource busy", and `diskarbitrationd` spins at ~98% in U state. `diskutil eject/unmount/image attach` now hang, load average ~40. This needs a reboot (or root) to clear.

## Next steps after the wedge clears
1. `diskutil eject force disk10`; detach the six `~/.l/3f08/m/*` volumes.
2. `mv .cache/* ~/Library/Caches/semio/state/3f08bbea/` (b/t included) and attach each image at `<state>/b/<l>/m` with `diskutil image attach --nobrowse --mountOptions owners --mountPoint ...` (scripts: `cache-image-tcc-migrate-live*.sh`).
3. Verify `repo --version`, `repo capacity status`, a small `repo run`.

## Update 12:57 onwards: no-attach recovery
- **A directory backend exists** (`💾️storage/🔌️backends`: `directory-partition`, backing `fixed.dir`, all platforms incl. darwin). It is selected per run with `SEMIO_NATIVE_STORAGE_BACKEND=directory-partition` (also `..._REQUIRE`/`..._PREFER`); a directory that already holds `fixed.dmg` keeps the mounted-image backend, so only fresh directories (the new state directory) become plain directories. No new backend had to be written (task item 4 not needed).
- With `SEMIO_LANGUAGE=en SEMIO_NATIVE_STORAGE_BACKEND=directory-partition`: `repo --version` returns in about 2 s (bun 1.4.2 from the user cache); `repo capacity status` returns (about 3 min under load 40; shows the stale grants of the dead sessions, e.g. pid 5092).
- `repo run @semio-tech/repo-cli-go:test` was started in the background (log `/private/tmp/claude-501/run1.log`); it was still capturing the source snapshot at last check.
- The six images at `~/.l/3f08/m/{l,n,r,d,p,g}` were left mounted and unused: they hold the old caches, the new state directory starts fresh as plain directories. Cleanest later step after a reboot: re-attach them under the state directory as described above, or let caches rebuild.
- Remaining gap: the default is not yet automatic. To make a protected checkout fall back to `directory-partition` by itself, `machineStateDeclareV1` would also declare `SEMIO_NATIVE_STORAGE_BACKEND` when the exec probe or attach fails (not implemented yet).

## Update 13:30: automatic fallback, stale grants
- **Automatic fallback (no env var needed).** `machineStateFallbackV1` (machine-state `🟦️.ts`, texts `FallbackTexts` in the schema) sets `SEMIO_NATIVE_STORAGE_BACKEND=directory-partition` for fresh stores when the machine declared none and (a) the checkout lies in a protected folder, or (b) `machineStateAttachableV1` (`hdiutil info` within 8 s, macOS only) fails; prints an en/de notice to stderr. The door (`🚪️door/📜️script.ts`) calls both at start. A declaration is never overridden; existing directories keep the backend of their backing file. Tests: `🧪️tests/🛡️protection.test.ts` (8 pass). Cost: one `hdiutil info` per door start on macOS.
- **Stale grants.** The ledger already releases a grant when its pid is gone, reused, another boot, or its heartbeat file is older than `policy.wait.staleMilliseconds` (`isCurrentHostGrantV1`), and an idle grant is charged only its observed memory (pid 5092: 425 MB of 3510 MB). pid 5092 is not dead or silent: it is alive, spinning at ~825% CPU and heartbeating, so no liveness rule can release it; only killing it would, and the kernel refuses (stuck on the wedged `t` volume). A "no forward progress for N hours releases the grant" rule would need an idle-since field in the grant record; NOT implemented.
- **`repo run @semio-tech/repo-cli-go:test`.** Still in "Capturing a consistent source snapshot": the process (pid 4385, ~29 min, ~1% CPU) is walking `~/.l/3f08/s/main` directory by directory under load ~42 (diskarbitrationd and the runaway bun hogging the machine). It created `~/Library/Caches/semio/state/3f08bbea` (only `.metadata_never_index` so far); `t` and `o` are not provisioned yet.
