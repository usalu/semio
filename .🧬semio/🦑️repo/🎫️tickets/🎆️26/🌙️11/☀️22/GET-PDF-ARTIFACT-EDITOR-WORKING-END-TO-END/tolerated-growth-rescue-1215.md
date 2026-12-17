# Tolerated Growth Rescue

The TypeScript admission broker subtracts driver memory from its parent grant when scheduling. When that memory grows after a unit queues, `rescueStalled` asks `growParent` for the difference. A small shortfall with sufficient host memory returns `alone`; the previous rescue handler ignored that result and retried it while the unit remained below the reduced parent budget. The 90-second watchdog eventually forces the unit, so this is a bounded unnecessary stall.

`🎟️admission/🟦️.ts` now marks the unit serial and reschedules it on that outcome, using the existing parent-memory rescue path and strict WASM and physical admission safeguards. The socket-level regression uses `🧪️tests/⏳️waits/🪶️tolerated.json`, an independent SQLite decision oracle, and a one-second deadline. It failed before the change and passed afterward. The waits and alone suites passed all 14 tests and 109 assertions using pinned local Bun. No host restart or Rust broker changes were made.
