# State Publication Inspection

The managed `react-instance-path-3840-dec13` child failed in `readInactivePublicationDataV1` at the declared-partition schema guard. Its stack does not print the value, so the exact runtime ID is not independently observed.

The current canonical `RepositoryCachePartitionIdV1` includes `state`. The actual development-state holder calls its supplied image opener with `state`; on Darwin an already mounted image enters `observeInactivePublicationV1` before the normal opener. The inspector validates against the reset module’s `$defs.Partition`, which omits `state`. Thus a mounted State image taking this route necessarily fails at the observed guard. Product and Dependencies relocation determine their own image paths; the failure occurs before the inspector resolves any path.

State is non-recomputable. The same reset schema also controls destructive operations, so adding `state` to that shared enum would expand authorization. An appropriate correction must distinguish safe observation/opening from reset, and retain fail-closed handling if a State publication is incomplete or unsupported; prove the actual live ID and resulting custody in a focused fixture. No source or storage was changed.

## Issued-opener verification boundary

A framework test-source census found no existing test referencing either `withRepositoryDevelopmentStateV1` or `withRepositoryDevelopmentStatePartitionV1`. The production wrapper supplies `openRepositoryCachePartitionV1` and requires an issued invocation. No supported read-only public probe for that exact composition was identified. The actual opening attempt can create directories, refresh and open storage, and restore carried paths, so it was not invoked as a no-mutation check.

After the repaired State branch reaches the regular attempt, that attempt validates the finite partition declaration, rechecks the genuine lease image and path, and opens the native image under its configured bounds. The state wrapper then requires the live State partition owner and uses `withNativePersistentStateV1` with the State-specific journal and charge policy. These are unexecuted next checks, not observed failures. The managed issued run is required to validate the full composition.

## Persistent parent envelope

The subsequent managed child reached `withNativePersistentStateV1` and failed its parent envelope check. The canonical State image policy gives `maximumArtifactBytes = 1,071,644,672` and `maximumPersistentBytes = 1,075,838,976`; the filesystem is 2,147,483,648 bytes, exactly their sum. The process State policy has `chargeBytes = 1,075,838,976`. Thus the current envelope predicate comparing the artifact limit with the persistent charge necessarily refuses this valid parent. The charge is subsequently requested under the `persistent-state` kind through the journal; it is not an artifact charge.

The fix belongs at the persistent envelope check and must use the issued persistent quota while retaining exact parent root, capacity, real owner and journal/aggregate enforcement. The failure does not justify expanding the artifact budget or changing mounted storage. No source was changed in this audit.

## Canonical storage policy closure

The current native storage `📜️journal/🟦️.ts` policy type and closed `🧬️schema/🔣️.json` omit the persistent quota; the storage owner’s reserve and acquire paths classify persistent as artifact. Authenticated retained `/Users/ueli/.lv/o/3f08/s/main` and `/s/repo` contain the coherent policy type/schema, `requireNativeStorageDisjointQuotaV1` and its reserve/acquire/recovery checks; `/s/repo-2` matches the regressed version. Both retained sources also contain the matching State source’s exact parent predicate and inner policy (`maximumArtifactBytes: 0`, `maximumPersistentBytes: policy.filesystemBytes`). Restore must preserve independent newer live changes and validate all actual paths.

The bounded production census found two literal persistent acquisitions, both in `process/💾️state/🟦️.ts`. Existing ticket tests `native-persistent-quota.test.ts` and `native-disjoint-admission-dec13.test.ts` exercise disjoint admission; coverage should include inner full-persistent, missing quota, re-acquisition and recovery, each aggregate limit, cancellation and ownership. No live storage operation was performed.
