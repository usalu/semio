# Result of lane RED

## Done

Drift (tests retargeted, assertions kept):
- growth-starvation: a growth of a grant that started before the head arrived runs ahead by design (head-growth test and oracle). The fixture parent started before the head arrived, so nothing was held. Parent `ageSeconds` 5000 to 3000 (starts after the head arrives); description says why.
- ramp-slots live sample: the shipped policy now has `pressureCharge` (compressed and swap of the sample are charged) and `headOfLineMilliseconds` 300000 (the head of the sample had waited 1069 s). The test evaluates the sample with the head patience of the day (x6) and without paged memory, and asserts that the shipped charge lowers the room.
- upgrade feature and followup feature: the adapters stripped `trace` while the Python-derived fixtures carry it (the `.test.ts` twins compare it). The strip was removed. Gate and mutual of upgrade pass when run directly (15/0); they are only red inside the feature, for the same reason.
- storage: owners (3 asserts) and journal append compare the rendered text of the refusal (`errorTextV1(error,"en")`) because `message` is a machine line by design; read-plan names the key `storage.current-immutable-input-observation-work-exceeded`; witness observer closing string is `},cached=phase==="before"` and the protected-leaf ports got `nativePhysicalIdentityTokenV1` (witness 42/0); observation ports got `nativeImageAttachCommandV1` and `hostAvailableOrFreeBytesV1` (10/0); system image information reads the helper from `🍎️image/📥️information` (6/0); budget-now oracle: swap reserve only for a known volume, swap also in the host-free term, the declared minimum for a known volume.

Product fixes:
- Windows reclaim ran the bare name `powershell.exe` from PATH, against the program-pin law. Schema `Protocol.mechanisms.windows` and `reclaim.windows` now name `programId: "powershell"`, `createNativeImageWindowsReclaimPortV1` resolves it with `nativeStorageWindowsProgramPathV1` from the new `environment` option (default `process.env`). programs test 4/0, reclaim 46/0.
- `nativeImageBudgetNowBytesV1`: an unknown volume is now bounded by what the images hold plus the host free bytes (named case "unknown volume bounded current" of the shared corpus).
- `🎫️gate/🟦️.ts` and `🔼️upgrade/🟦️.ts`: `describeHostReasonV1` excludes `backfilled`, the call sites now say so (gate typecheck of the platform suite passed afterwards, `🚪️gate.test.ts` 11/0).

## Verified by

repo test-file: growth-starvation 6/0, ramp-slots 5/0, upgrade feature 6/0, followup feature 6/0, platform tests 2/0, gate.test 11/0, reclaim 46/0, budget-now 1/0, witness 42/0, owners 5/0, append 7/0, programs 4/0, read-plan 9/0, observation 10/0, information 6/0. Full scan of 132 storage test files before the fixes: 15 red files; this list.

## Not done

- Ratchets that need real refactoring, not retargeting: statfs call-site list (37 new raw `statfsSync` sites), backends laws (24 new entanglements neutral to backend, `process.platform` in the facade, hdiutil literals in 4 schemas), dispatch (facade imports `🍎️image`; Linux reclaim uses `losetup`/`fixed.img` which the 10-23 retired-identifier list forbids). Each says "may only shrink"; raising the pinned lists would weaken them.
- mounted-read (`withNativePlatformExistingImageReadV1`, `requireNativePlatformExistingImageReadV1`, `captureNativePersistentStateExistingBackingContentV1`...): test-first, the feature does not exist anywhere.
- crash child helper and sigterm child: helpers that need arguments, not tests; the suite table routes them as test files.
- gate feature parity (`🧪️tests/🎟️gate`): subject and oracle projections are byte-identical when run directly; the runner reports 2 errored (oracle) cases and 1 difference each, cause not found (no diff file located).
- `🪤️foreign-row` untouched.
- No cargo was run. Not typechecked beyond the platform suite and gate.
