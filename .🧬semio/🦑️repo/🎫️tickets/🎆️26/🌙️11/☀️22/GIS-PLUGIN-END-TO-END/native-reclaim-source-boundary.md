# Native Reclaim Source Boundary

The snapshot front door now recognizes a default-source `repo run` for the authored cache-image reclaim or Rust reclaim-wait target. It validates the exact native recovery plan and owner manifest before bypassing the generic source capture, then leaves normal native recovery dispatch, Original, lease, and storage checks in place. Explicit source, snapshot mode/freshness, reuse or pin, a foreign launcher, non-reclaim targets and unknown options retain the existing capture or refusal path. The reclaim and reclaim-wait action allowlist is authored in the existing native recovery schema. The existing dynamic native-plan import is reused; a focused live import and door invocation completed without a module cycle.

The language-neutral fixture is checked against an independent Python routing oracle. The door test reads the real authored plan for every reclaim profile and reclaim-wait, observes zero captures for those cases, and observes captures for near misses. Together with the existing independent SQLite recovery owner test, the focused run passed 4 tests and 175 assertions. No launcher was rebuilt and no physical reclaim was run as part of verification.

Changed files: `🏗️build/🚀️bootstrap/⌨️cli/🧬️schema/🔣️.json`; `🏗️build/📸️snapshot/🚪️door/🟦️.ts`; `🏗️build/📸️snapshot/🚪️door/🧪️tests/🟦️.ts`; and its `🧫️fixtures/🔣️.json`.
