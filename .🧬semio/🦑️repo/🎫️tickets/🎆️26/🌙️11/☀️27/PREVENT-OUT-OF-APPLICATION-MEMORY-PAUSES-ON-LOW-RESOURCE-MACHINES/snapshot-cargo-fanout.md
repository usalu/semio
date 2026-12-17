# Snapshot Cargo settlement fanout

Snapshot Cargo lock settlement previously started up to four workers regardless of the host grant. The common settlement path now caps worker count by the requested and policy ceilings and by the CPU and job count in a current matching, non-quiet host reservation. No usable reservation, a malformed plan, or a mismatched grant runs one worker. The existing limit validation, cancellation and failure paths remain in place. Scoped selection and the full fallback use the same bound.

The implementation reuses the gate's live reservation reader and the existing native admission host-policy source. A source search found no host-capacity import of checkout-snapshot, so the added dependency has no direct cycle. The neutral fixture exercises the actual settlement worker loop with a controlled ensure port and compares peak concurrency to a SQLite oracle. The focused pinned Bun run passed two tests and 31 assertions, including scoped/full roots, malformed and quiet grants, invalid explicit ceilings and cancellation. The test did not launch Cargo or a snapshot capture; no Cargo manifests or locks were changed.

## Settlement progress

The full fixture exposed an older missing watchdog integration: the Git baseline also had no progress mark after successful lock settlement. Each successfully completed workspace now records progress, whether its lock changed or remained current. Cancellation is checked after the ensure and before publication and progress, and a failed or cancelled settlement does not mark progress. The full pinned Bun run of the existing settlement fixture and concurrency fixture passed 14 tests and 79 assertions, including the neutral progress cases and independent Python and SQLite oracles.

## Cargo input roster

The common settlement entry now filters the staged roster once to the Cargo manifests, lockfiles, toolchain pins and config names already recognized by the memo closure. The same predicate is used in the closure, so each workspace no longer revisits unrelated captured files. Scoped ownership proof and full fallback still receive every path they can recognize. The full focused pinned suite passed 14 tests and 90 assertions, including the existing independent memo-key oracle, unchanged roots and key with unrelated files, scoped fallback, progress and bounded fanout.
