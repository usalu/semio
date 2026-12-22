# Replica Blind Journal Repair

The tiers schema lacked `BlindPutPolicy` while its live TypeScript consumer needed `journalLookupMinimum`; it also lacked the closed definitions and fixture properties for the authored blind-put, publish-base and content-run vectors. Added those definitions to `🎣️tiers/🧬️schema/🔣️.json`, using minimum 1 to consult the journal on every blind put rather than bypass stale-copy detection. This conservative policy can increase journal scanning work. `🎣️tiers/🧪️tests/blind-policy.test.ts` validates the complete neutral fixture with Ajv and checks the threshold with SQLite.

The replica also imported missing `🔁️replica/🕳️blind-journal/🟦️.ts`. The restored implementation folds existing journal reader snapshots in batches, uses the authored tier verdicts, holds blind puts on an unreadable or missing store, propagates cancellation and content-run failures, and accepts an empty existing store. Its real-journal test is `🕳️blind-journal/🧪️tests/🟦️.test.ts`. Focused run `20261220T171355177Z-39544-bfbj81` passed both tests with 13 assertions. The independent Python tier oracle returned 272 vectors, zero mismatches (`20261220T171210297Z-34205-c1fywb`; numpy and jsonschema unavailable, so their optional checks skipped).

The full tiers suite progressed past the missing module but still fails at a separate `roleClosureV1` export (`20261220T171109257Z-33816-ec4ebb`). Its owner is shared-worktree resilience seal-role attestation: the support module lacks the function and two types, the schema lacks `SealRolesPolicy`, and the referenced role-closure vectors are absent. It guards source completeness and cannot be safely stubbed. The currently running protected launcher already passed the relevant earlier cut; a fresh route importing resilience may encounter the gap.


## Role closure recheck (18:28 UTC)

The roleClosureV1 implementation, SealRolesPolicy and neutral vectors arrived from a concurrent replica. The existing focused role-closure tests passed (20261220T182816483Z-98869-wtb1jl: 3 tests, 18 assertions), including missing imports and literal reads, optional imports, seal replacement, and the actual worktree closure. No attestation implementation was changed.

The full tiers suite no longer has the roleClosure import error. Its first run exposed a newer fileBeforeApplies fixture missing from the closed fixture schema (20261220T182824485Z-99053-bqnd7d: 558 passed, 2 failed). Added FileBeforeApplyCase and its required fixture array to 🎣️tiers/🧬️schema/🔣️.json. The suite now passes 560 tests and 861 assertions, including the independent Python jsonschema and numpy oracle (20261220T182855058Z-99762-ukwh5k).
