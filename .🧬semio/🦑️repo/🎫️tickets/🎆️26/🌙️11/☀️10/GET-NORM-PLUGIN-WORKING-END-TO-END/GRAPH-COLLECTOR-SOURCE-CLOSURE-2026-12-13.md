# Graph Cache Collector Source Closure

At 22:49 UTC the detached optional graph collector had encountered the same undeclared source import more than 2,400 times. The recorded run `20261213T223221523Z-25702-331udg` was orphaned, held a graph collector lease, and was counted as a 4 GiB reservation because Warden rejected the grant record's format. Host disk remained above its soft watermark. The validated collector process received the normal interrupt, exited 130, and confirmed that its leases were released. The waiting descriptor planner acquired a 2.3 GiB grant immediately afterward.

The collector launch module built its allowlist through an immediately invoked `createRequire` on a CommonJS package-manager projection. The captured source resolver rejected that path. The collector now imports the existing typed package-manager registry, whose static module imports can participate in the captured source graph. It retains the environment from the selected JavaScript manager and drops the writer's invocation envelope.

An independent Node loader witness reproduced the refusal against the old module, then passed against the new implementation with Bun and npm selected. It used the descriptor-backed CommonJS projection as the independent oracle for forwarded environment keys. The regular collector suite passed 18 tests with 142 assertions, including real launch, clean environment, duplicate admission and cancellation. The witness checks the failing module boundary directly. The next coordinator-sealed build remains the integration verdict for the shared installed code.

- Original failure witness `20261213T225126315Z-46940-em5kox`
- Bun and npm cross-checks `20261213T225232448Z-47665-4uapnt` and `20261213T225232461Z-47664-afnuby`
- Collector suite `20261213T225144377Z-47152-6yqsxl`
- [Repeatable loader witness](verify-graph-collector-captured-manager.mjs)

Optional maintenance should finish its attempt after a deterministic captured-import refusal. Schedule any retry only against changed implementation bytes or a renewed source lease. Measure optional collection separately from graph inference, and make invalid reservation grants report both writer and reader protocol revisions. Those changes require their own scheduler and replica upgrade proofs.
