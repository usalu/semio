# Result WIN (windows response-file test)

## Done
- Root cause: commit 96fec9c850d (2026-12-07) made the wrapper expand and canonicalize every request (`argv=canonicalRequestArgumentsV1(expandRustcArgumentsV1(argv,cwd),...)` in `📜️script.ts`). The test (from 2026-11-05) still expected the compiler to receive the original `@file` reference and was not gated to Windows. The Windows-only shortening in `compilerArgumentsV1` checked `process.platform`, so on a non-Windows host the 2000 arguments went inline (the 2000-line diff).
- Verdict: both were stale. Product behaviour (rewrite into fresh `@` response files below the command limit) is correct; the test asserted a reference identity that no longer holds, and the Windows fact could not be injected.
- Product: `compilerArgumentsV1` in `unit-cache/📜️script.ts` now takes the platform, read in `runOnce` from `SEMIO_UNIT_CACHE_PLATFORM` (default `process.platform`), docstring updated. No behaviour change on real hosts.
- Test: `unit-cache/🧪️tests/🪟️windows/🟦️.ts` sets `SEMIO_UNIT_CACHE_PLATFORM=win32`, asserts the compiler gets only `@` arguments, and that a response-expanding compiler sees exactly the fixture arguments (plus the existing Python argparse oracle).

## Verified by
`bun test ./🟦️.ts` in the windows folder, 3 runs: 8 pass, 5 skip (win32-only), 0 fail each. No cargo started.

## Not done
The 5 skipped tests run only on a real Windows host. Other unit-cache suites that call `script.ts` were not re-run.
