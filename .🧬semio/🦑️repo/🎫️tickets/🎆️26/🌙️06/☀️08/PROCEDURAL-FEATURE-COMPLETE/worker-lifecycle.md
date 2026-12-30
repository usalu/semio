# Service worker lifecycle

The standalone site now bounds registration and control together to three seconds. It sends the build only to the controlling worker, removes its listener on completion or timeout, and rejects on failure so the browser download port falls back to uncached operation. Late registration cannot send a build message.

Validation: the Play procedural-site Vitest suite passed 9 files and 83 tests using the repository tool runner. The dedicated fake-clock regression covers stalled registration, an active worker without control, late registration, and successful control. Repo MCP test-file remained queued, so the suite used the direct tool registry fallback.

Files: site entry 🟦️.tsx; ⬇️download/🌐️browser/🛰️worker.ts; 🧪️tests/🛰️worker.test.ts; Play 🧪️tests/🎚️config/🟦️.ts.
