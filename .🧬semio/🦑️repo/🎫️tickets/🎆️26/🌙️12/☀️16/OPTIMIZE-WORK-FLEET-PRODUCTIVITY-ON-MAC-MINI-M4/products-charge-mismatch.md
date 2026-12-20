# Products charge mismatch on g1-m16 ("Original cache charge disagrees with global policy")

## Which value disagrees with which
- Throw sites: `repositoryCacheStoreReservationV1` (`store/🎟️reservation/🟦️.ts`, `quote()`: receipt `products.json` `bytes` against `artifactBytes` = Products `maximumArtifactBytes` minus held persistent-State rows) and `requireRepositoryProductsChargeV1` (`store/🟦️.ts`, exact mode: receipt bytes against the whole `maximumArtifactBytes`). Same text.
- The policy side is derived from the budget, which reads the capacity pinned by the Products image (`image.json`): m16 `p` = 16106127360 B, artifact cap 16105078784 (capacity minus 1 MiB). The declared 24 GiB (25769803776 / 25768755200) is not used for a born image.
- The receipt side is whatever was quoted when `products.json` was written; its value on m16 could not be read (no peer shell). The mismatch is receipt bytes != 16105078784 (a quote from another size, e.g. the declared 25768755200 or a pre-refit size).
- Root cause: the receipt is written only at first reservation and re-quoted only by `requoteReleasedRepositoryProductsChargeV1`, which has no production caller and needs a State release proof. Any later change of the recorded capacity (host-share refit, growth, rebirth) left the receipt behind; every opening then refused, so it never healed. Non-Products partitions had the same dead end (collector only reports drifts).

## Fix
- One function decides: `repositoryCacheChargeVerdictV1` (pure: agrees | free | held | foreign) and `healRepositoryCacheChargeV1` (re-quote from the recorded capacity), both in `store/🎟️reservation/🟦️.ts`. All capacity-changing causes converge at the opening, where `openHealedRepositoryCacheStoreImageV1` (`store/🟦️.ts`) runs it for every Store opening except removal-only.
- Free (no persistent-State row, no unsettled row), verdict re-judged under whole-image exclusive custody: journal envelope and receipt are re-quoted, EN/DE audit line, image reopened. Held, foreign or busy: untouched; the reservation refuses with the typed text `storage.original-cache-charge-disagrees-with-global-policy`, now with `{partition}`, `{receipt}`, `{policy}` in EN and DE (`⚡️caching/📖️texts/🔣️.json`; both throw sites pass the values).

## Files
- store/🎟️reservation/🟦️.ts, store/🟦️.ts, ⚡️caching/📖️texts/🔣️.json
- new: store/🎟️reservation/🧪️tests/heal.json, heal.test.ts (10 verdict vectors with SQLite oracle; 6 heal scenarios; EN/DE refusal values)

## Tests
- heal.test.ts 2 pass; charge, charge-drifts, retirement-reservations, startup-import, reservation (all 4 files), store tests, elastic-charge, host-share, receipt-read, host-fit: 33 pass in one batch. Failures not mine: texts "reset.current-intent-changed is unused" (concurrent edit by another agent), and a shared-process cascade ("Build test receiver admission closed") that passes alone (3 pass).
- Typecheck of the 3 touched files: no error in my lines; one TS2532 at store/🟦️.ts:374 (`partitions[id]`, not mine).

## On m16
After this code is adopted, the next dependencies retry self-heals the receipt if no State holds it and no other process uses the Products image; otherwise the refusal names both values.
