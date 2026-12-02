ready to land: /Users/ueli/semio-wave-sp/1201/H414/stage (READY, train checks; independent, 4 files + 2 tests; base hashes = live at 02:20 12/01)

# H414: the 507 steady state of the content store (12/01 02:2x)

## 1. Measured now (`repo cache cas status`, census.json 02:11)
- Store 46.6-48.9 GiB of 57 GiB cap (81-86 %), partition 72.6 % used: NOT above 90 %, no gc run (step 3 of the brief not needed). The stopgap `T/🧰️scripts/cas-tick/run.sh` is not running (36 rounds ended; last entry 18:46 11/30: freed 11-20 GiB each round while the volume sat at 84-90 %).
- One pin holder: `remote-cache-live-3926` (cache server started 02:09, replaced every ~15 min by code restarts) = 43.3 GiB (104 556 objects, 0 entries yet: restored/adopted pins before the index read), 76 % of the cap; policy `blobSharePercent 50` (28.5 GiB) is overruled by the retention need (`needBytes` raises the share up to the cap), and the room rule left only `headroomPercent 8` = 4.6 GiB.
- Others in the same census: held 0.32, leased 0.27, young 3.65, unreferenced 1.06, expired 0.35 GiB. In-flight uploads (young + unreferenced + expired = 5.1 GiB) exceed the 4.6 GiB headroom: pins + others + in-flight > cap - reserve, and the collector may take nothing pinned. That is the 507 steady state (H406 saw 50.8 of 53.7 GB).

## 2. What already existed (landed 11/30: H324 pin-budget, H367 volume cap, H395 watermark)
Pins already bounded by ONE ceiling (the blob bound), newest entries first, superseded graph blobs released after 1800 s, evicted/released blobs reclaimed in the same pass, `relieve()` on every 507 starts a collection, watermark trigger on writes. Missing: the bound's headroom was a fixed 8 % and ignored what the fleet actually uploads, so the pins never shrank when uploads outgrew it.

## 3. Fix (stage)
- `remote-cache/⚖️pin-budget/🟦️.ts`: `remoteCacheBoundV1` takes optional `census.transientBytes`; headroom = max(headroomPercent of cap, transientBytes); the floor still holds (never below `floorPercent`), the share still caps it. No budget raised, no policy field added.
- `🖥️server/🟦️.ts`: `remoteCacheBlobBoundV1` passes `young + unreferenced + expired` of the fresh census. Effect: the next pin pass (15 s after a put, every collection, every `relieve()` after a 507) ceilings the pins at cap - others - in-flight; pins no longer fitting are released and reclaimed in the same pass.
- Schema description (en/de) updated. Tests: pin-budget test (incident numbers 57 GiB cap: old bound allowed pins+others+transient > cap, new one <= cap; floor; small transient keeps the percentage), blob-bound test with a real census file (young 10 + unreferenced 4 + expired 2 GiB -> 84 GiB bound), the Python oracle (`🐍️.py`) extended with `transientBytes` on 320 seeded bounds (70 % of them with transient).

## 4. Proof (what ran where)
APFS-cloned overlay of the framework on the coordinator, `nice -n 10`, load 44, one process: pin-budget + blob-bound tests 15/0 (oracle ran, python present); store `pin-ceiling` + server tests 13/0. Overlay deleted. Never ran: typecheck (train), `repo land check` (addendum 02:15), live server with the stage, other platforms. Measure after landing: `repo cache cas status` pin row stays <= cap - young - unreferenced - expired - others; "Insufficient storage" lines in `.cache/f/sidecars/build-cache.log` stop.
