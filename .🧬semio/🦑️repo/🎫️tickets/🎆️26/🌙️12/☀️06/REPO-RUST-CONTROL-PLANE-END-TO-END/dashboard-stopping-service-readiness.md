# Require a Running Dashboard Service for Readiness

The dashboard daemon publishes a service as `Stopping` after Stop or Kill. Its last confirmed `ready_url` can still be present until the process settles. The command's `Wait::Ready` and the daemon's compound prerequisite wait both treated that retained address as current readiness. A command waiting for a compound could announce that the service was ready while it was stopping.

Both consumers now require current `Running` state before an address or the absence of a readiness probe can satisfy an active service. The headless wait still accepts a clean exit for work that declared no readiness probe. The compound gate still requires a successful exit for its one-shot prerequisites. The accepted and exit waits continue using their existing statuses, including accepting a stopped-in-progress launch receipt as evidence that the start had been admitted.

The product changes are the readiness branches in `🌀️daemon/🕹️control/🦀️.rs::satisfied` and `🌀️daemon/🧠️supervisor/🦀️.rs::readiness`. The two consumers retain the daemon's stop and outcome authority. The neutral `stopping-readiness.json` and its closed schema live in `🧪️tests/🧫️fixtures/🔎️launcher` alongside the launcher service fixtures. The ticket-owned `dashboard-stopping-readiness-probe.py` compiles the live Rust branches in memory with fixture session types and retained q6 Serde JSON. Its independent SQLite mode checks the 12 cases across all four observations (acceptance, run readiness, exit, and daemon prerequisite readiness).

- Before the change the exact test reproduced premature readiness in both branches for a stopping row with its retained address, and for a defensive pending row carrying a stale address. Repo run `20261217T064350696Z-69530-p5zpe1`.
- After the change all 12 exact cases passed with the 384 MiB Repo grant, pinned Rust and macOS SDK 26.5. Repo run `20261217T064426721Z-69988-g573yi`.
- The independent SQLite output matched all case verdicts in `20261217T064402193Z-69648-wujnnv`. Ajv validated the schema and fixture in `20261217T064435589Z-70087-51ok5x`.

The isolated test covers the exact decision functions and reads the real Stop/Kill publication order as source evidence. It does not launch a service, mount the dashboard or the daemon transport, or qualify physical Windows/Linux. The probe removed its own output after execution.
