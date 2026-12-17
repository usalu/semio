# Overlay Volume EACCES and Directory Partition Capacity Faults

## 1. g1-m20: overlay volume unavailable (EACCES on `.fseventsd/no_log`)
- Root cause: `landEnsureOverlayVolumeV1` (checkout-snapshot/volume) took the `mark` step on an already mounted `~/.lv` that lacked `no_log`. `landOverlayVolumeMarkV1` threw on `mkdir/write .fseventsd/no_log` because macOS owns `.fseventsd` as root on a mounted volume. The throw ended in the catch, printed the notice and returned `undefined`, so overlays fell back to the boot volume.
- Fix: `landOverlayVolumeMarkV1` writes each marker on its own and returns the markers it could not write instead of throwing. The `mark` step skips the detach and remount when any marker failed, and returns the mount when the identity file exists. A volume that only lacks the event-log marker stays in use, with no notice.
- Test: an unwritable `.fseventsd` leaves the volume in use, with no remount and no notice. The test is skipped as root and on Windows.

## 2. g1-m05: Directory partition capacity exceeded
- Source: `createNativeDirectoryMeterV1` gate (storage/directory). It refuses whenever the measured tree exceeds the partition `maximumPhysicalBytes`, even for a zero-byte `recheck` or `commit`. The Windows compiler lifetime runs `store.recheck()` (tooling partition) in both its consumer and its final recheck, so both fail with the same refusal.
- Capacity is not a hardcoded constant. It comes from `budget/policy.json`:
  - `tools`: 8 GiB, host share 10%, need 6 GiB on win32.
  - `leases`: 64 MiB.
  - An existing image keeps the size in its receipt.
- No worker log was available, so the exact partition is an inference. The tooling partition is the likely one, because the portable MSVC tree is about 1.5 GB output plus 0.4 GB payload, staged and then published.
- Fix: `withWindowsCompilerLifetimeV1` no longer fails a finished compile when the only failure is the full-partition refusal (`space:true, probe:EDQUOT`) on the final recheck or a retained check. It prints one bilingual warning and returns the result. Any other recheck failure stays fatal. The new helper is `windowsCompilerCapacityOnlyV1`.
- Lease-store capacity overflow already retires idle state and retries (`leaseStoreFullV1`, lease store relief).
- Policy raise (not done): raising tools to 16 GiB and win32 need to 10 GiB ripples through budget fixtures and tests that pin 8 GiB. Existing images only change after an explicit reset. I tried it and reverted. Recommended follow-up as its own ticket, together with `repo cache` reset on g1-m05.
- Note: after the swallowed refusal the issued control is closed (first failure), so only the finished compile is saved.

## Verification
- `repo test-file` on the volume tests: 14 pass.
- Windows compiler tests: 7 existing pass. The new test's first case passes. The second case was fixed to use a fresh control, but the rerun hit an unrelated half-written concurrent edit (`casVolumeImageV1` export missing).
- Budget tests: the 2 `image cap` failures are not from this change.
