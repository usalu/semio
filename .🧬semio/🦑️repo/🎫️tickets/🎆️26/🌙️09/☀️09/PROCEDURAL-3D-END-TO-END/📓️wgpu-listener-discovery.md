# WGPU Listener Discovery

The WGPU watcher selects the sole listener at the catalog port and requires the recorded fresh launch PID and process start identity. Each verification checks the listener's ancestry and the current launch identity. The optional explicit listener PID is also checked when provided. The mounted launcher passes its recorded launch identity to the watcher.

The neutral fixture covers an owned listener, detached and unrelated listeners, a reused launch PID, and a disappeared launch. The SQLite recursive ancestry oracle and existing launcher policy checks passed: three tests, 18 assertions. This is sampled process ownership; the mounted application was not started for this change.

The mounted launcher accepts `--wgpu-only` to run only the WGPU phase. Adding `--keep-serving` holds its owned server after successful acceptance until cancellation; the launcher remains alive and performs its existing owned-tree cleanup on cancellation or failure. Without flags it still runs both phases and cleans up. The option and hold checks passed alongside the existing cleanup tests: eight tests, 36 assertions. The retained server path has not been exercised with WGPU.
