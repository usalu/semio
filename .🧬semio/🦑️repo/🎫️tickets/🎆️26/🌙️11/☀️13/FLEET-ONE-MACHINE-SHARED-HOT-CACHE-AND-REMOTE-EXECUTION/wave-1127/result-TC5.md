ready to land: TC1o (restaged from TC1n; queue head, solo, precheck prints `TC1o OK`)

# TC5 (12/05 20:25): why TC1n was refused, and TC1o

## Which gate failed
Only `typecheck` (268 s). Tests and suite-law passed. The caching table tests (coverage vs the Python oracle, budget classes "storage-compiler starts processes in `💾️storage/.../🪟️windows/🧪️tests/🟦️.ts`", no test imports another) and the other test reds were all recorded by the land as "red on the live tree too". They are live reds, not stage-caused, and did not refuse the land.

## Cause: the stage
The refused row was `resident/🧪️tests/🪫️reservation-shrink/🟦️.ts(133,89)` TS2769. That file imports `slice-pool/🟨️.d.mts`, which TC1n updates (it now declares `sliceQuietSinceV1`). Before, the call was untyped and line 133 had no error. After the stage the `toBe(expected)` argument is `string|number|null` (a JSON tuple element), so line 133 became a second error next to the live one on line 132. The baseline excuses a live diagnostic only once, so the second copy counted as new. The stage's own declaration fix exposed a latent test typing flaw, and nobody had run tsc on this importer.

## Fix (TC1o)
- `reservation-shrink/🟦️.ts` (in the stage now): `for(const [phase,key,observed,quiet] of retry.quietClock){const expected=quiet as number|null;` which clears both lines (132 and 133).
- Six stage files drifted from live (service host `.d.mts`, typecheck `🔣️.json`, `🟦️.ts` and test, plan test, build-producer test). All six merged three-way clean (`git merge-file`), bases rewritten to the current live bytes.
- `stage.json` id TC1o, 34 files (32 bases + 2 new `.d.mts`). Stage: `/Users/ueli/semio-wave-sp/1205/TC5/TC1o/stage`.

## Proof (chain: 12 stages in flight or ahead plus TC1o, 509 files differ from live, 12 merged three-way, 0 forced; boot overlay holding ST1; nice 15 via proof-slot.sh; transpiler cache off)
- tsc (`landTypecheckV1` over the 28 stage `.ts` files on the chain overlay): `passed, 46 files (18 importers), 9 errors elsewhere not counted, 173 s`. The `reservation-shrink` error is gone. (The 9 elsewhere are worker-memory 3, slice-orphan 4, snapshot read 1, the live reds.)
- Tests, direct bun, `--timeout 120000`, pinned python 3.14.4: `reservation-shrink` 7 pass 0 fail (the new file in the stage). Caching suites test: the same 3 live reds as before (suite agreement, no test imports a test, budget class of the `windows` test file), none new. Typecheck tests: 40 pass, 2 fail (declaration scanner, DRIFT LAW), the same as on live (PV2).
- Not run: the other 23 stage tests, unchanged since PV2/PV3 (green or live-red there).

## Queue (one atomic write, tmp + os.replace)
- `TC1o` inserted as the first line of `queue.txt` and renamed in `solo.txt`.
- `after` rewritten from TC1n: H445A0p (still HOLD-PV3), U6e, LR1b, FR1e, A2f. No line named TC1m any more.
- Precheck: `TC1o OK`. The whole queue does not print a bare OK: GI1i, TY2f, H461i, H478g, L5c, G1n, N7e, A1l, F3b7 and others are listed, and they were listed the same way before my write (checked against a copy of the queue from before it). They conflict with live, not with TC1o.

## Notes
- Remaining real defect on live: the `windows` test file of the native compiler spawns processes but its suite row has a budget below `quick`. A live red, not blocking, left for the owner of the caching suite table.
- No live file touched. Overlays `boot-TC5` and `st-TC1b-8c442e` deleted. Scratch (stage, scripts, logs) is in `/Users/ueli/semio-wave-sp/1205/TC5`.
