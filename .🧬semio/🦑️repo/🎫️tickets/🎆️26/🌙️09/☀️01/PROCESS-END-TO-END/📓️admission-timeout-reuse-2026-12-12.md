# Admission overhead timeout reuse

The supervised native-build broker remembers an ordinary unit's timed-out overhead-only growth for at most the existing overhead wait. It reuses that result only with the same parent allowance, the same host-capacity bucket, overhead within 16 MiB, and no greater total requested need. Strict native and WebAssembly links do not use or populate the memo. Serial admission, actual overhead accounting, warden, available memory, grant release, and cancellation remain in their existing paths. A missing host observation disables reuse.

Files changed:

- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🔁️overhead-livelock/🟦️.ts`
- `🧰️framework/🔨️modules/🏃️process/📦️artifacts/🏗️native-build/🎟️admission/🧪️tests/🔁️overhead-livelock/🔣️.json`

The real-socket suite and SQLite oracle passed 6 tests with 20 assertions via `repo test-file`, snapshot `2d92edf3d75c`. Coverage includes jitter, changed overhead, expiry, concurrent clients, and strict native and WebAssembly links. Concurrent in-flight requests remain independent; only completed timeouts are memoized. The test runner reported that its 706 used files matched the live tree. The tool implementation was separately pinned to sealed snapshot `c76003e62244`.
