# Repo reinstall "stuck" 2026-12-15

## Findings

- The chain bun 26374 -> `repo run repo-mcp:install` 26375/26422 -> bun 26429/26493 was not stuck. Those pids are idle wrappers; the work ran in a `cargo build --locked --bin repo --profile release` (pid 38959) driven through a rustc wrapper. `reinstall-progress.json` showed `cpuMs` growing (about 1.09M ms), `waitingForCapacity:false`, and run `20261215T161635741Z-26422-8ov3m6/output.log` kept growing (480 to 545 compiler artifacts). The log line `still working after N s; last phase started: source.served` is stale during the compile, which made it look hung.
- The registry (`🧰️framework/🔨️modules/🏃️process/🧰️tools/🔣️.json`) changed at 16:53; the registry is `include_str!`ed into `semio-framework-tool-registry`, so every dependent crate recompiles (about 550 crates, thin LTO, codegen-units=1): about 50 minutes, versus 210 s for the earlier install that hit the native store.
- The install then FAILED (exit 1, 2991 s) with a real compile error in the captured snapshot, so no new generation was activated and `current.json` stayed on `da626cb4...`:
  `error[E0599]: no method named g found for LazyLock<Json>` in
  `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🩺️doctor/🔎️probes/📈️change-rate/🦀️.rs` (4 errors). The file imported `{Json, POLICY}` but not the trait `Q` that provides `g`. File mtime 16:49, so the snapshot-changed recapture path (RECAPTURE) rightly did not retry.
- `reinstall-last.json` records the failure for the snapshot; peers' `repo cargo` calls only start a new flight on a changed snapshot or after the debounce.

## Change

- `...doctor/🔎️probes/📈️change-rate/🦀️.rs`: `use semio_framework_repo_doctor::{Json, Q, POLICY};` (added `Q`).

## Rerun

- `repo run repo-mcp:install --language=en` queued behind a flight a peer's heal started at 18:07 (pid 89970, run `20261215T170715857Z-90416-4581om`), which captured the fixed file. Log: `🗑️generated/claude-1214/install2.log`.

## Outcome (19:36)

- The first rerun (a peer's heal flight) waited 10 min on a fleet claim ("another machine builds this output, waiting for its upload", `installWaitMaximumMilliseconds` 600000), then another 10 min per output. I stopped that flight and, as the new flight holder, reran `SEMIO_FLEET_FETCH=off repo run repo-mcp:install --language=en` (run `20261215T173339154Z-16941-qguou2`, log `🗑️generated/claude-1214/install4.log`). It waited 533 s for memory capacity, built in a fresh build dir, and activated generation `fd57f5354a44...` (`~/.local/share/semio/repo/current.json`).
- `repo cargo --store=shared --configuration=prototype --language=en -- check --manifest-path ".../layout/Cargo.toml" --workspace` now passes the registry check: no `registryChanged`, lane pd0ab0 acquired, `Compiling proc-macro2 ...` (log `🗑️generated/claude-1214/cargo-check.log`; stopped by my 300 s timeout, so compile result of the layout crate is not known).
- Protected processes (bun 5490, typecheck, layout-js test, graph service 12829) were not touched.
- Open design points: the heal flight is started by any peer's `repo cargo` the moment the lock is free, so a flight holder cannot be given env (such as `SEMIO_FLEET_FETCH=off`) unless it wins the race; fleet-claim waits serialize 10 min per output when the claim holder machine is not delivering; the progress line `last phase started: source.served` stays stale for the whole compile.
