# Cargo runs inside an explicit booking (from 2026-12-22 11:27, replaces "never wrap repo cargo")

```bash
SEMIO_OFFLOAD=never repo capacity run --memory=1700 --cpu=4 -- repo cargo --store=shared --configuration=prototype --parallelism=4 --language=en -- <check|test …>
```

- The inner `repo cargo` borrows the grant. Without the booking it reserves up to 5,700 MB while such runs used 600 to 900 MB.
- The build lane is taken only after the memory is granted. Runs without a booking hold one of four lanes while they wait for memory.
- This works only if every cargo run does it: otherwise some hold memory and wait for lanes, others hold lanes and wait for memory.
- **If the memory guard cancels a run** ("used … of its 1024 MB grant"): this is a known fault of the guard, not of your code. Five minutes after admission it counts every such booking up to 4,096 MB as 1,024 MB, so a larger `--memory` does not help. It cancels only when the whole machine is short of memory.
  1. Start the same command again at once. Finished units come from the cache, so the rest is short, and the first five minutes count with the full booking.
  2. If it is cancelled again, split the run into package groups (`-p …`) that finish the remaining units quickly, linked test programs last. Report run against counted over all groups.
  3. Do not switch to runs without a booking: they reserve up to 5,700 MB and hold a lane while waiting.
- One cargo run per session at a time. End a background run with SIGTERM, after checking its exact command.
- The one shared error class so far: missing dependency lines. Go from a check with only own, fixed errors straight to `test --no-fail-fast`; a repeated check is not needed.

## No documentation tests (15:05)
Use `test --workspace --all-targets --no-fail-fast --locked`. Without `--all-targets`, cargo runs the documentation tests of every crate at the end; in EN 1990 these were 53 suites with 0 tests, and they hold a build slot.
A run that was already queued without `--all-targets`: as soon as the first line `Doc-tests` is in its log, all real results are there. Read them, then end your own run with SIGTERM after checking its exact command.
