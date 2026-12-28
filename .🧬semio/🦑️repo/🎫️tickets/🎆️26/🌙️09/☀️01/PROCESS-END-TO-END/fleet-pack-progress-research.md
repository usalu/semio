# Fleet pack progress investigation

The live sealed run showed repeated fleet-pack lease progress (1,281,864 bytes in under 53 seconds at 375/1102 units). The current publisher increments counters and invokes `request.check()` on each chunk and finished unit, then awaits `request.progress` every time. The Store consumer publishes a lease update and yields a continuation on every callback. This is a credible source of avoidable work.

The existing `pacedIncrementalTickV1` is designed for a serial verification loop. It updates its deadline only after awaiting the turn, so directly reusing it for the concurrent `poolV1` callbacks can issue overlapping turns. A safe correction must serialize or coalesce concurrent turns, retain a cheap cancellation checkpoint at each chunk and finished unit, report elapsed-time progress even when cached units add no bytes, and flush the last units-total progress after the pool finishes. It must preserve propagation of cancellation or publication failures and avoid ordering stale counters after newer counters.

No production files were changed: validation requires a focused test of concurrent callbacks, terminal flush, warm units, and cancellation, while the repository's tool registry currently waits for a 1 GiB capacity grant even to inspect source; running such work could compete with the active sealed release. The active process was not changed or restarted. Friction was reported as blocker g1-m03-547.

## Implemented follow-up

A schema-defined 250 ms minimum progress interval now gates one in-flight callback per pack. Work counters and cancellation checks still advance on each chunk and unit, and the original byte event threshold is unchanged. The gate coalesces updates while a callback is in flight, uses a monotonic clock, spaces the next callback by at least the previous callback cost, and awaits and flushes the latest row after the pool drains. The Store consumer and other publish callers retain their existing contract.

The language-neutral JSON fixture describes expected timed and warm-unit reports. The focused Bun test initially failed with a missing gate export (red), then passed all three tests with five assertions (green), including concurrent coalescing, a final flush and propagated callback failure. The exact live run was not changed or restarted.

Regression test: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🧪️tests/⏱️pack-progress/🟦️.ts`

Language-neutral vector: `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/🛰️fleet-fetch/🧪️tests/⏱️pack-progress/🔣️.json`

Red run: `20261228T123810176Z-68688-335ted` (missing gate export). Green run: `20261228T123841099Z-70130-vw0c6j` (3 tests, 5 assertions). Both files were rechecked on disk.
