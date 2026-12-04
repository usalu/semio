READY (train checks): W3a, W3b, W3c queued with deps U1b,U3. No overlay proof ran (W3c overlay build stalled 14+ min at load ~80, 0 CPU). Proof so far: W3c oracle --check passes except the pre-existing stale case; fixture round-trips byte-identically. Everything else is unrun; the train's land is the check.

# W3 - worker faults as code behaviour

## W3c (g1-m04) swap-free admission
Stage /Users/ueli/semio-wave-sp/1203/W3c/stage (5 files: warden 🟦️.ts, tests 🟦️.ts, containment test, 🐍️.py oracle, fixtures 🔣️.json).
Rule: swap-free exhaustion counts only when available memory is below the guard or resume line, or the host pages (pressure above normal, or swap traffic >= swapActiveMegabytesPerSecond). Static occupancy (97 % full of cold pages with 8 GB free) is calm. Oracle, fixture (decision 160 reworded to calm plus 5 m04 cases: calm, pressure warn, swap traffic, available 2000, available 1200) and tests updated to this rule.

## W3a (g1-m05) resumable tools stage
Stage /Users/ueli/semio-wave-sp/1203/W3a/stage (12 files). New receipts module (keyed by tool identity, pin, fingerprint, age 24 h) so verified tools are skipped on the next run. New queue phase outside the verify bound with a typed ToolHookHeld ("held by memory guard: <consumer>", en/de), persisted queue age across attempts, supervisor step-line form kept so the ready supervisor keeps the wait alive. Not persisted: the admission queue position itself, only the age.
Unrun: hook-bound tests, receipts tests (fixture + python oracle), typed-refusals, tool-setup tests, declared-wait test.

## W3b (g1-m11) sidecar launcher
Stage /Users/ueli/semio-wave-sp/1203/W3b/stage (3 files). Launcher: when its child exits 75 (ended for new code) and the launcher's own entry hash differs, it hands over to a fresh launcher (spawn, wait for the record pid), then exits 0; on failure it logs and keeps looping. Pinned-implementation semantics untouched; only drained roles restart. Unrun: launcher-handover test.

## m11 root cause: unproven
No on-machine daemon logs, so the exact cause cannot be proven. Evidence: every role and the ready-role mirror stopped at 11:22:36 with no later writes. Candidate defects in the supervisor (not changed here):
- createSidecarsV1.release() makes stopping permanent.
- tick runs only from attest(), which returns early once restart is set.
- the stopped slot state is terminal.
- claim treats a record older than 15 s as free even if the launcher only stalled.
- the ready role is the only writer of the mirror, so its death makes the store show every role dead.
Not implemented: daemon-side takeover of a wedged record, un-release after grace.
