# Remote Rust verdicts (fleet-rust)

**2026-12-22 ~15:45: stop fleet attempts. Rust is compiled on this Mac now, through `one-local-cargo.py` in this folder. No fleet run produced a verdict.**

Status (13:26Z, 2026-12-22): route identified, **no verdict yet**. Do not report anything as passed. Updates follow.

## Commands (checkout root)

Run Rust tests (cargo test of the target the file belongs to):

    SEMIO_LANGUAGE=en repo fleet run --on=<worker> --seconds=1800 test-file --json -- '<path to 🦀️.rs test file>'

Check one workspace (lib, bins, tests; keeps going):

    SEMIO_LANGUAGE=en repo fleet run --on=<worker> --seconds=3600 cargo check --json -- '<workspace folder with Cargo.toml>'

`repo test-file --dry-run --json <file>` shows the crate and cargo selection without running anything.

## Rules learned
- Name the worker. `--on=any` picks machines the scheduler has not registered and ends in "No other machine can take the action".
- Exit 2 = refused, nothing ran. Read the run log: `.cache/f/runs/<run id>/output.log`.
- Refusals seen are momentary (memory headroom, queue-timeout, content store HTTP 507): retry later or on another worker.
- `worker-checkout-unavailable ...: cargo` = that worker withholds `cargo` (its own repo build fails); `test` is not withheld, so use test-file there.
- "excluded by not-serving" = worker serves only recovery operations at the moment (flips; see `repo remote-execution status`, property `semio-serving`).

## 15:06: use the shared runner

    python3 "<ticket folder>/one-fleet-run.py" --minutes=90 --seconds=1800 test-file --json -- '<file>' ['<file>' ...]
    python3 "<ticket folder>/one-fleet-run.py" --minutes=90 --seconds=3600 cargo check --json -- '<workspace folder>'

- It lets two runs of this ticket through at a time, chooses the worker, waits while the shared store is short of space and tries the next worker after a refusal. Start it in the background.
- Why nothing ran before: until about 14:58 the shared store refused every upload (HTTP 507, 27.35 GiB free with a reserve of 27.79 GiB). Since then it has room, but g1-server is overloaded (CPU 99.6 %, load 62), and a dozen agents were sending requests at once.
- "a consent prompt for network volumes" is an inference of the tool from slow opens. Opening files on the store works from this Mac, it takes up to 2 s.

## 15:10 (fleet-rust): runner updated, queue question answered

- `one-fleet-run.py` reports a verdict only on positive evidence: exit 0 with "finished on <worker>", or exit 1 with "ended with status <n>" (or an unverifiable test receipt). Front door crashes (exit 1), exit 75 (implementation promotion in flight), and every refusal are retried. It picks only workers whose store readiness record is ready and does not withhold the needed capability. Self test: `python3 one-fleet-run.py --self-test` (9 passed).
- `fleet-rust-run.sh` now only calls the runner.
- **Prefer test-file.** `cargo` is withheld on every ready worker except g1-m11 (their own repo build fails: "Held Cargo check failed with exit 101", "green generation incompatible", a compile error in `semio-framework-repo-cache-custody`), and g1-m11 is often recovery-only. `test` is withheld on none of them.
- The flow drawing kernel has no workspace of its own (member of the root workspace): check it with test-file on `🧰️framework/🛍️products/💻️os/🔨️modules/🌊️flow/🖍️drawing/🧪️tests/🔬️drawing-kernel/🦀️.rs`.
- "N queued, 0 running": the queued figure of fleet status is the sum of each machine's local capacity waiters (`queued: view.waiters.length` in `🌐️remote-execution/🌡️load/🟦️.ts`), mostly on machines without memory headroom. The remote scheduler's own queue read 0 queued with 16 to 21 executing at 15:05-15:07. No scheduler defect is shown.
- Verdicts: `fleet-rust-verdicts.sh test` is running; logs `🗑️generated/verdict-test-<name>.log`.
