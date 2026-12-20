# Cache Reset Exclusive Admission Refusal

The inactive cache reset command now reports the existing localized cache admission refusal when native fixed-image maintenance returns `{acquired:false}`. That result comes from `NativeImageMaintenanceResultV1`. Its contract confirms no writer was acquired and supplies no lease identity, elapsed timeout or holder receipt. The reset uses the same `storage.quiescent-pre-pin-cache-storage-admission-required` refusal as the neighboring cache store owner, retaining exit status 1.

The reset rechecks the original control before translating this result. A genuine exception from the maintenance owner still propagates. The products producer pin retains its separate non-acquired return, and reservation checks still run only under admitted kernel writer custody. Failed admission still closes both the opened image and lease store without running reservations, capture or retirement. Persistent-state refusal, terminal ordering and protected-image handling are covered by the existing isolated profile suite.

## Evidence

- Repo run `20261220T160253883Z-12448-psy6ls` reproduced the fabricated lease error in the isolated exclusive-refusal case.
- Repo run `20261220T160309854Z-12797-uwsdxs` passed all 18 reset-owner profile tests and 95 assertions. The neutral corpus is checked with Ajv and a SQLite acceptance oracle. The negative case also checks the structured key, absence of lease fields, lack of mutation, and both owned closes.
- Repo run `20261220T160309856Z-12798-gxx1o6` passed all five timeout tests and 35 assertions. The previously filtered global census passed, as did the real cross-process timeout fixture.
- Repo run `20261220T160332398Z-13430-hl4bmc` passed the isolated derived-signal check with its SQLite oracle. The fixture runs a controlled local child, without reset or garbage collection.

Production changes were limited to the inactive reset caller. No live reset, garbage collection, native build or lease contract change was performed.
