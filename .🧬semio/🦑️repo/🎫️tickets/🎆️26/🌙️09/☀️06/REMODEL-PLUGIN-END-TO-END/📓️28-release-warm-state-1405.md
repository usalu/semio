# Warm state and capacity recheck, 14:05–14:07 UTC

Read-only `statvfs` sampled 13,441,179,648 bytes available on `/`, `/Volumes/SemioBuild/state`, and `/Volumes/SemioBuild/cut-state`. The repository capacity report's hard disk floor was 14,495,514,624 bytes, leaving a 1,054,334,976-byte shortfall at that sample. The governor reported hard pressure and its last GC cooling after a futile zero-byte result. Space and memory are live measurements, not reservations.

The warm state's own `repo leases status` showed PID 75761 holding the dependency build exclusive lease, six shared generation pins, and shared `b/d` and `b/o` images; PID 70678 held `b/t`. No `b/r` holder or waiters were reported at that observation. Process ancestry identifies PID 75761 as a child of the independently running `workspace:components ... describe nest --profile release --facet browser --snapshot-sources` job, not the Remodel browser-site CLI. The later memory admission sample was negative 626 MB headroom. No process or state was changed.

The compiler owner sets `SEMIO_UNIT_CACHE_ROOT` to `join(opened.root,"u")` inside the admitted compiler image. Its background collector intentionally propagates the actual `SEMIO_CAS_ROOT`; its own documentation warns a different store would make valid entries appear lost. Existing directories alone do not prove that the intended release and existing owner agree on the CAS binding, checkout invocation, lease namespace, case mode, or current receipt and capacity. No environment belonging to the other job was inspected and no release admission was attempted.

The supplied `cache-gc-above-image-floor-dry-1406.log` reports zero removable entries in completed plans, zero compiler lane and remote-execution removals, and nothing to give back from the listed products, tools and diagnostics images. Several categories were cut at bounded time shares, so this is not a full census; fleet-state scan counters do not establish eligible deletion. Named fleet checks were not repeated because no changed status evidence was observed.

## 14:19 UTC refresh

The shared APFS pool sampled 12,334,325,760 bytes free, 2,161,188,864 below the previously reported 14,495,514,624-byte hard floor. The warm-state lease query no longer listed the prior Nest dependency writer or its pins; it still listed the shared tools-image holder and no waiters, with −5,106 MB admission headroom. The Nest parent process remained alive, so the vanished lease does not establish that its overall job completed.

The all-worker readiness query still returned `store-unavailable`; fresh named checks reported m21 `stage-held` and m22 native-preflight degraded, each with expected binary identity unknown. No supported exact-source remote browser-site action with transferable candidate and core was established. No new sanctioned storage route or release admission was demonstrated. No build, cleanup or state mutation was performed.

## 14:27 UTC admission refresh

The shared APFS pool sampled 12,007,972,864 bytes free, 2,487,541,760 below the unchanged capacity report's 14,495,514,624-byte hard floor. The disk governor remained in hard pressure with GC cooling. Warm-state lease observation listed the shared tools image, no selected Rust/dependency writer or waiters, and −1,564 MB admission headroom. These are transient observations, not a reservation or proof the Nest parent exited.

Fleet-wide readiness still returned `store-unavailable`; fresh named m21 and m22 results remained `stage-held` and native-preflight degraded, respectively, with expected launcher identities unknown. No new authorized alternate volume, exact-source worker, or transferable candidate/core route was established. No build, cleanup, mount, or other state mutation was made.
