# HDF result (wave 1213)

## Finding

`persistentStateHandoffLayoutV1` was never implemented: `git log --all -S` finds no commit with it, `state/layout` and `state/schema` at HEAD have no handoff content (the whole handoff tree is only staged in the index). The same holds for the schema definitions the handoff code reads (`HandoffIntent`, `HandoffAcceptance`, `HandoffNativeReceipt`, `HandoffObservation`). It is not a rename or move.

## Done

- `state/schema/🔣️.json`: new definitions `HandoffLayout` (closed file-name const), `HandoffIntent`, `HandoffAcceptance`, `HandoffNativeReceipt`, `HandoffObservation`; the policy const (and so the policy digest) is unchanged.
- `state/layout/🟦️.ts`: `persistentStateHandoffLayoutV1(root)` (schema-driven, materialized paths, `.new` siblings checked), `requireNoPersistentStateHandoffV1` moved here (handoff re-exports it, so state does not import the heavy handoff module), `requireRecomputableStatePathV1` now excludes every handoff path.
- `state/🟦️.ts` `withBound`: refuses ordinary admission before journal recovery when any of the 15 handoff paths is present (test 'actual ordinary State admission stops...').
- Test typing: handoff test `row.decision` cast; cache-gc idle tests (`🛌️idle/🧪️tests/🟦️.ts` `row.mode`, `🛌️retirement-mode.ts` expected list) typed to the union; these two type errors are gone in the source (not re-typechecked after the fix).

## Verified by

- `state/handoff/tests` 8/0 (was 7/1), reservation test `🍎️image/🛟️reserve/tests` 10/0.
- Typecheck before the test-type fixes: layout and handoff tests clean except the one fixed afterwards.

## Not done (stage, transfer, source do NOT load or pass yet)

The layout export is no longer the blocker. Further features the handoff code imports do not exist anywhere (not live, index, or HEAD), although the 2026-12-12 handoff audit describes them as written (probably lost in the m03/m01 overwrite incidents):
- platform: `withNativePlatformImportedStateChildStorageV1` (publication/native, stage test import fails here)
- state owner: `withNativePersistentStateCustodyProofV1`, `requireNativePersistentStateCustodyProofV1`, type `NativePersistentStateCustodyProofV1`; data: `readCommittedPersistentDataDirectoryV1` (settlement)
- storage: `releaseNativeStoragePersistentStateAllocationV1` (journal event persistent-state-released adapter), `NativeStoragePortV1.check` (source)
- repo side state-transfer opening: `requoteReleasedRepositoryProductsChargeV1`, `withExistingRepositoryStrictCommandLeasesV1`, `inspectRepositoryProductsTransferChargeV1`, `withExistingRepositoryProductsReadV1`; reservation test env typing errors.
Rebuilding these needs the original designs (audit STATE-PRODUCTS-HANDOFF-AUDIT-2026-12-12.md lines ~238 and the custody section); not guessed here. Stage test is a real hdiutil darwin test and was not reached.
- `state/tests/🟦️.ts` 7/1: the lifetime child-process test times out at 30 s (11 child bun runs at ~6 s each on the busy host); not caused by this change as far as seen (import time of state module 2 s), unverified on an idle host.
- Not typechecked again after final edits.
