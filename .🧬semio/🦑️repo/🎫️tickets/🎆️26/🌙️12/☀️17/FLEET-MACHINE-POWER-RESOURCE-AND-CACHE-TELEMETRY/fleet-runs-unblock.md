# Fleet runs unblock (2026-12-17, ~16:00-17:10 CET)

## 1. worker-checkout-unavailable
- Predicate: `namedSetup` in `library/build/remote-execution/offload/checkout-test/replica/🟦️.ts` is ready only when the worker's readiness record is `recorded: ready`, fresh (< 600 s), the platform matches and the requested capability is not in `degraded.capabilitiesWithheld`.
- Withholding policy (`sidecar/ready/schema/🔣️.json` DegradedPolicy): a failing `dependencies` stage withholds graph, typecheck, test; failing `native`/`repo-mcp` withholds only cargo/tools but needs 3 failed attempts before the worker turns degraded-ready.
- Observed blockers (not a scheduler or placement bug; the refusal is truthful):
  - g1-m03, m15, m20 (stages native / repo-mcp): `Internal error: Existing lease database required` = `ExistingResourceLeaseAbsentErrorV1` escaping a consumer of `withExistingRepositoryStrictCommandLeasesV1` / `withNativePlatformExistingImageReadV1`. Another session is already patching `caching/storage/enforcement/compiler/📥️preflight.ts` (catch added 16:36 and 16:51, not mine); workers pick it up on their code-change restart. Other consumers (`budget/opening`, `store`) do not catch the typed error; not touched to avoid colliding.
  - g1-m02 (liveness ready, but degraded): `dependencies` stage fails with `Case-sensitive host filesystem required for a directory partition` (immediate degraded code `case-capability`), which withholds typecheck: typecheck on m02 gives worker-checkout-unavailable. Same fault on m16. Consequence of the dependencies partition now being a directory partition (attached after the `cacheAreaHomeV1` fix) on a case-insensitive APFS volume: needs a design decision (case-sensitive volume or image for the dependencies partition on macOS).
  - g1-m14: `Ambiguous Native storage backing`; m17: ENOENT `.cache/b/o/image.json`; m07: tooling publication exceeded memory reservation; m08/m10/m11/m13/m18 probation or retired.
- Typecheck on m20 earlier returned `worker-registration-missing` (m20 not ready, so not registered). No code fix landed by me; verification of the requested typecheck on g1-m20: NOT achieved.

## 2. Disk
- `fleet_collect` g1-m14 (default classes, 832 s): freed 0 B. unit-cache failed (native cargo collection exit 1), content-store/ticket-output/overlays nothing eligible (overlays 2.9 GB "young"), leaked-processes kept.
- Mesh gate `collect` (works, no crash): g1-m14 freed 2.9 MB (free 28.9 GB, above the 25.8 GB floor, reached; remaining 18.4 GB build-images held by the repo cache owner); g1-m04 freed 10.99 GB (33.6 -> 44.6 GB, reached); g1-m08 freed 0.31 GB (12.1 -> 12.4 GB, floor not reached; 24.7 GB retained-births and 24.6 GB build-images remain).
- m14's `image-host-free-insufficient` is therefore not cured by freeing space; its current fault is the ambiguous backing above.

## 3. Pulse binding
Not run: no fleet run is admitted anywhere (m02 withheld, others not ready), m10 is now retired and m08 on probation. No bindings added; `plugs.json` unchanged; `power.test.ts` not rerun.
