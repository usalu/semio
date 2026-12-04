ready to land: /Users/ueli/semio-wave-sp/1203/PB1b/stage (restaged as PB1b on live by WS4, 12/04)

# PB1 (wave 1203/12): graph publication tests refused with "Input manifest does not match the admitted key"

Queued as `PB1 ... IM1,WS3` (store file stacks on IM1; the publication file stacks on WS3, which rewrote the same line).

## Root cause (measured)
On a clean environment the live tree passes 8 of 8 (overlay run, no change). The failures appear only when the test process carries the harness's own input manifest (`SEMIO_INPUT_MANIFEST`, `SEMIO_INPUT_MANIFEST_KEY`, `SEMIO_SOURCE_SNAPSHOT_LIVE_ROOT`, as exported by a snapshot-run harness such as `repo stage test`). Reproduced with a deliberately foreign manifest: 5 of 8 red, first failure the quoted message, the rest cascade ("first failure ... original admission closed"; the "original stage continuation refused" text is that cascade closing the stage test, not a stage race). Two leaks, both needed:
1. Product: `publishGraphGeneration` gated on `{...process.env,...value.environment}`. The publisher runs in a long-lived daemon whose ambient environment belongs to whichever build started it, so a foreign manifest and key gated an unrelated caller. The caller environment (`value.environment`) is the only admitted source.
2. Fixture: `withNxGraphFixtureV1` built its private caller as `{...process.env,...}`, inheriting the harness manifest. A fixture is a private caller and must not inherit the build's own manifest.
The manifest key derivation itself is sound (Python replay agrees).

## Change (schema-first, names from the manifest policy `📜️manifest/🔣️.json`)
- `publication/🟦️.ts` (on WS3's version): `gateEnvironment=value.environment` (no `process.env`). On live (no WS3) it is `retainManifestGateV1(value.environment)`; that live-based form is what the overlay proof ran.
- `📥️store/🟦️.ts` (on IM1's version): `withoutInputManifestV1` drops the policy's three environment names; used for the fixture environment.

## Tests (independent Python oracle)
- `📥️store/🧪️tests/🌍️ambient.test.ts` + `🐍️ambient.py` + fixtures (schema-validated, 5 cases): scrub agrees with the Python replay of the policy. Red when scrub is a no-op, green with it.
- `publication/🧪️tests/🌍️foreign-manifest.test.ts` + `🐍️foreign-manifest.py` + fixtures: real fixture publication with a foreign manifest in the ambient process environment; Python derives both keys (they differ). Red before (exact quoted error), green after (3 pass).
- Existing `publication/🧪️tests/🟦️.ts` under a poisoned environment: 5 of 8 red before, 8 of 8 green with both fixes (overlay on current live + IM1 files). Clean environment: 8 of 8 before and after.

## Caveats
- The WS3-based publication file is a one-line edit of WS3's staged file and was not run on top of WS3 (WS3 needs FR1, U3c, H461, H445A0c); the identical change on live was proven.
- Not typechecked as a separate pass; all touched files load and run under bun in the overlay.
- Process note: at 21:18 I briefly edited the live publication file (reverted the same minute; live hash is the original again, a landing replaced it). Nothing else touched live.
- Leftovers: overlay `~/.l/3f08/boot-PB1` deleted, nothing running.


## PB1b restage on live (12/04, WS4)
- WS3 is gone and live's publication file has no manifest gate and no `process.env` merge (the leak the old publication edit fixed does not exist on live), so the publication edit is DROPPED: PB1b holds only the store fixture scrub (stacks on IM1; base is IM1's staged file) plus the tests. Live bytes are the base where a live file is edited (none: the publication file is untouched).
- Proof (one overlay, live + PB1b + IM1's store schema and test, nice 10, `BUN_RUNTIME_TRANSPILER_CACHE_PATH=0` because bun's transpile cache held another lane's overlay path): ambient scrub test 1/1 (Python replay agrees), foreign-manifest publication test 3/3 against live's publication with a foreign manifest in the process environment. Overlay deleted.
- Queue: `PB1b ... IM1,WS4` replaces the PB1 line.