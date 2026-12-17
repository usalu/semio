# Readiness memory timeout regression

Readiness had again accepted a memory wait timeout as authorization to run. The real `ports.run` calls `runReadyStageV1`, which prepares the stage directory, creates a watch and enters the owned stage runner; it is not an atomic pre-stage capacity reservation. A later child capacity gate cannot authorize work already started.

The readiness decision now receives the actual memory gate verdict even after either watchdog threshold. A prolonged wait emits one bilingual diagnostic, distinguishing a warden hold, while polling and status continue. Existing in-flight work remains adoptable by the established decision policy; a newly stale stage starts once memory admission clears.

Changed `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🌐️remote-execution/🛰️sidecar/🚦️ready/🟦️.ts` and `🚦️ready/🧪️tests/🧮️stage-need/🟦️.ts`. The stage-need suite passed 5 tests, including both watchdog thresholds and recovery. The existing low-memory loop regression passed, as did the language-neutral decision fixture against its independent Python oracle (including low-memory wait and in-flight adoption). Pinned Bun ran directly with explicit test file paths; no build, promotion, or daemon restart was performed.
