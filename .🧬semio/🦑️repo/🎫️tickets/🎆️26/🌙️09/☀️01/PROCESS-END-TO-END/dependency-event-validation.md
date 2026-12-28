# Dependency pressure event validation

The run `20261228T102612440Z-28045-f28toy` reported reclamation for `🎓️teaching` and then `kept` with count 6 before the closed concurrency event error. The pressure admission producer emits `retained` immediately after collection and before `refused`; that event was absent from both `Protocol.events` and `Event.event` in the concurrent generation schema. Its payload fields and localized text already existed. This caused the schema validator to throw before the typed refusal and image-growth path could proceed.

Added `retained` to both schema lists. Compared every concurrency event producer, including image growth: `growing`, `grown`, `capacityBytes`, and `toBytes` were already declared. Added neutral JSON cases for retained, refused, growing, grown and invalid payloads, and checked both the production validator and independent Ajv.

Validation: `repo tools exec --light bun -- test ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🚦️concurrent/🧪️tests/retained-event.test.ts`. Before the schema change the test failed because `retained` was missing; afterward it passed (1 test, 18 assertions). Full Process Release was not run by this worker.

## Growth test contract

The failures in `20261228T130206826Z-45169-c39hga` were stale test expectations. The growth refusal owner deliberately adds the declared `growth.stepBytes` (4 GiB) when a directory-meter recheck requests zero bytes; this provides a growth margin in addition to the measured overage. A nonzero reservation instead uses the actual request. The growth function now uses `withRepositoryCacheImageExclusiveV1`, whose direct exclusive custody passes the opened image to its callback without making a metered store reservation. Updated `image-growth/🧪️tests/removal-only.test.ts` to assert both meter cases and execute the exclusive image boundary with a controlled port, replacing the obsolete literal signature assertion. No production behavior was changed.

`repo tools exec --light bun -- test ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🪴️image-growth/🧪️tests/removal-only.test.ts ./🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🚀️bootstrap/📦️dependencies/🪴️image-growth/🧪️tests/wiring.test.ts` passed: 4 tests, 38 assertions (`20261228T130428026Z-51998-izzs64`).

A separate combined run including `store/🧪️tests/🪆️nesting/🟦️.test.ts` produced two failures: the fixture expects a diagnostics consumer frame to permit whole-image maintenance and its remedy, while the current owner rejects every consumer frame. This was reported to the coordinator for owner-contract assessment; it was not changed in this task.

## Diagnostics and dependency growth

`repo dependencies sync` and `ensure` enter `withRepositoryCommandDiagnosticsV1` in the dependency command and retain the diagnostics store throughout the command body. Their dependency producer exits its own store before attempting image growth, but the diagnostics consumer frame remains, and `withRepositoryCacheImageExclusiveV1` correctly rejects any consumer frame. The fixed-image classes have the same rank 7 and real code can hold dependencies before diagnostics, so accepting diagnostics then waiting for dependency EX reverses a legitimate order. No frame guard was relaxed.

The dependency CLI now retries once outside the complete diagnostics scope, only when the original error has a direct version-1 `dependency-admission-refusal` cause with a nonempty scope and safe nonnegative byte values. That refusal is emitted before Source publication. Generic capacity errors are not evidence of a safe retry and remain unchanged. The original refusal is preserved when growth does not succeed; cancellation is checked around growth; a second failure propagates. `SyncScript.run` directly awaits its producer, so the structured error reaches the command. The existing inner attempt encounters the frame guard and reports a failed growth before the outside attempt; no nested growth takes custody.

Red run `20261228T130731555Z-61529-uw5ute` preceded implementation. The managed light run `20261228T131036813Z-70185-tzf8e4` passed 11 tests and 81 assertions across `growth-retry.test.ts`, `removal-only.test.ts`, and `wiring.test.ts`. Cases include diagnostics lifetime, cancellation, unchanged unrelated and second errors, direct bounded admission validation against Ajv, and exclusive custody boundary. Full Process Release was not run by this worker.

## Nesting expectations

Updated the neutral nesting case so a diagnostics reader refuses both direct whole-image EX and an opening remedy while it is active. The actual extracted exclusive owner is additionally exercised after that diagnostics frame closes: it acquires EX, runs the callback, and closes the image. Existing same-partition and mixed-frame refusal cases are unchanged.

Managed light Bun run `20261228T131235179Z-76091-fev3mv` passed the complete image-growth test directory plus concurrent growth and event tests, dependency-command retry tests, and nesting tests: 30 tests, 230 assertions across 8 files. No live storage reconfiguration or Process Release was performed in this check.
