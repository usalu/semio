# graph-plan nested in a build refused as ancestor deadlock (2026-12-14)

Root cause: `hostAncestorDeadlockV1` refused a nested request whenever only its ancestors ran and it had waited `load.overrideAfterMilliseconds` (about 121 s). The decision's own override (admit at the minimum when nothing else runs) never fires for a nested request, because the enclosing grant counts as active. So the machine's memory stayed foreign-held (spare 480 MB, 2048 MB asked, 6.8 GB raw available) and the gate threw ancestorHolds although the fixture states "only ancestors run: after the override time it overrides, foreign memory never refuses it".

Fix: the deadlock verdict is only `minimum > budget - ancestors` now; new pure `hostAncestorOverrideV1` (decision) is applied by the gate: only ancestors run, memory wait, no soft stop, not quiet/elastic, waited the override time, minimum fits the sampled available memory -> admitted with reason override.

Tests: `host-capacity/tests/ancestors` (fixture laws plus the exact 6817/512/2048/121 s numbers, plus a gate test). Unrelated pre-existing oracle failures: followup, upgrade, equivalence, blockers.
