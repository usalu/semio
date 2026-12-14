# Cooperative Wasm Worker Pump

The signed Layout release stopped in `semio-framework-async` with E0432. The WASM export pointed at a function missing from the process worker pool. Native compilation excluded the export by target configuration.

The process helper now handles one cooperative turn on the established process pool. It reads the shared monotonic clock when queued jobs, maintenance, deferred wakes or an armed timer require a turn. An unavailable clock leaves work queued. The companion drives the actual cooperative pool against a portable seven-turn fixture covering an idle poll, a missing clock, an ordinary queued job and a future timer. The Node timer implementation independently agreed with the fixture.

Managed `wasm32-wasip2` Cargo check passed in `20261213T005531071Z-13949-60ol01`. The timer oracle passed in `20261213T005445330Z-13725-4uh1ub`. The signed Layout release was restarted. Its mounted browser journey is pending.

The old Native capture ended on the known VP8L prefix limit. A fresh ordinary Native run was started with the production source boundary fix present.

Seven source and fixture files were preserved and individually verified. Archive SHA-256 `00176fe27d16f217f230e50cc93b0cc73c5ed1577183e95606bcd8283f90102f`.

## Build feedback

The full signed build reported its first compiler error after 2.0 minutes of component compilation, continued working on unrelated units through 7.0 minutes, then exited. A focused managed target check completed in 26 seconds after the fix. Run touched owner checks for their declared target matrix as an early part of a held-source playground build. On a compile error, stop admitting dependent work while allowing exact, already-running independent cache producers to publish their outputs. This shortens feedback without discarding useful units or allowing results from a different source cut into activation.

## Companion visibility

The managed companion initially failed to compile because an existing contention law held a private scheduler type across the crate boundary. The feature-gated companion helper now holds the lock internally for a callback. The law still verifies a contended snapshot returns no value, observes the original exact queued count after releasing the lock, and verifies that the job executes once. Both worker handles keep their internal state private. The complete managed companion passed 7 of 7 tests in run `20261213T005929091Z-17758-tativk`, including the existing contention law and the new shared conditional-pump fixture.

Three affected source files were preserved and individually verified. Archive SHA-256 `d1f7d87958340aed12e72bb4804eb5c02a1be0ca86d2609fef79858bc26c5e9a`.

## Reactor work under the shared real clock

The production Wasm reactor now drives the cooperative pool through its real framework monotonic clock under the existing 64-step and two-millisecond limits. The worker pool avoids clock reads and scheduler work while idle. An unavailable clock leaves a queued owner pending. The old synthetic millisecond fallback and unused process helper export are gone. The existing native target still delegates asynchronous work to native workers.

The six bounded fixture cases cover step exhaustion, exact wall deadline, an unavailable clock, normal completion, idle and a zero-step budget. SQLite independently produced the same delivered count, clock-reading count and pending state. Both Node/SQLite oracle tests passed in `20261213T012548031Z-54006-ulktjq`. All 8 actual Rust companion tests passed in `20261213T012643907Z-54007-i82qsi`. Mounted end-to-end testing of this reactor revision remains open. Seven edited sources and fixtures were preserved and individually verified, archive SHA-256 `a95dfaca36a05b30806299cab721846028377745839ba02876ffa870ce2ea47d`.
