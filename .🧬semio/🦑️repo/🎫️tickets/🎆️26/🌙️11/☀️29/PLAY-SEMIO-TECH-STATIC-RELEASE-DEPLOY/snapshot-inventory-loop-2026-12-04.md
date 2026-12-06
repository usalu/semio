# Snapshot-mode graph inventory churn (2026-12-04)

## Observation
`repo run ...:build --source=snapshot` captured lane `source-bf30dda1`. The capture notice said "taken while others kept editing ... the set may mix two moments", i.e. the receipt had `consistent: false`. The graph read then ran rounds 1..3 ("Inventory round N ... same owners dirty N round(s) in a row") over a 127k-observation walk per attempt, minutes each, 25+ minutes in total.

## Root cause
`snapshotPlanRootsV1` (`📸️snapshot/📌️read/🟦️.ts`) returned the plain root (no bound snapshot) whenever `receipt.consistent` was false, for both receipt modes. In `root` mode the command's checkout IS the lane and the receipt/marker env is still set, so the lane is held and cannot move; "inconsistent" only says the files may mix two live moments. Without the bound snapshot the load had `sourceRoot === undefined`, so `settleInventoryRoundsV1` ran with `immutable: false` (live-follow): a remembered fact (owner checkpoint/memo of the live tree) naming the new live `project.json`, a member the lane never held, was forgotten in memory only (the persisted forget exists only with `sourceRoot`), restored again by the next attempt, and kept the same 17 owners dirty for the whole streak (3 rounds, each a full walk) before sealing as volatile. The git fsmonitor error is unrelated: the inventory does not use git.

## Fix
`snapshotPlanRootsV1`: a consistent cut is required only for `digest` mode (command runs on the live tree). A `root`-mode receipt whose lane is the requested root and whose digest matches the marker always binds: graph read is immutable, a remembered live member is dropped once against the snapshot and the read continues (no pause, no volatile).

## Non-converging live runs
Already bounded and deterministic: same dirty owners `inventoryVolatileRounds` (3) in a row, or `inventoryRounds` (4) rounds, seal the inventory with the moving paths named volatile (bilingual `[graph-volatile]` line); a failure that names only tolerated paths ends at once; beyond `2*inventoryRounds` the read fails or runs lenient. No change needed.

## Tests
- `📸️snapshot/📌️read/🧪️tests/🔣️.json` new row: inconsistent root-mode lane binds (workspace stays live); the existing row "an inconsistent cut binds nothing" (digest mode) still holds.
- Python oracle `🐍️.py` updated independently (`consistent or frozen`).
- Immutable round behaviour: `🕸️graph/📥️load/🔁️inventory-rounds/🧪️tests`.
