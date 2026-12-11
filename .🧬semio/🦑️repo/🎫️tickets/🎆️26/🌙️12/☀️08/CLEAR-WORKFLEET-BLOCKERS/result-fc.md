# Lane FC: graph headroom, unauthorized circuit, disk floor, m12 (12/10 07:20-07:55)

Root `R` = `🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/`. Scratch: `🗑️generated/fc/`.

## Done
1. g1-m08 "Authenticated graph cache cannot fund required physical headroom"
   - Check: `R⚡️caching/💾️storage/🔒️enforcement/📦️budget/🕸️graph/📏️headroom/🟦️.ts` (`recoverBuildGraphImageHeadroomHeldV1`). The measure is the free space INSIDE the graph image (`.cache/b/g`, elastic 6 GiB minimum), not the host disk: 0.68 GiB free of a 1 GiB need, nothing retirable (0 B retired). It cannot grow because the host has only 11 GiB free (elastic grow floor).
   - Cause of the stage failure: the throw happened inside the recovery, before the existing regrow path (`resetInactiveRepositoryCacheNamespaceV1("graph")` in `🔌️nx/📦️graph/🟦️.ts` `prepareNxGraphCacheStorageV1`) could run; that path only ran for "free but regrow due".
   - Fix: (a) the refusal is typed, `caching.storage.graph-headroom-unfunded` (code failed; values availableBytes, minimumAvailableBytes, retiredBytes, retiredFiles), en + de in `⚡️caching/📖️texts/🔣️.json`; (b) `prepareNxGraphCacheStorageV1` catches exactly that key and resets the (regenerable, inactive) graph image to regrow it; only if the reset does not happen/succeed the typed refusal is rethrown, never "Internal error". Tests updated for the key (`📏️headroom/🧪️tests/🟦️.ts`, `🧾️closures/🧪️tests/🟦️.ts`).
2. Unauthorized circuit (m10, m16 at ~15k refused/h each): `R🏗️build/🌐️remote-cache/🛰️fleet/🟦️.ts` `remoteCacheFetchV1`. A credential (operator token hash + `cache-read` key file stamp, new `fleetCredentialStampV1` in `🪪️identity/🟦️.ts`) that is refused with 401/403 for 15 s without any acceptance in between (`REMOTE_CACHE_UNAUTHORIZED_PERSISTENCE_MILLISECONDS_V1`) writes `.cache/f/remote-cache-client/unauthorized-open`; for up to 10 min or until the credential differs every client of the machine rejects without a request or counter, with a typed en+de TypeError text. Short refusals (key rotation, 5 s server re-read) stop nobody. No Rust twin exists for this fetch (checked: only TS). Fleet tests: `bun test ./🧪️tests/🟦️.ts` 18 pass, 1 skip, 0 fail, incl. new test of the stop and its end on a changed credential.
   - "Retired worker should not run cache work at all": covered at the cache edge (they now stop asking); a general "this origin is retired, hold stages" gate on the worker loop is NOT built.
3. Disk floor: `repo fleet collect --what=cache-images,leaked-images,ticket-output` to m02/m06/m15/m17/m08 (07:42): m06 and m17 answered "cache-images is not a class this worker collects" (old code, closed set of five classes), 0 B freed; routine classes `unit-cache,content-store,overlays` freed 0 B (m06 overlays EBUSY `/Users/ueli/.l/3f08/o-2d7e2a2b6282`). m02/m15 never picked up (requests still `requested`), m08 is running cache-images at 07:55. Disk did not rise: m06 8.01, m17 8.02, m02 15.2, m15 18.6, m08 12.0 GiB. The workers still run the old implementation (replica backlog blocks adoption, see result-wd.md), so the self-collect/relink code is not live on them.
4. g1-m12 "could not compile semio-framework-replica-daemon": `repo cargo --store=shared --configuration=prototype -- check -p semio-framework-replica-daemon` exits 0 here (warnings only). The error (now "3 previous errors") is the worker's lagging/half-replicated tree. Nothing to fix in source.

## Verified-by
- `bun build --no-bundle` of every edited TS file parses; `bun test` fleet tests as above.
- Headroom tests (`bun test --timeout 60000 -t ...`): "queued optional pressure", "soft floor miss", "Nx tries selected", "Nx selected recovery" pass after adding the missing `callerMachineWorkspaceV1` port (stale test ports, failed before my change with ReferenceError). The suite's "(unnamed)" failure is the source-admission snapshot hitting a vanished peer path, unrelated. The full `repo test-file` of that suite (07:20) showed 7 failures before I fixed the two causes (my own key/ports); the full suite was not re-run after.

## Not done
- No unit test for the new Nx unfunded->reset branch (written, parse-checked, not run end to end); "uncached graph reads" fallback not implemented (the reset path is the recovery).
- Nothing reaches workers until INSTALL + adoption: the typed message, the circuit and the self-collect all need the new generation on the worker; m06/m17 cannot even accept `cache-images`.
- Disk is not demonstrated to rise on any worker.

## INSTALL REQUEST (FC)
Install is needed for the graph-headroom typing/reset and the unauthorized circuit (files above), then `repo fleet collect --all --what=implementation`.

## Addendum 12/10: owner-pool `🌊️early-wave` "optional HEAD does not block an accepted manifest..."
- Not caused by the breakers of `🌐️remote-cache/🛰️fleet/🟦️.ts`: the test injects its own `fetch` into `graphFleetClientV1` (`🪪️graph-state/🛰️exchange/📡️client/🟦️.ts`), which has its own marker-file breaker and never goes through `remoteCacheFetchV1`; that file is unchanged versus HEAD.
- Semantics (decision): `usable()` is documented as "a request would be sent now" (breaker closed, or open with no probe in flight, the next request being the probe), so after a required PUT timeout it is true by design; a client that is unusable for the whole run would never recover. The breaker state is `open()`: true after a required blob or result PUT timeout (no later answer heals the marker), false after an advisory HEAD timeout (the following successful request heals it).
- Fix: the test asserts `!client.open()` instead of `client.usable()` in `🧪️tests/🌊️early-wave/🟦️.ts`. Whole file: 8 pass, 0 fail. Fleet breaker tests unchanged (18 pass).
