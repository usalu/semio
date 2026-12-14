# Ancestor Deadlock False Refusal (2026-12-13)

Cause: `hostAncestorDeadlockV1` declared a deadlock when only ancestors ran and the override time passed, although the missing memory was held by foreign processes that can free it.

Fix:
- `host-capacity/📏️decision/🟦️.ts`: `hostAncestorDeadlockV1` deadlocks only when minimum > possible; new result field `override` (only ancestors run, waited >= override time, not deadlocked).
- `host-capacity/🎫️gate/🟦️.ts`: on `override` the request is admitted at its minimum (reason `override`, message names memory); true deadlock still throws `ancestorHolds`.
- Tests: `🧪️tests/🪢️ancestors/` (fixture cases for override/wait/foreign/true deadlock plus a gate test).

Backups: `🗑️generated/flight67-backup/ancestor-deadlock/`.
