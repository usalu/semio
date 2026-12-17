# Coordinator: Infrastructure Findings (2026-12-09)

## 1. Scheduler grants outlive their command

- **Symptom:** the scheduler listed 3 "running" compile jobs holding 12 GB, while no cargo or rustc process existed. Six jobs waited for up to 76 minutes (00:16). It happened again at 00:59: two wrappers were still alive after cargo had printed its result.
- **Cause:** the wrapper relay waits only for child `exit`/`close` events. When a vanished child never fires them, the wrapper keeps heartbeating, so its job never ends. See [sched-report.md](sched-report.md).
- **Fix in the live tree:** a pid probe in the relay, which settles a vanished child as SIGKILL.
  - The wrappers run the sealed implementation snapshot (`.🧬semio/🦑️repo/⚡️cache/implementation/…`), so the fix takes effect only after the next automatic promotion.
- **Interim measure:** [wrapper-watchdog.py](wrapper-watchdog.py) ends one of this ticket's wrappers only when all of these hold:
  - its log shows a cargo result after the last attempt marker;
  - the log has been silent for 60 seconds;
  - it has no descendant other than bun or repo;
  - it has stayed in that state for another 60 seconds.
- **Open:** a scheduler-side reaper keyed by the wrapped child's pid (schema, store and tick).

## 2. Cross-process cargo deadlock in the shared build-dir

- **Symptom (03:29):** two `cargo test` processes from this ticket (2D unit and triage) held about 1400 unit locks in `.cache/b/r/m/u/l/d/b`, the shared `build-dir` from `.cargo/config.toml` with `build-dir-new-layout = true`.
  - Both sat in `futex_do_wait` with no children for about 45 minutes.
  - Ending one immediately unblocked the other.
- **Cause:** a lock-order deadlock between concurrent cargo processes in the nightly fine-grained build-dir locking.
- **Fix in this ticket:** `native-tests.sh` (and the lane copies) serialize cargo through `flock 🗑️generated/cargo-build-dir.lock`.
- **Open, repo-wide:** every `repo cargo` caller shares that build-dir, so `repo`'s cargo stage should hold a host-wide build-dir lock, or use per-lane build-dirs.

## 3. Stale `Cargo.lock` after peers' manifest edits

The 2D, 3D and 5D locks lacked `semio-os-store-durable-group-commit`, so every `--locked` run failed. They were refreshed with `cargo metadata --offline`, which added only that package.

- **Open:** manifest and lock edits must land atomically (also recommended in earlier status reports).
