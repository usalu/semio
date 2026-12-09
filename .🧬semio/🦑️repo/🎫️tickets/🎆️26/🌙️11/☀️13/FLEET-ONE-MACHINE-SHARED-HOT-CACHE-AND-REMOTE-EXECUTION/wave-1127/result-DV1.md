ready to land: /Users/ueli/semio-wave-sp/1207/DV1/a (DV1a, precheck OK, queued at line 3 after RX3a and RX3f, no deps)

# DV1: stream-noise divergences of cargo units

## Evidence
14 of the 63 kept unit evidence pairs (`.cache/b/p/m/fleet/cache-server/fleet/evidence/*-unit-*`) differ in `⟨stderr⟩` only. Exact noise, all JSON diagnostics of level `warning`:
- `output of \`xcrun\` while finding MacOSX.sdk` (no code; note `xcrun: error: couldn't create cache file '/var/folders/<x>/T/xcrun_db-<rand>'`): sandbox forbids xcrun's cache file.
- `linker stderr: cc: error: couldn't create cache file ...xcrun_db-<rand>` (code `linker_messages`): the same, quoted by the lint.
- the closing `N warnings emitted` line (`2 warnings emitted` vs none; `1` vs `3` when a genuine warning exists).
The count difference is NOT nondeterminism of the warning set: `3 = 1 genuine + 2 noise` (pair 660d9b11641f); it is exactly the two noise warnings. So no second fix is needed.

## Fix (server side, store stays byte-exact)
`provenanceStreamIdentityV1` (provenance/🟦️.ts) drops, before comparing, every warning diagnostic that matches the declared `PROVENANCE_STREAM_NOISE_V1` (`messagePrefixes`, `codes`, `summary` pattern; mirrored in the fixture `noise`, test asserts equality, oracle reads the fixture). Text (non-JSON) lines get the summary pattern too. Genuine diagnostics, duplicates, errors, other lints still count. The count line is dropped altogether because it is derivable from the remaining diagnostics. Client side deliberately NOT stripped: the stored stream stays what the compiler printed (replay and evidence stay exact); the only effect of a divergence-class pair now is that the later write is accepted as equal instead of refused.

## Proof
- Real evidence: all 14 stream-only unit pairs are equal under the new identity (TS check script, 14/14); before: 0/14 for the noisy ones.
- Fixture: 8 new `streams` rows (3 from real evidence blobs d52090833ac7, 660d9b11641f, sandbox-path variant; text plural count; negatives: changed genuine message, duplicated genuine warning, added error). Independent Python oracle (`🧪️tests/🐍️.py`, `re`/`json` only) `ok streams 14`.
- Red: stage `1207/DV1/a0` (tests only, live code): `repo capacity run --memory=3584 --lang=en -- repo stage test` -> 0 pass 1 fail ("Export named PROVENANCE_STREAM_NOISE_V1 not found"); scratch run earlier showed the behavioural red (stream mismatch on the xcrun case).
- Green: stage `1207/DV1/a`: 8 pass 0 fail 108 expects, "stage test passed in 422 s".
- Precheck on the live queue: `DV1a OK`. Files: provenance/🟦️.ts, tests/🟦️.ts, tests/🐍️.py, tests/🧫️fixtures/🔣️.json.

## Expectation
About 15 % of recent unit divergences (about 35/day) disappear once the cache server restarts on the new code (server-side only, no worker adoption needed). Other stream divergences (different genuine warnings) still count.
