# Failed Run Receipt Repair

The shared store-receipt wrapper used by Nx, Bazel and semio checked receipts after a failed backend run and could run stale-receipt repairs without dependencies, even when the task or its prerequisites had not succeeded. Play runs paid for speculative graph replanning and could hide the original error behind a repair failure.

The wrapper now propagates the original backend error immediately, without receipt checks, restores or repairs. After a successful backend run it retains the existing receipt restoration, uncached repair and final verification. The wrapper receives no reliable per-task result tree, so failure is handled at the whole-run boundary.

The language-neutral fixture covers failed runs with missing store content and malformed receipts as well as successful repair paths. A direct regression checks error identity and that neither restore nor repair is called. Before the fix, run `20261208T125419867Z-95384-t0jvds` failed the changed fixture as expected. Post-fix run `20261208T125554666Z-98263-hce0j3` passed the changed fixture and direct regression (17 passed, 139 assertions). Both runs also failed the unrelated existing inventory test because `git ls-files` exits 128 in the test snapshot; the overall suite therefore exited 1.
