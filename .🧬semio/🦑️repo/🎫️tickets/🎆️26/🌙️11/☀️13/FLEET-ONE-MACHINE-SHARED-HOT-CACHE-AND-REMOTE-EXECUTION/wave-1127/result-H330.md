ready to land: /private/tmp/claude-501/-Users-ueli--claude-spares-spare-VO2sOR/f3e01f96-aa68-4672-9770-6d78f95afaef/scratchpad/H330/stage (gate check pending (train)); order: independent, 6 new files, no bases.

# H330 W2 fail-fast mount harness

New module `🧰️framework/🔨️modules/🏃️process/🧪️testing/🚨️mount-fail-fast/`: schema (plan = steps with own `settleMs`), `runMountPlanV1` (injected clock and fault source; first fault, rejected step or missed per-step deadline ends the run at once with step/kind/cause and aborts the step's signal), `processFaultSourceV1` (unhandled rejection and uncaught exception of a process-like emitter become faults).

Measured (read only, nothing run): the Rust fixture loops (`🎟️caller/🧪️tests/🧫️fixtures/🎟️caller.json`) settle a never-settling operation only after `maximumTurns` 32768 turns (window restore 131072, close 4194304, idle 4096, deadline 3600 s), each turn a maintenance step; a trap or panic on another thread is not seen by them. TS mount tests wait for the whole test-file budget.

Proof (coordinator, one bun process, load ~27): bun test on a proof copy 4/4 pass, 48 expects; python3 oracle on virtual time equals fixture and implementation for 9 scenarios (tie order fault > settle > deadline); tsc --strict --noEmit on both TS files clean. On live the module is absent, so the test cannot run there.

Not done / never ran: no Rust adoption. The Rust fixture loops (`import_media`, `consume_media`, ...) should read the same plan (per-step settle bound from the fixture file instead of the 32768-turn count) and a panic hook feeding a fault source; not compiled here (cargo, overloaded host). Stage is TS-only; no preload wiring (global process hooks for all tests would change every suite).
