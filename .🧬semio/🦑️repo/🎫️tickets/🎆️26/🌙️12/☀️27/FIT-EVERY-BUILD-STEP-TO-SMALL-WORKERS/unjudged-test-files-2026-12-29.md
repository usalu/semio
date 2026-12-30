# 🥒️ Test files that count as run but are never judged (29 December, 07:57)
Rule (read, `🔬️test-file/🟦️.ts`, `testFileCaseV1`): `🧪️tests/<case>/🟦️.ts` beside a `🥒️.feature` is run as a case. Without `defineTestAdapter` it ends as "not verified". Seen for planned-grant; inferred for the others. Searched: `🧰️framework` whole, 398 case folders; not `✏️s`, not `🌎️hub`. 10 files, about 72 tests; the list went to fast-landings.
A first count of 21 was wrong: it took every `.feature` in the same folder for this rule.
