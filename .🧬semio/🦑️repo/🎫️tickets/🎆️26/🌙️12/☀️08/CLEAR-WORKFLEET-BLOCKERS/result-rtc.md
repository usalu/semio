# Result RTC: io-control-tests retirement copy quote vs fixture (12/12 03:xx, `date` 02:16 start)

## Decision: physical truth = copy-free, the fixture was stale
- `ControlledCore::next_demand` (`value/retirement/frontier/core`): an untouched original with `cold_bytes()` quotes `release_bytes` only (copy 0). The matching step (`step_original`, cold branch) calls `owner.cold_drop()` in place and reports `copied_items:1, released_bytes`, `copied_bytes` default 0. A pending `ControlledRetirement<Option<String>>` holding "abc" is cold (`String::retirement_cold_bytes` = capacity), so no memcpy, Vec growth or clone happens: the String is dropped where it lies. Quote (copy 0, release 3) equals the physical work.
- The only physical retirement copy left is the one header move of the `Option<T>` into the retirement frame that `retire_inputs` (io-control snapshot) charges (24 bytes = 3 native words). The old 720/808 priced the controlled-retirement birth (frame copy) that the cold path no longer performs. Git history in this shared tree is auto-commit snapshots, so the exact commit was not pinned; the code path above is conclusive.
- No quote change; callers (FEM/store cost laws) untouched.

## Done
- Fixtures updated consistently: `snapshot/tests/fixtures/encode-owner/json` `intermediateRetirementBytes` 720->24, 808->24; aggregates 747->51 (3+24+24), 859->75 (3+24+24+24); `cursor.json` `headerTransfers.intermediateRetirementBytes["8"]` 808->24 (third assertion 875->91 = 19+24+24+24).
- Independent derivation: new Python oracle `io/control/snapshot/tests/py` (unittest, stdlib only) computes the `Option<String>` header with `ctypes` (3 size_t words = 24 on 64-bit) and checks header, intermediate == one header move, aggregate formulas for both laws and the cursor transfer table. Passes (`python3 -I`).
- Three other failures in the same crate were NOT copy-quote issues: since `admission()` (11/27) refuses a frame whose release exceeds the grant, the tests that used `maximum_release_bytes=0` as the "refused retirement" lever were refused before running the operation (work 0, no owner parked). Lever replaced by `maximum_copy_bytes = size_of::<Option<Vec<String>>>() + 2*text.len() - 1`: admission passes, the operation spends its 6 bytes, the 24-byte header move of the retirement no longer fits, so retirement is refused after the operation as intended (3 sites in `io/control/tests/rs`).
- Dropped `close_native(grant)` with the tight grant in the encoder test (the harness rejects a finite stock below the 416-byte frame quote); the parked owner is still asserted and drained with the full grant.
- Replaced `owned_bytes()>before` / `allocations>calls` in `returned_snapshot_retirement_keeps_original_allocation_port_during_physical_drain` by equality (probe: before=after=31838, allocs 5=5): cold drain allocates nothing, and the per-close `owned_bytes == ledger` check still proves the port sees every change.

## Verified-by
- `repo cargo test -p semio-framework-io-control-tests`: 56/56 after the final edit, together with `-p semio-framework-value-retirement` (controlled-retirement 17/17, all targets pass), same run exit 0.
- Python oracle OK.

## Not done
- TS twin has no `retirementCopy` reader; nothing to sync. No runtime code changed, no INSTALL REQUEST.
