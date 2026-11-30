# Warden swap-free danger repair (2026-11-29)

Cause: `swapDepthHostWardenV1` counted the free-swap line (`swap-free`) unconditionally, so allocated swap pages the kernel keeps after a burst held the host at danger for hours with 5.7 GB available and a volume that can grow.

Law now: swap-free counts when the swap volume cannot grow by one more swap file above `swapDiskReserveMegabytes` (growth < file), else only when available memory is below the guard line (danger depth) or the resume line (guard depth; danger depth between guard and resume line degrades to guard). Matches swap-used / swap-share semantics.

Files (framework/modules/process/build/host-capacity/warden): `🟦️.ts` (freeDepth + docstring), `🧬️schema/🔣️.json` (trigger texts en/de, swapFileMegabytes description), `🧪️tests/🐍️.py` (oracle), `🧪️tests/🟦️.ts` (swap depth cases incl. live sample), `🧪️tests/🧫️fixtures/🔣️.json` (3 new decision cases, 2 adjusted), `🧪️tests/🧱️containment/🟦️.test.ts`.

Tests: all six warden test files pass via `repo test-file`. The mounted real-process test is timing-flaky under load (failed once unrelated, passed on rerun).

Live: the warden self-restarts when its sources change (new pid 13574 at 22:08); `repo capacity status` reports calm, no trigger. No manual restart needed.
