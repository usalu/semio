ready to land: /Users/ueli/semio-wave-sp/1204/SG1/stage as SG1b (queued after FX18, precheck OK; FX18 itself is not queued yet, so SG1b waits until FX18 is on queue.txt and lands)

# RS55 (12/05): SG1 refused at 10:27 -> SG1b

## Classification of the three failures in land-SG1.txt
1. Caching suite-law (3 tests): LIVE red, not SG1's. SG1 touches only 5 files under process/routing/invocation; the failing causes are caching test-table drift: 3 unrouted test files (import-gate, cargo manifest-gate, cargo primary), `budget/tests/reader.ts` imported by another test file, and storage-compiler `native-compiler/windows/tests` spawning processes with a 15 s budget. Owner: FX18 (`/Users/ueli/semio-wave-sp/1205/FX18/stage`, id FX18, after LR2a,FX15; title names exactly these four causes). Fix: SG1b `after` = FX18.
2. Platforms of every suite: LIVE red (the land itself printed "red on the live tree too"): `caching/graph-publication` and `caching/artifacts` platform declarations vs evidence. Same FX18 stage (it edits process/testing/suites/json and caching/suites json). Covered by the same `after`.
3. "Bounded physical Source revision required: ...build/arguments/schema/json": INCIDENT. The baseline run of the caching suite crashed between tests during the 08:13-09:39 hard-link window (GT1/RT2 os.link). Confirmed environmental: live has 0 files with nlink>1 under the build arguments and process modules; the same suite runs clean in the proof overlay. (FX18g, a separate private stage, additionally stops a crashed live baseline from being blamed; not required here.)
SG1's own red: none.

## Restage
All 5 SG1 bases equal current live (sha256 checked), so no content change was needed; SG1 -> SG1b means id bump + `"after":["FX18"]` in stage.json (atomic) and the queue line `SG1b /Users/ueli/semio-wave-sp/1204/SG1/stage FX18` appended atomically (train.log: only TC1k in flight, no SG1 path). Nobody named SG1 in an `after` column.

## Proof (ST1 `repo stage chain`, overlay st-SG1-a55a78 on boot-RS55, nice 15, transpiler cache off, direct bun --timeout 120000, SEMIO_TEST_PYTHON_BINARY=python3.14.4)
- Chain of 17 stages (H440i N7g CL1b S2b FS1b F1a2 TC1k SR2i LR2a JH1c SI1e LT2b FX7 FX9b FX15 FX18 SG1b), 517 files differ from live, built with `--keep-going` because the chain truly conflicts at two predecessors that are not mine: LR2a (caching/cargo/units/descriptor/selection/configuration/ts) and LT2b (operations/catalog.json). Neither is a file of SG1b or of the tests below. Private queue copy: `/Users/ueli/semio-wave-sp/1205/RS55/queue-private.txt` (live queue plus FX18 and SG1b).
- caching/suites test 5 pass 0 fail (was 3 red); process/testing/suites/platforms test 8 pass 0 fail; process/testing/suites test 10 pass 0 fail; SG1 progress test 28 pass 0 fail.
- Stage-restricted typecheck of the 2 SG1 .ts files: passed, 228 files, 1 error elsewhere not counted (1155 s).
- Precheck: `SG1b OK`.

## Risk
If FX18 never reaches queue.txt, SG1b blocks (an `after` id that never lands). FX18's owner should queue FX18 (private queue line there: `FX18 .../1205/FX18/stage LR2a,FX15`). Overlays boot-RS55 and st-SG1-a55a78 deleted.
