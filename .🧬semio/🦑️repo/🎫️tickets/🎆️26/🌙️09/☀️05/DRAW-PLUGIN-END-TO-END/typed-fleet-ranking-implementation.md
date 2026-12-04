# Typed Fleet Candidate Ranking

The typed operation now reads the signed, schema-validated scheduler load table separately from cache status and key comparisons. For an any-worker request, fresh idle rows with boolean headroom are preferred among the existing Ready, platform-compatible peers before the four-candidate cap. Other peers retain their previous ordering and eligibility; stale, missing, failed, or timed-out telemetry does not exclude them. Named workers, claims, capability and numeric headroom filters, scheduler admission, and worker admission remain authoritative. The load lookup is bounded to one second and accepts an injected port.

The neutral fleet-ranking fixture exercised fresh idle preference, stale and busy rows, no-headroom rows, claimed and named peers, and a failed lookup. An independent Ajv oracle validated the fixture and the closed FleetLoad schema; the narrow reader rejected an invalid FleetLoad and issued only the scheduler request. An injected operation test verified ordering before the cap. The new focused test failed before implementation due to the absent ranking export and subsequently passed three tests (11 assertions); the pre-existing selector test passed (six assertions). No real operation or heavy build was run.

Changed files:

- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚢️status/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🔌️client/🟦️.ts`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/fleet-ranking.json`
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🚀️offload/🛰️remote-operation/🧪️tests/fleet-ranking.test.ts`

## Full related suite

The full typed remote-operation and ranking suites passed together after the selector change.

```text

 22 pass
 0 fail
 368 expect() calls
Ran 22 tests across 2 files. [462.00ms]
```
