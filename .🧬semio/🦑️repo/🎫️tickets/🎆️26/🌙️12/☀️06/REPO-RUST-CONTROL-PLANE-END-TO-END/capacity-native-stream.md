# Capacity Run Native Stream

`repo capacity run [--operation|--memory [--cpu]] [--jobs] [--queued-since] -- <cmd>` now runs fully in the `repo` binary. Bun is never started on this path.

## Changes
- Source-agreement gates (compiled schema/policy bytes equal live files, sealed/live mode check) removed from the run path. The compiled contract is authoritative. The cause of the silent bun fallback was `scheduler::supports` expecting mode "live" while the default is "sealed". Replaced by `scheduler::environment_supported()` (non-UTF8 env only).
- Every decline of the native path now records `capacity.native.declined` with a reason (arguments, child, nested-or-switched-off, directory, ledger, scheduler, workspace, disk, program, session).
- Ledger recognition uses `LedgerTransaction::initialize`, so the shared grants/, queue/ and `lock/owner` writer protocol is used as is. The TS warden cooperates through that on-disk protocol; it is untouched.
- Waiting lines: new `decision::blockers` (port of `hostBlockersV1`), `selection::notice` (`Facts`, `Capacity`, `Cadence`), en+de, full line on change, short line after `waitNoticeMilliseconds`. The admitted/reduced/override line is always printed (also for scheduled launches).
- Exit 75 (preempted) prints `capacity-retry --queued-since=<original submission>` advice (en+de, schema `Protocol`).
- TS: deleted `run/🟦️.ts` (`runPhysicalCapacityCommandV1`, `readPhysicalCompilerPeakV1`) and the physical hand-off branch in `command/🟦️.ts`. The TS in-process gate stays for non-unix and explicit-directory test contexts (Windows is not native yet). The warden is kept.

## Tests (all pass)
- decision: 6; selection (run-admission): includes `waiting_lines_equal_the_retired_ts_client_in_both_languages` (28 TS-oracle rows, en+de, full and again) and the Cadence test; host-capacity-tests: 4 including 837 TS-oracle blockers vectors; repo-cli `--lib capacity`: 9 incl. `preempted_run_advises_its_original_submission_time`.
- Oracle generators: `capacity-wait-lines-oracle.ts` (this folder), fixtures under host-capacity `🧪️tests/🧾️blockers/🧫️fixtures`.

## Verification on this host
- `SEMIO_REPO_PROFILE=1 repo capacity run --memory=1024 -- true`: profile shows `cli.native capacity` -> `capacity.native.supervisor` -> `capacity.native.scheduler` -> `disk-wait`; no `door.runtime`, no `capacity.native.declined`.
- NOT verified end to end: the host had 11.8 GiB free, below the 13.5 GiB hard watermark, so every run stayed in the disk-reclaim wait and ended with exit 75 plus retry advice (this itself shows the preemption path). `capacity-native-smoke.sh` (exit passthrough, grant env, SIGINT 130) and a live mixed TS/Rust interop run, stale-grant reclaim and contention lines therefore could not complete. Rerun the smoke script with free disk.
- Lane/ledger/warden/fresh-sample waits still use the coarser Rust notices, not the TS line text.

## Findings and disclosures
- Shared `build-dir` in `.cargo/config.toml` deadlocks concurrent cargos on a flock; override `CARGO_BUILD_BUILD_DIR` per session.
- A mistaken `git rm --cached` of the deleted TS file changed the index only (the file was deleted anyway). Nothing else was staged or committed by me.
- Peer fix: private `fn read` duplicate in fleet-status `generation` reader renamed to `read_file`.
