# Compiler recovery lease ordering

The release engine log records `SEMIO_LEASE_ORDER`: compact compiler recovery waited on the diagnostics image while holding the exclusive compiler writer. Recovery now creates bounded process-capture scratch in the existing mode-specific compiler capture directory, under its original compiler reservation and writer custody. It checks the reservation before use and cleanup, removes the scratch on both success and failure, and takes no diagnostics image lease. If optional capture setup or capture runs out of space, recovery returns normally so the existing physical headroom admission reports the original capacity limitation and releases custody; other errors and cancellation propagate.

Focused Bun test: 1 passed, 33 assertions. It executes the extracted real recovery function with controlled custody and filesystem ports, and checks language-neutral fixture cases against SQLite for successful recovery, ordinary failure, full setup, and full capture. The existing macOS pressure integration case now also checks cleanup; it was not run and no live contention test or engine build was started. This test proves the source control flow, not actual kernel lease contention or full-image behavior on a native mounted image.

Changed paths under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/🏗️compiler/📏️capacity`: `♻️recovery/🟦️.ts`, `🧪️tests/♻️pressure/🟦️.ts`, `🧪️tests/♻️lease-order/🟦️.test.ts` and `🧪️tests/♻️lease-order/🔣️.json`.

A running pinned process cannot load this source edit; use a fresh canonical invocation. Whether a separate sealed bootstrap promotion is needed for that invocation has not been verified.
