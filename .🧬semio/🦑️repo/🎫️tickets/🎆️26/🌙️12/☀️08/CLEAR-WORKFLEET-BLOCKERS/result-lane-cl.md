# Lane CL: cache role string retention (g1-server cache, pid 92658)

## Root cause (reproduced)
The retained strings are the keys of rows that were removed from the cache index, plus their digest ids.
- `RemoteCacheIndexV1`, `RemoteCacheDigestTableV1` and `RemoteCacheTextTableV1` (`🌐️remote-cache/🗂️index/🟦️.ts`) park every row/id freed while a pass is open (`pause()` ... `resume()`: scan, collect, pin pass, consistency check, staleness judge) and hand parked ids back only when the pass count drops to 0 (`holds===0`).
- The role runs passes that overlap: `pinLive` is started by a 15 s timer after every sidecar write and is not serialized with `collect`/`scan`, and each pass holds across awaits for seconds to minutes on a loaded server. As soon as one pass is always open, `holds` never reaches 0, nothing is reused, and every put allocates a new row id: `names[row]` keeps the 80 byte key string of every row ever removed (`remove` parks the row, `retire` clears `names[row]` only at `resume`), the typed columns grow with `top`, and the digest table allocates two fresh 32 byte ids (slot, ref) per put.
- This matches the evidence: 49 M objects of which 47.6 M strings (a single `names` array and its key strings are one container, no object per string), 4.0 GB external bytes (84 bytes per string = an 80 byte key plus header, plus the grown columns), only 306 k live rows, and no cache owning them (so `shed`/`gc` could not help). `memoryRows()` reported live rows only, which hid it.
- Not the cause (checked, all bounded or cleared): sealed and verifier nonce maps (200 k limit), peer read-through `misses`/`pending`, exchange `done`, claims table and journal, refusal log, provenance rows/journal, ledger hours, CAS `touched`, `holds` pins, lease state, held cache, stall profiler (off, `SEMIO_STALL_PROFILE` unset in the live env), request paths (measured below).

## Reproduction (no touch of the live process)
- Request load through the real server (token auth and sealed+signed fleet path, 1.5 k to 2 k requests per kind: miss, hit, put, head, nx) retains 0.7 to 5.4 strings per request, no unbounded growth; 3000-row store with repeated `refresh`/`collect`/`pinLive`/read passes retains 0 strings per row per pass. So per-request and per-pass code is clean.
- Overlapping passes on the index (always one pass open, 100 live rows, 20 000 puts): before the fix `extent=20000 digests.extent=40000 strings+=21069`; after the fix `extent` and digest extent stay within `live + 3*perRound`.
- The live successor (pid 35460) has 5 to 7 strings per row after 10 min, consistent with the leak needing hours of continuous puts under pass overlap.

## Fix
- `RemoteCacheParkingV1` (`🗂️index/🟦️.ts`): a pass is a token; an id freed while passes are open is stamped, and given out again as soon as every pass that was open when it was freed has ended. Overlapping passes therefore delay reuse only by the length of the older passes. Used by the digest table, the text table and the index rows.
- API (no shim): `pause()` returns the pass token(s) (`RemoteCacheIndexPassV1` for the index) and `resume(pass)` takes it. Callers updated: five in `💾️store/🟦️.ts`, one in `🏷️retention/🍂️staleness/🟦️.ts`.
- Observability: `memoryRows()` (the `memory-facts.json` of the role) now also carries `rowExtent`, `rowsParked`, `digestExtent`, `pathExtent`, so the next process shows a retained id space at once (`rowExtent` far above `index` is this leak).
- The `recycleAfterSeconds` handover of disk-o stays as the declared bound; the fix removes the need for it in steady state. The running pid keeps the old code until the sidecar restarts.

## Tests
- New `🗂️index/🧪️tests/🧠️overlapping-passes/🟦️.ts` (3 pass): extent, digest extent, parked count and string count bounded across 400 rounds with a pass always open (deterministic counts), the same extents equal an independent Python model (`🐍️oracle/🐍️.py`, fixtures `🧫️fixtures/🔣️.json`), and the reuse rule (not reused during the pass, reused after the older passes end).
- Existing index tests updated to the token API: `🗂️index/🧪️tests/🟦️.ts` 6 pass.
- `repo typecheck` of the four touched files: passed (the 19 errors elsewhere belong to peers).
- `💾️store/🧪️tests/🧠️bounded` 3 files pass (bounded, pin-steady, pass-working-set). `🏷️retention/🧪️tests/🟦️.ts`: 17 pass, 1 fail ("dry-run only records ... off judges nothing", expects no `.retention` directory in an `off` store, got one); that assertion concerns the directory, not ids, and the file was not touched by this lane; I did not confirm it against a baseline without my change.

## Files
Changed: `🌐️remote-cache/🗂️index/🟦️.ts`, `🌐️remote-cache/💾️store/🟦️.ts`, `🌐️remote-cache/🏷️retention/🍂️staleness/🟦️.ts`, `🌐️remote-cache/🗂️index/🧪️tests/🟦️.ts`.
Created: `🌐️remote-cache/🗂️index/🧪️tests/🧠️overlapping-passes/{🟦️.ts,🐍️oracle/🐍️.py,🧫️fixtures/🔣️.json}`.
(All under `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/`.)

## Follow-up: `🏷️retention/🧪️tests` "off judges nothing" failure
- Proof it is not my change: I copied `🌐️remote-cache` into `🗑️generated/lane-cl/head/` (siblings symlinked), overwrote the four touched files with `git show HEAD:<path>`, and ran the suite there with `repo tools exec bun -- test`: HEAD fails the same way (17 pass, 1 fail, same assertion). `repo test-file` could not run the copy (it resolves 0 files under the ticket path), so the direct bun run through the tool registry was used.
- Real defect: the test asserted that an `off` store has no `.retention` folder. Since the restart-snapshot change (incident 12/05, `📸️snapshot`, file `.retention/index.snapshot.jsonl`, written at close for every store), that folder legitimately exists in every store. Last store commits: 96fec9c850d (12/07), 3093924cda3, c7d39e7de94; `repo claim who` shows no current owner.
- Fix (test only, the store is correct): the assertion now checks that `off` keeps no staleness state (`.retention/sweeps.jsonl`, `.retention/retired.json` absent). File: `🌐️remote-cache/🏷️retention/🧪️tests/🟦️.ts`.
- Result: `repo test-file` on that suite: passed (18 tests). `head/` deleted.
