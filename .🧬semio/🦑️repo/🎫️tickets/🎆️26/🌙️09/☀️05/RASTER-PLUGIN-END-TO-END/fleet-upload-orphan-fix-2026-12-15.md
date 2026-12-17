# Orphaned fleet-upload worker blocked the Rust image (2026-12-15)

## Cause
- `startUploaderV1` spawned `bun <script> --semio-unit-cache fleet-upload --root <cache root>` detached, with cwd = the cache root, which is the mounted Rust image (`.cache/b/r/m/u`). The script was the sealed copy below `<root>/sealed/...`, also on the image. A separate comment claimed "start in the cache root" avoids the problem: wrong, the root is on the image.
- The drain loop never ended while the fleet was down: with `client.state()==="down"` it reset `quietSince` and polled every 2 s, so the idle bound never applied. Per-request timeouts existed, but nothing bounded the process. The worker lived 37 h with parent 1.
- `driveImageDrainV1` swallowed the busy detach into `growElasticImageToV1` -> `false` -> "refused", naming no holder.

## Fix
Uploader (`unit-cache/🛰️fleet/📤️uploader/🟦️.ts`, schema `🧬️schema/🔣️.json`):
- Spawn options: cwd = `os.tmpdir()`, `detached:false` (process group of the parent), no stdio. `uploaderSpawnOptionsV1(env)` lost its `root` argument.
- Script never from the image: `workerScriptV1` maps a sealed copy to the live copy under `<workspace>/🧰️framework/...`; with none, no worker starts.
- No start while the fleet outage is recorded (client state `down`).
- Fast health gate: before looping, with a non-empty spool, one probe (`hasBlob` of a fixed digest; the empty-digest short-circuits locally) under `uploader.healthMilliseconds` (3 s). Unreachable (and not "denied") -> counted/recorded as `uploader-fleet-unreachable` event and skip reason, jobs stay in the spool, lock released, exit.
- Outage bound: down for `uploader.downMilliseconds` (60 s) while idle -> `uploader-fleet-down`, exit.
- Overall deadline: `uploader.lifetimeMilliseconds` (1 h, `SEMIO_UNIT_CACHE_UPLOADER_LIFETIME_MS`) -> `uploader-lifetime-ended`, exit; the sidecar/next compile starts a fresh worker. Running jobs stay bounded by `jobMilliseconds`.
- Handle: the idle worker keeps no file handle on the image beyond its lock/state files, which are used only transiently.

Drain (`🏗️build/🧹️cache-gc/🚰️drain/🟦️.ts`; note: `driveImageDrainV1` lives here, not in `🪜️growth`):
- `stretchNamingHoldersV1`: stretch; if not done, list holders (lsof via the detach port, `ps` for full command line). Own background jobs (`--semio-unit-cache fleet-upload`) are stopped (`stopProcessV1`: SIGTERM, 5 s grace, then SIGKILL) and the stretch is retried once. Remaining holders are named in the bilingual refusal line ("holders: pid N cmd" / "Halter: pid N cmd"). Foreign holders are never stopped.

## Tests (bun, passing)
- `unit-cache/🛰️fleet/📤️uploader/🧪️tests/🟦️.ts` (18 pass): spawn options not detached and outside the image; `workerScriptV1`; unreachable fleet (`127.0.0.1:1`) ends within health gate + 2 s with the job kept, lock released, event recorded; bounds nest. Existing credential/denied test kept green (401 is not "unreachable").
- `🚰️drain/🧪️tests/🟦️.ts` (7 pass): own-job detection, success path, stop + single retry, foreign holder named and untouched, retry only once, unreadable census, real SIGTERM stop.
- Not run: cargo builds, typecheck. `fleet/🧪️tests/🟦️.ts` fails at load on an unrelated "Scratch Cargo workspace" error from the locally modified `.cargo/config.toml`.

## Files
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/⚡️caching/🦀️cargo/🗃️unit-cache/🛰️fleet/📤️uploader/🟦️.ts` and `🧪️tests/🟦️.ts`
- `.../🛰️fleet/🧬️schema/🔣️.json` (healthMilliseconds, downMilliseconds, lifetimeMilliseconds)
- `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🧹️cache-gc/🚰️drain/🟦️.ts` and new `🧪️tests/🟦️.ts`

## Reinstall
Yes, reinstall `repo` is needed for `repo cache gc --idle` to pick up the drain change if the binary embeds the TS; the uploader change takes effect when the next sealed snapshot is made (live tree). I did not reinstall.
