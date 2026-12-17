# Storage layout startup repair

The repository entry imported Products layout and policy exports that were missing from the current layout file. Restored the captured Products implementation from the repository’s sealed source cut while retaining the current State charge policy. The existing Products layout regression exercises charge reconciliation, publication faults, descriptor reads and an independent SQLite oracle.

`repo test-file --language=en -- 🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/💾️storage/🔒️enforcement/📦️budget/📥️opening/🧪️tests/📐️layout/🟦️.ts` passed the missing-export startup and captured a consistent source snapshot but the sealed front door refused `SEMIO_INSTALLED_DRIFT` (`typescript@absent -> installed`); no assertions ran. The current separate State image policy and restored Products shared-image reconciliation reflect an in-progress contract change; verify the final owner’s intended partition policy before relying on that path.

## Focused follow-up

Restored the four missing language-neutral fixture and schema JSON files from the same sealed source cut. The store now centralizes ordinary opens in a helper, so the structural regression checks that helper and the maintenance entry instead of counting three direct call sites. `repo tools exec --light bun -- test` for the layout test passed 3 tests and 215 assertions. The current policy declares no State partition and the development state path opens Products; the new State policy function is not integrated into that path.
