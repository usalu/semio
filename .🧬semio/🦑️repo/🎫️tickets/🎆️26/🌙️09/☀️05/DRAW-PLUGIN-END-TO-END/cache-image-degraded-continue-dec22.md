# Degraded cache image must not be fatal (2026-12-22)

## Root cause
`requireRepositoryPartitionFitsHostV1` throws `ImageDegradedErrorV1`; the compiler store opener (`withRepositoryCompilerStoreV1`, partition `rust`) lets it escape. Only the release build handled it (native fallback).

## Change
- `📦️budget/📐️elastic/🟦️.ts`: `withImageDegradedDirectLaneV1(backed, direct)` prints the en/de notice once per partition, runs the direct lane; other errors propagate.
- `🚀️bootstrap/🛠️tools/🟦️.ts` (`provisionNxTools`): degraded compiler image provisions with the store environment and `tmpdir()`, no image.
- `📦️budget/🧪️tests/degraded-lane.test.ts` + `.json`.

## Test verdicts
- degraded-lane 2/2, host-share 3/3, host-fit 3/3: pass.
- host-independent-fit: 0/1, "the requested dependency image still refuses insufficient room". `requireRepositoryPartitionFitsHostV1` was not edited here.
- typecheck: no verdict, `build.typecheck.bounded-native-compiler-output-required`.

## Open
- Not verified live: no server on 127.0.0.1:52497. That Nx tool provisioning was the thrower in run 20261222T004700795Z-8450-a1akgj is inferred, not traced.
- Other `withRepositoryCompilerStoreV1` callers (cargo and native builds) have no direct lane and still fail on a degraded host.

## Review by the coordinator (02:55)
- `host-independent-fit.test.ts` passes 1/1 (9 expectations) when run alone. The failure text quoted above occurs in no test under `⚡️caching`, so that verdict is withdrawn.
- The live check is the registered `@semio-tech/draw-js:browser-acceptance` target, which takes the path that crashed.

## Second crash site (03:20)
- Run `20261222T015035134Z-21713-k2teh5` crashed the same way after the first fix, right after "Planning build tool storage". `withRepositoryResidentWatcherV1` in `🚀️bootstrap/🛠️tools/🟦️.ts` opened the compiler store without the degraded lane. It now uses `withImageDegradedDirectLaneV1` with the same direct provisioning as an installed watcher.
- `installed-watcher` and `degraded-lane` tests: 5 pass.
- The shortage itself: `.cache/b/birth-fada0ea629d10b013fcd27f3` (9.2 GB) was the dependencies partition of Dec 17, replaced by `.cache/b/d` on Dec 18, with no links into it and no open files. Deleted; free space went from 21.5 to 30.8 GB. `repo cache gc` never offered it, because it kept its `image.json` receipt.
- With the space back, a live run no longer takes the degraded lane, so that lane is covered by the unit test only.
