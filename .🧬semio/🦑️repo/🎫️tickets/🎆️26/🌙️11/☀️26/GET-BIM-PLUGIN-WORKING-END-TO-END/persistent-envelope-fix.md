# Persistent parent envelope refusal in the BIM playground

## Symptom
After "[dev] instance .../instances/127e9347116ac20a/bim: 1 of 1 components staged" the playground died with `Actual persistent parent envelope required` (`withNativePersistentStateV1`, called from `withRepositoryDevelopmentStatePartitionV1` in `budget/opening/🟦️.ts`).

## Playground step
`dev/activation/serve/🟦️.ts` line 185: after staging, serving the instance needs a local data directory, so it calls `withRepositoryDevelopmentStateV1` -> `withRepositoryDevelopmentStatePartitionV1` (opens partition `state`) -> `withNativePersistentStateV1` with `parent: scope.image` and `parentPolicy: stateChargePolicyV1(...)`. That is the persistent development state (instance data dir) opening that precedes the Vite dev server start (`serveLocal`), not the seed step.

## Cause
The caller is correct: it passes the real State image and the real `stateChargePolicyV1` (root and capacity match the image). The check was wrong for the State partition introduced on Dec 12 (separate State image):

- `withNativePersistentStateV1` (and the identical check in `state/👁️existing/🟦️.ts`) required `parentPolicy.maximumArtifactBytes >= policy.chargeBytes` (1075838976).
- `policy.json` `partitions.state.maximumArtifactBytes` is 1071644672 = `maximumLogicalBytes` (2147483648) - chargeBytes, by design (`persistentStateArtifactBudgetV1`, layout test "its declared artifact budget leaves exactly the persistent state charge"). The charge and the artifact budget are disjoint, so the artifact budget is always smaller than the charge by 4194304 bytes. The check therefore refused every real State parent. It is a half-landed refactor: the policy moved to a disjoint artifact budget, the envelope check kept the old "Products-sized parent" assumption.
- The same assumption sat in `acquireNativeStorageV1` / the owner request path (`native-build/💾️storage/🟦️.ts`): kind `persistent-state` was capped by `maximumArtifactBytes`, so the next step (acquiring the charge) would have failed with "Native storage allocation exceeds kind capacity".

Not a replica overwrite: HEAD, the working tree and the displaced copies (`.cache/f/lost`, only Nov 25 adopt copies exist for these files) carry the same check. Both `state/🟦️.ts` and `opening/🟦️.ts` are newer than HEAD (handoff and strict-lease work), neither touches this condition.

## Fix (invariant kept: root, physical capacity and room for the exact charge)
- `💾️state/📋️layout/🟦️.ts`: new `isPersistentParentEnvelopeV1(parentPolicy,parent)` = same root, `capacityBytes === maximumPhysicalBytes`, `maximumWorkspaceBytes >= chargeBytes`. The artifact budget no longer bounds the charge.
- `💾️state/🟦️.ts` and `💾️state/👁️existing/🟦️.ts` use it; re-exported in `packages/🟦️typescript/💾️state/📋️layout/🟦️.ts`.
- `native-build/💾️storage/🟦️.ts`: new `nativeStorageKindCapacityV1(policy,kind)`; `persistent-state` is bounded by `maximumWorkspaceBytes` (like `compiler-state`), other kinds by the artifact budget. Used at both former inline sites.

## Tests (run through `test_file`, all pass)
- New `💾️state/🧪️tests/🔬️parent-envelope.test.ts`: the declared State partition (numbers read from `policy.json`, SQLite arithmetic as independent oracle) passes; wrong root, capacity or workspace < charge are refused; artifact budget < charge asserted (this is the reproduction: the old check rejected exactly these numbers).
- New `native-build/💾️storage/🧪️tests/🔬️kind-capacity.test.ts`: charge fits the workspace cap, not the old artifact cap (SQLite oracle); other kinds unchanged.
- Existing and still green: `budget/opening/🧪️tests/📐️layout/🟦️.ts` (3), `native-build/💾️storage/🧪️tests/🟦️.ts` (6), `💾️state/🤝️handoff/📤️stage/🧪️tests/🟦️.ts` (1, real image, artifact 3/4 of filesystem).

## Unrelated blocker found
`💾️state/🧪️tests/🟦️.ts` fails to load: `Export named 'retryArtifactCompilerTempfailV1' not found in .../native-build/🎟️admission/🔁️tempfail/🟦️.ts`. The live build tool prints the same message at every start ("starting the stored generation"). The export is used by `component-pass/💾️storage-gate`, `wasm-build/provider`, `driver-stages`, `native-build/🟦️.ts` and the tempfail test, but the live tempfail file lacks it. The displaced copy `.cache/f/lost/1797087196193-000000-g1-server/<same path>` (16:39, bulk-revert audit class (d)) contains it. Not touched: recover with `cp` from that lost copy once the owner agrees. The state tests cannot be judged until then.

## Not done
The playground was not run. Next failure may be further down the same path (charge acquisition, then Vite serve with the data dir).

## Follow-up (attempt 19): the real mismatch was the host-shrunk State image
Probe `🗑️generated/envelope/probe.ts` (run with the pinned bun) printed the live State declaration: `capacityBytes 318767104`, `filesystemBytes/maximumLogicalBytes 317718528`; `.cache/b/s/image.json` agrees (`maximumPhysicalBytes 318767104`). The persistent charge is 1075838976. So root and capacity matched, but `maximumWorkspaceBytes (317718528) < chargeBytes`: the third condition.

Source: `repositoryCacheBudgetV1` sizes a not-yet-born fixed image with `pinnedCapacityV1` -> `hostShareCapacityV1(declared, hostSharePercent=1, hostFree~31 GB, need)`. `partitions.state` declared a 1% host share but no `needBytes`, so the share (~300 MB) cut the image to 318767104 bytes, below the non-recomputable charge, and the receipt then pinned that size.

Fix: `budget/🔣️policy.json` `partitions.state.needBytes` = 2148532224 for darwin, linux, win32 (the declared capacity: the charge is fixed, so the share may never go below it). Test: `💾️state/🧪️tests/🔬️parent-envelope.test.ts` now also reproduces the real case (31263436 KiB host free, 1% share -> 318767104 without need fails the envelope; with the policy need the capacity is the declared one and the envelope holds). Passing: that file, `budget/opening/🧪️tests/📐️layout/🟦️.ts`. `budget/🧪️tests/🟦️.ts` shows 7 failures in image-attach (`native-image-cannot-attach-on-the-volume` at /Users/ueli/.lv) and image-cap tests; they do not touch State sizing and I did not investigate them.

## Required local step (not done by me)
The already born State image is pinned by its receipt, so the policy change does not resize it. `.cache/b/s` (fixed.dmg 318 MB, mounted at `.cache/b/s/m`, empty apart from `.fseventsd`) must be detached and removed while no command runs (`hdiutil detach .cache/b/s/m`, then remove `.cache/b/s/fixed.dmg` and `image.json`); the next open recreates it at 2 GiB. It holds no data (the charge was never acquired). I left it because it is mounted and the repo service host is running.
