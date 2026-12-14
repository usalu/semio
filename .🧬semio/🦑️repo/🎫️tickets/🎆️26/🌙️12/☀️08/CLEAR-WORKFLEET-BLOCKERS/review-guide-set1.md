# Review guide: set 1 (`set-owner-records.patch`) and set 2 (`set-observation-peer-races.patch`)

Order: set 2 first, then set 1 (set 1 writes concurrently into one shared directory; without set 2 concurrent writers fail). Rollback: `rollback-sets.sh [--apply]` in the AUT scratch folder (reverse patch, set 1 first). Paths below are relative to `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`.

## Rule 1: one shared record directory for all selections (np records live unscoped in the `canonical` group)
- `🏗️build/📥️inputs/💾️storage/🟨️.mjs`, `.d.mts`: owner-record paths are admitted without a scope; `shared` parameter of the data and writer directories.
- `🏗️build/📥️inputs/💾️storage/🧬️schema/🔣️.json`: `OwnerRecordPath` grammar and `OwnerRecordShare` (40 %); the generic `OptionalPath` regex takes the new np stem.
- `🏗️build/📥️inputs/🟨️.mjs`: adoption of a staged record goes to the shared directory.
- `🏗️build/🕸️graph/📥️inference/📍️coordinates/🟨️.mjs`, `📦️project-nodes/🟨️.mjs` (`ownerRecordDirectory`): readers and writers use it.

## Rule 2: the record name carries the owner and the selection facts
- `📦️project-nodes/📋️present/🟨️.mjs`, `.d.mts`, schema: `ownerRecordKeyV1(root, selection)` = owner digest, dash, selection digest; `ownerRecordOwnerKeyV1`; census takes `selectionOf`.
- `📦️project-nodes/🟨️.mjs`: `ownerCacheKeyV1`, `ownerSelectionFactsV1`, every record path, `cacheKey` of jobs.
- Tests: `👁️observation/🧪️tests/🔀️alternating-selections` (A,B,A,B: 12,12,0,0), present suite plus Python oracle, owner-key-text, pool-admission.

## Rule 3: retirement never removes a record a running reader holds, and bounds the number of records
- `⚡️caching/…/🧾️closures/🗂️members/🔎️scan/🟦️.ts`: pins per owner (`np/<24 hex>`), `unitPinnedV1` keeps shared records while a read is in flight, share-first retirement (`overShare`), np sweep pattern, retirement unit regex.
- `🧾️closures/🗂️members/🟨️.mjs`, `🧾️closures/🏷️names/🟦️.ts`: classification of the new stem (kind, fleet marker).
- `🏗️build/🕸️graph/🩹️closure-repair/🟨️.mjs`: repair also scans the shared directory.
- Tests: `🗂️members/🧪️tests/🤝️shared-owner-records`, `♻️lru` (pin of a second selection), scan, supersede.

## Rule 4: two writers of one record never fail (set 2)
- `🏗️build/👁️observation/🟨️.mjs`: settle retry (10/40/160 ms) when a peer replaced a leaf between stat and open (`replacedByPeer`); an absent-coordinate that reappears is the peer's equal content and is accepted.
- Tests: `🍂️leaf-race` (3 new, including other bytes are still refused), `🔁️restart-reuse` (separate processes, four concurrent writers).

## Mechanical changes (check by sampling, no logic)
- Hard-coded np names in tests and fixtures got `-aaaaaaaaaaaa` (ledger.json, storage tests json, farm tests json and py, fixtures, members cases.json with recomputed seals via `memberCheckV1`).
- Test fixes for live failures: supersede and resolve start the closure worker with `--experimental-transform-types`; the members storage test compares the source without whitespace; present refuses an unsupported language.

## After installation run live
`repo test-file` on: ledger, storage tests, owner-records, farm suite, native-scope, optional-cache, lru, scan, supersede, resolve, members, present, restart-reuse, alternating-selections; then `measure-second-selection.sh after`.
